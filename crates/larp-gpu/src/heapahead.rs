//! Ahead-of-frame view-heap buffer pass (`LARP_HEAP_AHEAD`, ported from bandaid/jaxe;
//! default OFF to match `launch.ps1`; set `LARP_HEAP_AHEAD=1`/`on` to enable the
//! background pass, or `LARP_HEAP_AHEAD=order` to run inline on a separate ordered host list).
//!
//! Moves the once-per-frame 8–11 ms view-heap buffer refresh pass
//! (`crate::draw::State::heap_buffers_pass`) off the title's recording threads onto
//! a dedicated `larp-heap-ahead` background thread kicked at `Present`. The pass
//! records into its own lightweight `HostList`, which is submitted immediately
//! ahead of the first `ExecuteCommandLists` containing a list that depends on that pass.

use std::sync::atomic::{AtomicU64, Ordering::Relaxed};
use std::sync::{Condvar, Mutex, MutexGuard, OnceLock};
use std::time::{Duration, Instant};

use crate::list::Detached;
use crate::object::This;

/// Key under which a host list notes that it asked for the heap's strides
/// (`crate::host::HostList::first_use`).
pub(crate) const ASKED: usize = usize::MAX - 0x5e;

/// Maximum pass-ID age for a promised pass retained across `kick()` in case a
/// title command list was recorded and abandoned without ever being submitted.
const MAX_PROMISED_AGE: u64 = 8;

struct ReadyPass<T> {
    pass_id: u64,
    list: T,
    promised: bool,
}

struct State<T> {
    frame: u64,
    order_pass: u64,
    heap: usize,
    next_pass: u64,
    covered_pass: u64,
    covered_promised: bool,
    asked_pass: u64,
    running_pass: u64,
    /// `LARP_HEAP_AHEAD=order` passes being recorded right now. Recorded on
    /// separate title threads, so several can be in flight at once and a
    /// single slot would lose the ones overwritten.
    recording: Vec<u64>,
    ready: Vec<ReadyPass<T>>,
}

impl<T> State<T> {
    const fn new() -> Self {
        Self {
            frame: u64::MAX,
            order_pass: 0,
            heap: 0,
            next_pass: 0,
            covered_pass: 0,
            covered_promised: false,
            asked_pass: 0,
            running_pass: 0,
            recording: Vec::new(),
            ready: Vec::new(),
        }
    }

    fn alloc_pass(&mut self) -> u64 {
        self.next_pass = self.next_pass.wrapping_add(1);
        if self.next_pass == 0 {
            self.next_pass = 1;
        }
        self.next_pass
    }

    fn drain_unpromised(&mut self) -> Vec<T> {
        let mut kept = Vec::with_capacity(self.ready.len());
        let mut dropped = Vec::new();
        for entry in self.ready.drain(..) {
            if entry.promised {
                kept.push(entry);
            } else {
                dropped.push(entry.list);
            }
        }
        self.ready = kept;
        dropped
    }

    fn drain_for_kick(&mut self) -> Vec<T> {
        let now = self.next_pass;
        let mut kept = Vec::with_capacity(self.ready.len());
        let mut dropped = Vec::new();
        for entry in self.ready.drain(..) {
            if entry.promised && now.wrapping_sub(entry.pass_id) <= MAX_PROMISED_AGE {
                kept.push(entry);
            } else {
                dropped.push(entry.list);
            }
        }
        self.ready = kept;
        dropped
    }
}

struct Engine<T> {
    state: Mutex<State<T>>,
    work: Condvar,
    made: Condvar,
}

// SAFETY: D3D12 objects are free-threaded; host lists in `ready` are owned
// exclusively by whichever thread takes them out.
unsafe impl<T: Send> Send for Engine<T> {}
unsafe impl<T: Send> Sync for Engine<T> {}

impl<T> Engine<T> {
    const fn new() -> Self {
        Self {
            state: Mutex::new(State::new()),
            work: Condvar::new(),
            made: Condvar::new(),
        }
    }

    fn lock(&self) -> MutexGuard<'_, State<T>> {
        self.state.lock().unwrap_or_else(|e| e.into_inner())
    }

    /// `LARP_HEAP_AHEAD=order`: claims the ordered pass for `frame`, or answers
    /// the pass already claimed for it. Returns the pass ID, whether this call
    /// claimed it, and completed passes too old to be wanted (to recycle).
    fn claim_order(&self, frame: u64) -> (u64, bool, Vec<T>) {
        let mut st = self.lock();
        if st.frame == frame && st.order_pass != 0 {
            STATS[SERVED].fetch_add(1, Relaxed);
            return (st.order_pass, false, Vec::new());
        }
        let pass_id = st.alloc_pass();
        st.frame = frame;
        st.order_pass = pass_id;
        st.recording.push(pass_id);
        let unsent = st.drain_for_kick();
        (pass_id, true, unsent)
    }

    /// `LARP_HEAP_AHEAD=order`: marks the pass `pass_id` recorded and publishes
    /// its list, if one was made, for submissions that depend on it.
    fn complete_order(&self, pass_id: u64, made: Option<T>) {
        {
            let mut st = self.lock();
            st.recording.retain(|&p| p != pass_id);
            if let Some(list) = made {
                st.ready.push(ReadyPass { pass_id, list, promised: true });
            } else if st.order_pass == pass_id {
                st.order_pass = 0;
            }
        }
        self.made.notify_all();
    }

    fn worker_step(&self, make_pass: impl FnOnce(usize) -> Option<T>) {
        let (pass_id, heap) = {
            let mut st = self.lock();
            while st.asked_pass == 0 {
                st = self.work.wait(st).unwrap_or_else(|e| e.into_inner());
            }
            let pass_id = std::mem::replace(&mut st.asked_pass, 0);
            st.running_pass = pass_id;
            (pass_id, st.heap)
        };
        let began = Instant::now();
        let made = make_pass(heap);
        STATS[PASSES].fetch_add(1, Relaxed);
        STATS[PASS_US].fetch_add(began.elapsed().as_micros() as u64, Relaxed);
        {
            let mut st = self.lock();
            st.running_pass = 0;
            if let Some(list) = made {
                let promised = st.covered_pass == pass_id && st.covered_promised;
                st.ready.push(ReadyPass { pass_id, list, promised });
            } else if st.covered_pass == pass_id {
                st.covered_pass = 0;
                st.covered_promised = false;
            }
        }
        self.made.notify_all();
    }

    fn serves(
        &self,
        heap: usize,
        add_ref: impl FnOnce(usize),
        release: impl FnOnce(usize),
        recycle: impl FnOnce(Vec<T>),
    ) -> Option<u64> {
        let mut st = self.lock();
        if st.heap != heap {
            while st.running_pass != 0 || (st.asked_pass != 0 && st.covered_promised) {
                if st.asked_pass != 0 {
                    self.work.notify_one();
                }
                st = self.made.wait(st).unwrap_or_else(|e| e.into_inner());
            }
        }
        if st.heap != heap {
            add_ref(heap);
            let before = std::mem::replace(&mut st.heap, heap);
            st.covered_pass = 0;
            st.covered_promised = false;
            st.asked_pass = 0;
            // Keep any already-promised passes in `st.ready` so recorders that
            // skipped their inline refresh for `before` still consume them before
            // submission.
            let dropped = st.drain_unpromised();
            drop(st);
            if before != 0 {
                release(before);
            }
            if !dropped.is_empty() {
                STATS[DROPPED].fetch_add(dropped.len() as u64, Relaxed);
                recycle(dropped);
            }
            STATS[INSIDE].fetch_add(1, Relaxed);
            return None;
        }
        let pass = st.covered_pass;
        if pass != 0 {
            st.covered_promised = true;
            if let Some(entry) = st.ready.iter_mut().find(|r| r.pass_id == pass) {
                entry.promised = true;
            }
            drop(st);
            STATS[SERVED].fetch_add(1, Relaxed);
            Some(pass)
        } else {
            drop(st);
            STATS[INSIDE].fetch_add(1, Relaxed);
            None
        }
    }

    fn forget(&self, heap: usize, recycle: impl FnOnce(Vec<T>)) -> bool {
        let dropped = {
            let mut st = self.lock();
            while st.heap == heap && (st.running_pass != 0 || (st.asked_pass != 0 && st.covered_promised)) {
                if st.asked_pass != 0 {
                    self.work.notify_one();
                }
                st = self.made.wait(st).unwrap_or_else(|e| e.into_inner());
            }
            if heap == 0 || st.heap != heap {
                return false;
            }
            st.heap = 0;
            st.asked_pass = 0;
            st.covered_pass = 0;
            st.covered_promised = false;
            st.drain_unpromised()
        };
        if !dropped.is_empty() {
            STATS[DROPPED].fetch_add(dropped.len() as u64, Relaxed);
            recycle(dropped);
        }
        true
    }

    fn kick(&self, recycle: impl FnOnce(Vec<T>)) {
        let unsent = {
            let mut st = self.lock();
            let unsent = st.drain_for_kick();
            if st.heap == 0 {
                st.covered_pass = 0;
                st.covered_promised = false;
            } else if st.running_pass != 0 || st.asked_pass != 0 {
                if st.covered_pass == 0 {
                    st.covered_pass = if st.running_pass != 0 { st.running_pass } else { st.asked_pass };
                    st.covered_promised = false;
                }
            } else {
                let id = st.alloc_pass();
                st.asked_pass = id;
                st.covered_pass = id;
                st.covered_promised = false;
            }
            unsent
        };
        self.work.notify_one();
        if !unsent.is_empty() {
            STATS[DROPPED].fetch_add(unsent.len() as u64, Relaxed);
            recycle(unsent);
        }
    }

    fn before_passes(&self, pass_ids: &[u64]) -> Vec<T> {
        if pass_ids.is_empty() {
            return Vec::new();
        }
        let mut wanted: Vec<u64> = pass_ids.iter().copied().filter(|&p| p != 0).collect();
        if wanted.is_empty() {
            return Vec::new();
        }
        wanted.sort_unstable();
        wanted.dedup();
        let mut st = self.lock();
        let needs_wait = |st: &State<T>| {
            wanted
                .iter()
                .any(|&pid| st.running_pass == pid || st.asked_pass == pid || st.recording.contains(&pid))
        };
        if needs_wait(&st) {
            let began = Instant::now();
            while needs_wait(&st) {
                if st.asked_pass != 0 {
                    self.work.notify_one();
                }
                st = self
                    .made
                    .wait_timeout(st, Duration::from_millis(20))
                    .unwrap_or_else(|e| e.into_inner())
                    .0;
            }
            let us = began.elapsed().as_micros() as u64;
            STATS[STOOD].fetch_add(1, Relaxed);
            STATS[STOOD_US].fetch_add(us, Relaxed);
            STATS[STOOD_MOST].fetch_max(us, Relaxed);
        }
        let mut out = Vec::with_capacity(wanted.len());
        for pid in wanted {
            if let Some(pos) = st.ready.iter().position(|r| r.pass_id == pid) {
                out.push(st.ready.remove(pos).list);
            }
        }
        drop(st);
        if !out.is_empty() {
            STATS[SENT].fetch_add(out.len() as u64, Relaxed);
        }
        out
    }
}

static ENGINE: Engine<Detached> = Engine::new();

static STATS: [AtomicU64; 9] = [const { AtomicU64::new(0) }; 9];
const PASSES: usize = 0;
const PASS_US: usize = 1;
const SENT: usize = 2;
const DROPPED: usize = 3;
const STOOD: usize = 4;
const STOOD_US: usize = 5;
const STOOD_MOST: usize = 6;
const SERVED: usize = 7;
const INSIDE: usize = 8;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Mode {
    Off,
    Ahead,
    Order,
}

fn parse_mode(raw: Option<&str>) -> Mode {
    match raw.map(|s| s.trim().to_ascii_lowercase()).as_deref() {
        None | Some("" | "0" | "off" | "false" | "no") => Mode::Off,
        Some("order") => Mode::Order,
        Some("1" | "on" | "true" | "yes") => Mode::Ahead,
        Some(other) => {
            tracing::warn!("heap ahead: unknown LARP_HEAP_AHEAD={other}; using off");
            Mode::Off
        }
    }
}

#[inline]
fn mode() -> Mode {
    static MODE: OnceLock<Mode> = OnceLock::new();
    if let Some(&m) = MODE.get() {
        return m;
    }
    mode_init(&MODE)
}

#[cold]
#[inline(never)]
fn mode_init(cell: &OnceLock<Mode>) -> Mode {
    *cell.get_or_init(|| {
        let asked = parse_mode(std::env::var("LARP_HEAP_AHEAD").ok().as_deref());
        match asked {
            Mode::Off => Mode::Off,
            Mode::Order => {
                if !crate::host::late() {
                    tracing::warn!("LARP_HEAP_AHEAD=order needs late submissions; disabled");
                    return Mode::Off;
                }
                tracing::info!("view-heap buffer pass: separate ordered list (LARP_HEAP_AHEAD=order)");
                Mode::Order
            }
            Mode::Ahead => {
                if started() {
                    Mode::Ahead
                } else {
                    Mode::Off
                }
            }
        }
    })
}

/// Whether the pass is made ahead of the frame on our background thread (`LARP_HEAP_AHEAD=1`).
#[inline]
pub(crate) fn on() -> bool {
    mode() == Mode::Ahead
}

/// Whether `LARP_HEAP_AHEAD=order` is active.
#[inline]
pub(crate) fn order() -> bool {
    mode() == Mode::Order
}

/// `LARP_HEAP_AHEAD=order`: runs the frame's pass inline into its own host list
/// and returns its pass ID so submitting lists order behind it.
pub(crate) fn made_in_order(
    heap: &crate::descriptor::Heap,
    host: &crate::descriptor::host::HostHeap,
    frame: u64,
) -> Option<u64> {
    if !order() {
        return None;
    }
    let (pass_id, claimed, unsent) = ENGINE.claim_order(frame);
    if !claimed {
        return Some(pass_id);
    }
    if !unsent.is_empty() {
        STATS[DROPPED].fetch_add(unsent.len() as u64, Relaxed);
        crate::list::recycle(unsent, &[]);
    }
    let began = Instant::now();
    let made = crate::list::spare_list().map(|list| {
        list.reset();
        if let Some(buffer) = host.strides_buffer() {
            list.keep(buffer);
        }
        crate::draw::State::heap_buffers_pass(&list, heap, host, frame);
        list.close();
        Detached::own(list)
    });
    STATS[PASSES].fetch_add(1, Relaxed);
    STATS[PASS_US].fetch_add(began.elapsed().as_micros() as u64, Relaxed);
    STATS[INSIDE].fetch_add(1, Relaxed);
    let ok = made.is_some();
    ENGINE.complete_order(pass_id, made);
    ok.then_some(pass_id)
}

fn started() -> bool {
    if !crate::host::late() {
        tracing::warn!("LARP_HEAP_AHEAD=1 needs late submissions; pass stays inline");
        return false;
    }
    let worker = || {
        crate::host::frame_thread();
        // ABOVE_NORMAL (+1): stays ahead of NORMAL job/audio workers (0)
        // without preempting HIGHEST (+2) Render/Subrender recording threads.
        #[cfg(windows)]
        unsafe {
            use windows_sys::Win32::System::Threading::{GetCurrentThread, SetThreadPriority};
            SetThreadPriority(GetCurrentThread(), 1);
        }
        let ended = std::panic::catch_unwind(serve);
        if ended.is_err() {
            crate::host::fail(format_args!("larp-heap-ahead thread panicked"));
        }
    };
    if let Err(e) = std::thread::Builder::new().name("larp-heap-ahead".into()).spawn(worker) {
        tracing::warn!(error = %e, "LARP_HEAP_AHEAD=1: failed to spawn worker; pass stays inline");
        return false;
    }
    tracing::info!(
        "view-heap buffer pass: running ahead of each frame on dedicated worker thread (LARP_HEAP_AHEAD=1)"
    );
    true
}

fn serve() {
    loop {
        ENGINE.worker_step(|heap| make(heap as This));
    }
}

fn make(heap: This) -> Option<Detached> {
    if heap.is_null() {
        return None;
    }
    let heap = crate::descriptor::heap(heap);
    let host = heap.host()?;
    let list = crate::list::spare_list()?;
    list.reset();
    list.first_use(ASKED);
    if let Some(buffer) = host.strides_buffer() {
        list.keep(buffer);
    }
    crate::draw::State::heap_buffers_pass(&list, heap, host, crate::frame::current());
    list.close();
    Some(Detached::own(list))
}

fn release_com_heap(before: usize) {
    // SAFETY: COM object previously AddRef'd by us; Release is vtable slot 2.
    unsafe {
        let table = *(before as *const *const [usize; 3]);
        let release: extern "system" fn(This) -> u32 = std::mem::transmute((*table)[2]);
        release(before as This);
    }
}

/// Called when a command list first asks for heap buffer views of `heap`:
/// registers `heap` and returns `Some(pass_id)` if our ahead-of-frame pass covers
/// this frame so the caller can attach the pass dependency to its `HostList`.
pub(crate) fn serves(heap: usize) -> Option<u64> {
    if !on() {
        return None;
    }
    ENGINE.serves(
        heap,
        |h| { crate::object::add_ref(h as This); },
        release_com_heap,
        |dropped| crate::list::recycle(dropped, &[]),
    )
}

#[cfg(test)]
pub(crate) fn serve_for_test(heap: usize) {
    crate::object::add_ref(heap as This);
    ENGINE.lock().heap = heap;
}

#[cfg(test)]
pub(crate) fn served_for_test() -> usize {
    ENGINE.lock().heap
}

pub(crate) fn forget(heap: usize) -> bool {
    ENGINE.forget(heap, |dropped| crate::list::recycle(dropped, &[]))
}

/// Called at `Present`: kicks off the next frame's view-heap pass on the
/// background thread and recycles any unpromised unsent list from the ending frame.
pub(crate) fn kick() {
    if !on() {
        return;
    }
    ENGINE.kick(|unsent| crate::list::recycle(unsent, &[]));
}

/// Called before submitting `lists`: waits for any promised heap-ahead passes
/// referenced by `lists` and returns them in pass order to submit immediately ahead.
pub(crate) fn before(lists: &[This]) -> Vec<Detached> {
    if !on() && !order() {
        return Vec::new();
    }
    let mut pass_ids = Vec::new();
    for &l in lists {
        for h in crate::list::host_lists_of(l) {
            let pass = h.heap_ahead_pass();
            if pass != 0 {
                pass_ids.push(pass);
            }
        }
    }
    ENGINE.before_passes(&pass_ids)
}

/// Logs per-frame heap-ahead stats at debug level.
pub(crate) fn report(frames: f64) {
    if (!on() && !order()) || frames <= 0.0 || !tracing::enabled!(tracing::Level::DEBUG) {
        return;
    }
    let v: Vec<f64> = STATS.iter().map(|a| a.swap(0, Relaxed) as f64).collect();
    tracing::debug!(
        "heap ahead (LARP_HEAP_AHEAD) per frame: {:.2} passes ({:.2} ms each), {:.2} sent ahead, {:.2} dropped; \
         submit stood {:.2}x ({:.2} ms avg, {:.1} ms max); served={:.1} inline={:.1}",
        v[PASSES] / frames,
        if v[PASSES] > 0.0 { v[PASS_US] / 1000.0 / v[PASSES] } else { 0.0 },
        v[SENT] / frames,
        v[DROPPED] / frames,
        v[STOOD] / frames,
        v[STOOD_US] / 1000.0 / frames,
        v[STOOD_MOST] / 1000.0,
        v[SERVED] / frames,
        v[INSIDE] / frames,
    );
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::sync::mpsc;
    use std::sync::Arc;

    #[test]
    fn bare_exe_defaults_heap_ahead_to_off() {
        assert_eq!(parse_mode(None), Mode::Off);
        assert_eq!(parse_mode(Some("")), Mode::Off);
        assert_eq!(parse_mode(Some("   ")), Mode::Off);
        assert_eq!(parse_mode(Some("0")), Mode::Off);
        assert_eq!(parse_mode(Some("1")), Mode::Ahead);
        assert_eq!(parse_mode(Some("on")), Mode::Ahead);
        assert_eq!(parse_mode(Some("order")), Mode::Order);
        assert_eq!(parse_mode(Some("bogus")), Mode::Off);
    }

    #[test]
    fn promised_pass_survives_concurrent_heap_switch_until_submission() {
        // Reproduces a heap placement regression:
        // 1. Worker starts building pass 1 for heap A.
        // 2. Recorder B tries to switch to heap B and blocks while pass 1 runs.
        // 3. Recorder A concurrently calls serves(A), gets Some(pass_a), and skips inline refresh.
        // 4. Worker finishes pass 1 and wakes B.
        // 5. B switches heap to B and clears covered_pass BEFORE A submits.
        // 6. A submits and calls before_passes(&[pass_a]) -> MUST still consume pass 1!
        let engine = Arc::new(Engine::<&'static str>::new());
        let (heap_a, heap_b) = (0xA000usize, 0xB000usize);
        let recycled = Arc::new(Mutex::new(Vec::<&'static str>::new()));

        // Initial registration of heap A and kick for pass 1.
        assert_eq!(engine.serves(heap_a, |_| {}, |_| {}, |_| {}), None);
        engine.kick(|_| {});

        let (entered_tx, entered_rx) = mpsc::channel();
        let (finish_tx, finish_rx) = mpsc::channel();
        let w_engine = Arc::clone(&engine);
        let worker = std::thread::spawn(move || {
            w_engine.worker_step(|h| {
                assert_eq!(h, heap_a);
                entered_tx.send(()).unwrap();
                finish_rx.recv().unwrap();
                Some("pass_A")
            });
        });

        // Wait until worker is actively running pass 1 for heap A.
        entered_rx.recv().unwrap();

        // Recorder B begins switching to heap B and blocks waiting for pass 1.
        let b_engine = Arc::clone(&engine);
        let b_recycled = Arc::clone(&recycled);
        let (b_started_tx, b_started_rx) = mpsc::channel();
        let (b_done_tx, b_done_rx) = mpsc::channel();
        let switcher = std::thread::spawn(move || {
            b_started_tx.send(()).unwrap();
            let got = b_engine.serves(
                heap_b,
                |_| {},
                |released| assert_eq!(released, heap_a),
                |dropped| b_recycled.lock().unwrap().extend(dropped),
            );
            assert_eq!(got, None, "switching recorder B must fall back to inline refresh");
            b_done_tx.send(()).unwrap();
        });
        b_started_rx.recv().unwrap();
        // Give switcher time to enter MADE.wait(st).
        std::thread::sleep(Duration::from_millis(20));

        // Recorder A arrives while B is waiting and gets promised pass 1.
        let pass_a = engine
            .serves(heap_a, |_| {}, |_| {}, |_| {})
            .expect("recorder A must be served by running pass 1");

        // Release worker -> publishes pass 1 -> wakes B -> B switches heap to B.
        finish_tx.send(()).unwrap();
        worker.join().unwrap();
        b_done_rx.recv_timeout(Duration::from_secs(2)).expect("switcher B must wake");
        switcher.join().unwrap();

        // Verify heap switched to B, covered_pass is cleared, and pass_A was NOT recycled.
        {
            let st = engine.lock();
            assert_eq!(st.heap, heap_b);
            assert_eq!(st.covered_pass, 0);
        }
        assert!(recycled.lock().unwrap().is_empty(), "promised pass_A must not be recycled on switch");

        // Even if Present kicks heap B before A submits, pass_A must remain available.
        engine.kick(|dropped| recycled.lock().unwrap().extend(dropped));
        assert!(recycled.lock().unwrap().is_empty(), "promised pass_A must survive kick until consumed");

        // Now A submits: before_passes MUST return pass_A.
        let consumed = engine.before_passes(&[pass_a]);
        assert_eq!(consumed, vec!["pass_A"]);

        // Second submission referencing the same already-consumed pass returns empty.
        assert!(engine.before_passes(&[pass_a]).is_empty());
    }

    #[test]
    fn promised_asked_pass_completes_before_heap_switch_and_unpromised_pass_recycles() {
        let engine = Arc::new(Engine::<&'static str>::new());
        let (heap_a, heap_b) = (0xA100usize, 0xB100usize);
        let recycled = Arc::new(Mutex::new(Vec::<&'static str>::new()));

        // Case 1: unpromised completed pass IS recycled when heap switches to B.
        assert_eq!(engine.serves(heap_a, |_| {}, |_| {}, |_| {}), None);
        engine.kick(|_| {});
        engine.worker_step(|h| {
            assert_eq!(h, heap_a);
            Some("unused_A")
        });
        assert_eq!(
            engine.serves(heap_b, |_| {}, |_| {}, |d| recycled.lock().unwrap().extend(d)),
            None
        );
        assert_eq!(*recycled.lock().unwrap(), vec!["unused_A"]);
        recycled.lock().unwrap().clear();

        // Case 2: pass is asked (not yet running), promised to B, then A tries to switch.
        // A must wait for worker to finish promised pass_B instead of dropping asked_pass.
        engine.kick(|_| {});
        let pass_b = engine
            .serves(heap_b, |_| {}, |_| {}, |_| {})
            .expect("recorder B must be promised queued pass");

        let s_engine = Arc::clone(&engine);
        let switcher = std::thread::spawn(move || {
            assert_eq!(s_engine.serves(heap_a, |_| {}, |_| {}, |_| {}), None);
        });
        std::thread::sleep(Duration::from_millis(20));

        engine.worker_step(|h| {
            assert_eq!(h, heap_b);
            Some("promised_B")
        });
        switcher.join().unwrap();

        assert_eq!(engine.before_passes(&[pass_b]), vec!["promised_B"]);
    }

    /// Issue #750: `LARP_HEAP_AHEAD=order` records on title threads, so two
    /// refreshes can be recording at once. A submission asking for the first
    /// must wait for it even after a second refresh starts, and finishing the
    /// second must not release the wait.
    #[test]
    fn overlapping_order_passes_are_each_waited_for() {
        let engine = Arc::new(Engine::<&'static str>::new());
        let (first, claimed_first, _) = engine.claim_order(11);
        let (second, claimed_second, _) = engine.claim_order(12);
        assert!(claimed_first && claimed_second);
        assert_ne!(first, second);
        // A second caller for a frame already claimed shares its pass.
        let (same, claimed_again, _) = engine.claim_order(12);
        assert_eq!(same, second);
        assert!(!claimed_again);

        let e = Arc::clone(&engine);
        let asks_first = std::thread::spawn(move || e.before_passes(&[first]));
        std::thread::sleep(Duration::from_millis(30));
        assert!(!asks_first.is_finished(), "a submission must wait for its recording pass");
        // The second refresh finishes first: the first is still recording, so
        // the wait goes on and the second's list is kept for its own submission.
        engine.complete_order(second, Some("second"));
        std::thread::sleep(Duration::from_millis(30));
        assert!(!asks_first.is_finished(), "finishing another pass must not release the wait");
        engine.complete_order(first, Some("first"));
        assert_eq!(asks_first.join().unwrap(), vec!["first"]);
        assert_eq!(engine.before_passes(&[second]), vec!["second"]);
    }

    /// Issue #750: once an older refresh has finished, the newer one still
    /// being recorded must be waited for (one shared slot lost it).
    #[test]
    fn a_submission_still_waits_after_an_older_order_pass_finishes() {
        let engine = Arc::new(Engine::<&'static str>::new());
        let (older, _, _) = engine.claim_order(21);
        let (newer, _, _) = engine.claim_order(22);
        engine.complete_order(older, Some("older"));
        let e = Arc::clone(&engine);
        let asks_newer = std::thread::spawn(move || e.before_passes(&[newer]));
        std::thread::sleep(Duration::from_millis(30));
        assert!(!asks_newer.is_finished(), "the newer refresh is still being recorded");
        engine.complete_order(newer, Some("newer"));
        assert_eq!(asks_newer.join().unwrap(), vec!["newer"]);
        assert_eq!(engine.before_passes(&[older]), vec!["older"]);
    }

    /// Issue #750, end to end: two real ordered refreshes recording at once,
    /// each behind one title list in one `ExecuteCommandLists`.
    #[cfg(test)]
    mod overlapping_refreshes {
        use super::*;

        fn given_while_recording(ask_second: bool, frames: [u64; 2]) -> usize {
            assert!(order(), "run with LARP_HEAP_AHEAD=order");
            let heaps = [4, 4].map(crate::descriptor::test_view_heap_with_count);
            std::thread::scope(|s| {
                let mut held = [0, 1].map(|i| Some(heaps[i].host().expect("a D3D12 device").picks().lock().unwrap()));
                let start = |i: usize| {
                    let before = ENGINE.lock().next_pass;
                    let (heap, frame) = (&heaps[i], frames[i]);
                    let refresh = s.spawn(move || made_in_order(heap, heap.host().unwrap(), frame).unwrap());
                    while ENGINE.lock().next_pass == before {
                        std::thread::yield_now();
                    }
                    (refresh, before + 1)
                };
                let (first, first_pass) = start(0);
                let (_, second_pass) = start(1);
                let asked = if ask_second {
                    held[0] = None;
                    first.join().unwrap();
                    second_pass
                } else {
                    first_pass
                };
                let submission = s.spawn(move || ENGINE.before_passes(&[asked]).len());
                std::thread::sleep(Duration::from_millis(200));
                drop(held);
                submission.join().unwrap()
            })
        }

        #[test]
        #[ignore = "needs a D3D12 device and LARP_HEAP_AHEAD=order"]
        fn a_submission_waits_for_its_refresh_after_a_second_one_starts() {
            assert_eq!(given_while_recording(false, [11, 12]), 1);
        }

        #[test]
        #[ignore = "needs a D3D12 device and LARP_HEAP_AHEAD=order"]
        fn a_submission_waits_for_its_refresh_after_an_older_one_finishes() {
            assert_eq!(given_while_recording(true, [21, 22]), 1);
        }
    }

    /// Issue #749, end to end: two title lists, one behind each of two
    /// ordered refreshes, submitted in one `ExecuteCommandLists`. Each refresh
    /// list must be submitted exactly once.
    #[cfg(test)]
    mod two_in_one_submission {
        use super::*;
        use std::sync::atomic::AtomicU32;

        #[test]
        #[ignore = "needs a D3D12 device and LARP_HEAP_AHEAD=order"]
        fn two_refreshes_in_one_submission_are_each_submitted_once() {
            static SUBMITTED: [AtomicU32; 2] = [const { AtomicU32::new(0) }; 2];
            assert!(order(), "run with LARP_HEAP_AHEAD=order");
            let heap = crate::descriptor::test_view_heap_with_count(4);
            let host = heap.host().expect("a D3D12 device");
            let passes = [31, 32].map(|frame| made_in_order(&heap, host, frame).unwrap());
            // Count each refresh list as it is submitted.
            for (i, &pass) in passes.iter().enumerate() {
                let st = ENGINE.lock();
                let made = st.ready.iter().find(|r| r.pass_id == pass).unwrap();
                made.list.host().defer(move || {
                    SUBMITTED[i].fetch_add(1, Relaxed);
                });
            }
            // Two title lists, one behind each refresh, in one ExecuteCommandLists.
            let null: This = std::ptr::null();
            let id = &crate::resource::PAGEABLE_IIDS[1];
            let slot = |this: This, at: usize| unsafe { *(*this).table().add(at) };
            let (mut queue, mut allocator) = (null, null);
            let direct = [0u32; 4];
            assert_eq!(crate::queue::create(null, direct.as_ptr().cast(), id, &mut queue), 0);
            assert_eq!(crate::list::create_allocator(null, 0, id, &mut allocator), 0);
            let lists = passes.map(|pass| {
                let mut list = null;
                assert_eq!(crate::list::create_list(null, 0, 0, allocator, null, id, &mut list), 0);
                crate::list::host_list(list).unwrap().set_heap_ahead_pass(pass);
                let close: extern "system" fn(This) -> i32 = unsafe { std::mem::transmute(slot(list, 9)) };
                assert_eq!(close(list), 0);
                list
            });
            let execute: extern "system" fn(This, u32, *const This) = unsafe { std::mem::transmute(slot(queue, 10)) };
            execute(queue, 2, lists.as_ptr());
            assert_eq!([0, 1].map(|i| SUBMITTED[i].load(Relaxed)), [1, 1]);
        }
    }
}
