# Fork notes — `larpp1337`

This is a personal, experimental fork of
[larp-more-better](https://github.com/larp-more-better/larp-more-better).
It starts from a single import commit of **v0.9.0 — Moonshot** (upstream
`8f4174a`) and keeps this fork's changes as normal commits on top. The
improvements below were originally developed on the v0.8.1-era fork line and
ported onto v0.9.0.

It is not an official release and is not affiliated with the upstream project.
The GPL-3.0-or-later license, credits and lineage of the upstream project still
apply. **No proprietary title files or copyrighted game assets are included.**

## History

Upstream history is not copied into this repository's git log. The full
original history remains at
[larp-more-better/larp-more-better](https://github.com/larp-more-better/larp-more-better);
this fork starts from an import snapshot of v0.9.0 and records its own changes
on top. The GPL-3.0-or-later license and the upstream credits in `LICENSE` and
`CREDITS.md` are kept unchanged.

## Branding

The build, launcher, window titles, executable metadata, error and log text,
update/report links and default data folders are branded `larpp1337`
(`larpp1337 Launcher`, `%LOCALAPPDATA%\larpp1337`, release archives named
`larpp1337-v*.zip`, and GitHub links pointing at `zolt1337/larpp1337`).
Technical engine identifiers (`larp.exe`, crate names, `LARP_*` variables and
`lmb.toml`) and upstream attribution in `README.md`, `CREDITS.md` and this
file are kept unchanged.

## Improvements on top of v0.9.0

Already committed on the fork:

- `queue`: submit each heap-ahead list once in `ExecuteCommandLists` (#749)
- `heapahead`: wait for every ordered refresh being recorded (#750)
- `mips`: deduplicate identical small loaded textures (#775)
- `pipeline`: shed translated DXIL again after warmup when new code piles up (#796)
- `host`: skip range publication for submissions without writes (#811)
- `texevents`: copy a linear video plane into its upload in one pass (#871)
- `cardmem`: streamed texture detail follows the output behind upscalers (#673)

Added in the latest pass over the tree:

- `cardmem`: ask Windows to reserve part of the card for the game (#740).
  New `LARP_CARD_RESERVE` switch in `docs/environment-variables.md`;
  on by default for 3–12 GB cards, asks once before the swap chain is made.
- `descriptor`: keep views in steady use from being let go (#877).
  A view bound at a steady interval is no longer treated as idle.
- `mips`: read the compaction scan in parts under the handles lock (#792).
  The scan no longer holds the handles lock for the whole slot table at once.
- `draw`: key the own-table stage cache by the records too (#754).
  A table refilled in place with a view of another length no longer reuses
  the stale staged copy.
- `draw`: retain validated input bindings across repeated setters (#815) and
  build vertex buffer views in place for active slots (#807).
- `cardmem`: trim spare slab and heap memory sooner when over the card target
  (#822). Direct slabs only stop growing past the WDDM budget, owned slabs
  tighten growth slack and drop spare heaps once over target, emergency and
  pressure reclaims drain empty owned slabs, idle card heaps release after 1 s
  over target, and texture compaction enters at two blocks of slack when over
  target.
- `host`: cache in-flight range lookups per recording thread (#810). Constant
  views on a recording thread reuse the last published in-flight write ranges
  and gap without taking the shared lock until the next publication.
- `draw`: skip unchanged table root writes after checking fills (#813). A
  repeated bind of the same table with the same root keeps the bind cache
  valid unless a fill or replacement actually changed it.
- `host`: assist blocked completion releases (#868). When a submission reaches
  the completion reaper's item or byte pressure limit, a bounded helper thread
  can drain up to 32 completed objects at a time alongside the primary reaper,
  with a 250 µs head start for large count backlogs. Dequeue stays FIFO, flush
  accounts for both active batches, and `LARP_REAP_ASSIST=0` disables the
  helper.
- `draw`: apply the Vignette (Dark Edges) CB4 override on Moonshot PC bindless
  pipelines (#1048). When the runtime vignette is off, PC bindless draws build
  a per-draw patched CB4 bank with identity edge constants, and native PC
  packing falls back so the override is honored.
- `pc_bindless`: coalesce free material-record intervals and cap the persistent
  reserve at 8 MiB (#998). Transient emit pages grow from the bottom while
  persistent records grow from the top, the launcher forwards
  `LARP_PC_RECORD_MIB` unless overridden, and large buffers keep a 120 MiB
  emit-page share on a 128 MiB pool.
- `pacing`: make the saved Auto (VRR) frame pacing (`LARP_FRAME_PACING=auto`)
  cap shown frames just under the display refresh (#872). An explicit
  `LARP_FRAME_CAP` still wins.
- `pager`: keep the Series S stream pool budget on 8 GB cards when frame
  generation at 1440p or more is active (#885). Only a title pool already over
  the 4000 MiB tier ceiling is lowered to the 3200 MiB FG ceiling.
- `dstorage`: do not lower the title's I/O thread priorities by default (#878).
  `LARP_DSTORAGE_LOW_IO_PRIO=0` in the launcher; the runtime switch still
  selects the old behaviour explicitly.
- `dstorage`: order deferred status responses and bound barrier overrides
  (#842). Status arrays keep first-poll timestamps and serve class-3 requests
  FIFO, at most three barrier overrides are tracked, and
  `LARP_DSTORAGE_BARRIER_PRIO` selects the barrier priority.
- `dstorage`: guard the storage worker behind a priority/duplication shield
  and keep `set_thread_priority` and `read_exact_at` on the shield path (#844).
  New `LARP_DSTORAGE_SHIELD` switch and `dstorage/shield.rs` module.
- `smallpool`: make the title's 16-byte element pool larger at startup so it
  does not run out after about an hour and hit `int3` at `+0x3e425da` (#873).
  `LARP_SMALLPOOL_SCALE` defaults to `4`; documented in
  `docs/troubleshooting-and-crashes.md` and `docs/environment-variables.md`.
- `mips`: on cards under 19.5 GiB keep unused textures while the card is under
  its target instead of evicting on every trim (#879). The kept floor is a
  quarter of the reserve under target, zero past it, and `LARP_KEPT_FLOOR_MB`
  overrides it.
- `poolheap`: let the next alias-pool layout reuse a heap of the layout the
  title replaced once its members are released and its submissions finished
  (#854). Only heaps of the same flags and type, large enough and not more
  than a fifth larger, are reused.
- `dlssfg`: add the experimental Streamline driving correction
  (`LARP_DRIVE_FG=1|2`, default `0`) (#888). With the Streamline backend and
  `LARP_FG_CAMERA=projection`, while the player is driving, frame generation
  reprojects from the camera's own motion (`1`) or its rotation too (`2`).
  Driver state is read on the title thread when the dispatch is captured; no
  entity read or GPU readback is added to the present thread. Adapted to the
  fork's `CameraSource`/`StreamlineEarlier` layout.

- `pager`: lend memory to the title while a save waits for its 1.5 MB buffers
  (#884). A lowered streaming budget can otherwise refuse the save's own two
  allocations for more than the 100 frames the title waits, failing autosaves
  and manual saves. While either save request is pending, hand-outs are lent
  in the card's room without holding the budget under the lowered one; with
  no card room only the exact awaited buffer raises the budget, capped at the
  title's own budget. The two request addresses come from the addon table.

- Upstream v0.9.1 hotfix fixes merged from `8e9044a`:
  - `hudless`: scale a premultiplied UI plane of any size to the picture size
    for frame generation instead of dropping non-picture-size UI planes.
  - `sampler`: use the NVIDIA DLSS guide (not the softer Nyquist curve) for the
    default auto mip bias with Ray Reconstruction, fixing curved-surface mip
    rings.
  - `rrhit`: default `LARP_RR_REFLECTION_CUT` off (opt-in with `1`/`on`/`true`)
    to stop indoor speckles; `pane_switches` stays on by default.
  - `shader_replace`: default `LARP_GI_STEADY` off to stop vehicle ghosting;
    explicit `LARP_GI_STEADY=1` still enables it.
  - `bink_native`: fill the BT.709 video color matrix at `HBINK+0x60` so Bink
    video is not black.
  - `settings`/launchers: Startup movies Off skips only the intro; in-game video
    is never disabled. `graphics.movies` accepts `off`/`all`, defaults `off`,
    and old `intro` maps to `off`.
  - Launcher and settings-core updates included. The launcher package version
    was left at the fork's value.
  - `launcher/compat/v0.6/.gitattributes` now enforces LF on signed JSON and
    sha256 fixtures (upstream #1034), so Windows `core.autocrlf` checkouts keep
    the v0.6 fixture signature valid.

- `settings`: persist Reflex 2 Frame Warp across restarts (#1044). Startup
  now emits `LARP_FRAME_WARP=on` for the canonical `latency_mode = "frame_warp"`
  mode, and toggling Frame Warp updates `latency_mode` while dropping the
  stale legacy `frame_warp` key.

- `updater`: skip unchanged files and rotate locked DLLs (#1040). Files whose
  bytes already match the installed copy are skipped so locked identical DLLs
  (like `D3D12\D3D12Core.dll`) do not fail the update; changed in-use DLLs are
  renamed to `.dll.old`, rolled back on failure, and removed on next cleanup.

- `mods`: discover VISE's `xinput1_4.dll` and `bin/mods` in the Moonshot native
  layout (#1051). The proxy is loaded with `LOAD_WITH_ALTERED_SEARCH_PATH` so
  sibling runtime DLLs resolve from its own folder, and `<root>/bin/mods` plus
  its plugin host are picked up without duplicates.

- `hud`: support 16:10 virtual HUD with the baked SGA startup and bind the baked
  map reticle hooks (#1081). 16:10 outputs auto-enable the 16:10 virtual stage,
  publish the virtual HUD cells to the baked HAL, and bind the map cursor
  hooks from the baked observer table.

- `hooks`: opt-in high-speed vehicle streaming rule (#843). `LARP_STREAM_SPEED_RULE`
  defaults to `title`; `soft` allows rising bands up to 2/3 only while VRAM
  pressure is 0 and the oldest queued DirectStorage read is `<= 25 ms`, and
  `off` disables the speed demotion. DirectStorage only tracks queue age when
  `soft` is selected.

- `pt`: opt-in full-resolution screen-space contact occlusion for Standalone
  RTAO (`LARP_RTAO_SCREEN_SPACE=1`, default `0`) (#1065). Uses visible depth
  and normals when the screen-AO shader is built with DXC at build time;
  otherwise the regular ray-traced path stays active. The GPU test is compiled
  only with that shader.

- `shader` / `gpu`: local RT shadow fixes for blocky lamp and TV shadows on
  NVIDIA (#830). Compares numbers joined with a stale lane mask once per wave,
  keeps the title's `class << 6 | value` shadow-atlas layout and unpacks it to
  linear around the lighting via `larp-gpu::shadow_atlas`, translates local
  shadow programs with precise FP, runs the traced light-mask programs as whole
  waves, divides the Poisson denoiser's nine-sample sum by nine, and presets the
  checkerboard trace's two uninitialised f16 distances to infinity. The
  `shadow_atlas` pass was adapted to this tree's `barriers`/`resource` APIs
  (the deleted `rrraw` module is not used).

- `shader`: batch the checked-load lowering for sun leaf alpha (#1224). The
  lowerer materializes a buffer result once, anchors the sun leaf call to the
  instruction and reads its alpha kinds from the first checked dword; the
  `sun_alpha` corpus test now also translates through `emit::translate_pc`.

- `pacing` / `reflex`: clear a live Reflex frame-pacing limit when frame pacing
  switches off (#1228). Leaving a paced state sends an interval of zero while
  keeping Reflex on, clears the frame pacing override, sleep arm and applied
  limit, and retries while the driver still reports the limit stuck; unpaced
  ticks skip the pre-tick sleep while that stopped limit remains.

- `shader-baker`: deduplicate passes that share stage programs (#1313).
  Rectangle and ordinary manifests for the same program family now plan one
  pass with their rectangle coverage unioned, in first-seen order, including
  implicit first-stage entries.

- `framewarp` / `slfg`: Reflex 2 Frame Warp with Streamline frame generation
  (#1124). Before the UI composite, the title's back-buffer picture is
  reprojected to the newest input and DLSS-G is tagged with a bidirectional
  distortion field for that turn, so generated frames stay aligned while the
  interface is drawn over the turned picture. The HUD-less capture uses the
  turned picture, unlocker/SM86 proxies stay loaded only with
  `LARP_FRAME_WARP_WITH_FG=1` or an explicit DLL, and saved settings default
  that switch off. Settings-core and launcher contract copies were updated
  for allowing the unlocker beside Frame Warp.

- `pt`: PT6.3 profile and path-tracing optimizations (#1246). The opt-in
  `LARP_PT_STABLE=1` profile on NVIDIA Windows defaults the persistent TLAS
  rebuild cadence to every frame (`LARP_PTLAS_REBUILD_EVERY` still overrides),
  raises native material records to 256 MiB (`LARP_PC_RECORD_MIB` still
  overrides), sets separate bounce strength to zero, and selects optional early
  sun-blocker / guide-fill and filtered contact-AO shaders when DXC is
  available at build time. Shared changes apply even without the profile:
  per-list PT material binding lifetimes with batched holds, grouped descriptor
  row lookups, best-fit live-spare reuse that ages out incompatible pools, a
  hash filter for PTLAS destinations, fixed-count loop unrolling, `OwenSobol16`,
  single-proceed occluder queries, early sun-shadow traversal, and a leaner
  guide-fill shader.

- `reflex`: opt-in layer-owned start pacing (`LARP_START_PACE`, default off)
  (#1127). `on`/`auto` or a `1..60` millisecond margin holds each game tick
  just late enough for its frame to be posted before the submit thread is
  free, in place of the driver Reflex sleep; it stands down under a frame cap,
  when median `Present` time is under 5 ms, or when no frame was presented in
  the last 250 ms. `measure` keeps the driver sleep and logs frame-start timing
  and driver-reported card work/rest. New `crates/larp-gpu/src/reflex/start.rs`.

- `rt`: keep a ray for every point of glass and water at full rate (#1135).
  When RT Ultra gives a glass or water pane full-rate reflections, its four
  quality-row cull values become `NEVER_CULL` and the title's own values are
  restored when the pane returns to half rate.

- `rt`: skip the screen-space fallback for opaque reflections under Ray
  Reconstruction when `LARP_RR_REFLECTION_CUT` is on (#1136). The title's
  screen-space pick at `0x3592879` is patched to always decline the march, so
  those reflections are traced instead of reusing pieces of the last picture.

- `rr`: describe glass to Ray Reconstruction as its own surface (#1139). The
  glass prepass's pane normal, roughness, depth and hit distance are copied
  right where the pane is resolved, and after the guides are decoded they
  overwrite the glass pixels with the pane's dielectric specular albedo,
  normal, roughness and hit distance (borrowed from a same-facing neighbour
  when the pixel has no ray) and scale diffuse albedo by how much the pane
  reflects. The pane resolve also applies the bright-ray limit of 48 to the
  ray itself instead of to the exposure-multiplied value and no longer draws
  filled rays black. `LARP_RR_GLASS_GUIDES=0` turns the guides off; the two
  pane-resolve changes stay. New `crates/larp-gpu/src/rr_glass.rs` with two
  runtime-compiled compute shaders.

- `rr`: give glass reflections a short memory so still edges stop shimmering
  (#1176). A small pass right after pane resolve blends each reflection with
  what the pane showed the frame before (`0.9` of the old value in tone-mapped
  light), reprojecting the old value using the last camera, clamping it to
  the current 5x5 neighbourhood, and leaving/forgetting pixels without a ray.
  `LARP_RR_GLASS_MEMORY=0` turns it off and `diag.rr_glass_memory` changes it
  live. New `crates/larp-gpu/src/rr_pane_memory.rs`; pane-resolve dispatch now
  receives the camera for the memory pass.

- `gpu`: order phone photo readback before render-target reuse (#1274).
  The native item copy into a readback block now marks the rectangle-wave
  boundary on its backing list like `CopyTextureRegion`. For the observed
  960x536 RGBA8 phone snapshot footprint it also records full GPU waits
  before and after the copy (no CPU wait), so a repeated clear of the target
  cannot overwrite rows of the photo while it is being read back.

- `dlss-nr` / `streamline`: probe `bin/` subdirectories for the native root
  layout (`<root>\larp.exe`) (#1233, #1283). DLSS 5 NR models in
  `<root>\bin\dlssnr\{fp8,fp16,standard}`, `bin\streamline`, `bin\dlss`,
  `bin\sm86`, and `bin\dlssnr` model lookup are found by settings-core and
  the startup probe without overrides, while direct `<exe_dir>` paths keep
  precedence.

- `native`: wire the first-person FOV camera handoff hook in `larp_runtime`
  (#1282, follows #1240). The build-1.0.2.1 hook now installs after the
  baked selectors and before title threads start, and restores execute-read
  protection on the redirected call page (covered by a Windows test).

- `order-ring`: pin `cmpxchg16b` registers so the ring pointer can never be
  assigned `rbx` (#1250). Prevents `load16` from replacing its own address
  with `new_lo` and crashing on a zero pointer.

- `mods`: load standalone `.asi` plugins placed in `plugins\` or
  `bin\plugins\` when no XInput plugin host (VISE) or `LARP_PLUGIN_HOST`
  owns them (#1229). Covers both classic `bin\larp.exe` and native root
  layouts; `vise-*`/`vise_*` plugins and sidecars are left alone.

- `weather`: stop gating the watchdog on save cheat flag `0x7F0_28B3` and
  rely only on displayed clock advancement in both hosted and native
  watchdogs (#1182, fixes weather locks sticking when cheats were active).

- `overlay`: `LARP_PERF_OVERLAY_KEY` makes the performance panel toggle
  configurable (`F1`-`F24`, named keys, numpad, or hex VK; `off` disables)
  (#1227). Documented in `docs/environment-variables.md`.

- `display`: add `3840x1080` (32:9) to accepted resolution presets across
  the runtime, in-game UI, launcher whitelist, and settings-core copies
  (#1226).

- `window`: honour `LARP_MONITOR` for the initial title window placement
  (centred/fitted on the chosen monitor's work area) and the first
  borderless entry, while later manual Alt+Enter toggles follow the
  monitor the window is currently on (#1225). Documented in
  `docs/environment-variables.md`.

- `launcher`: clarify in the native preflight ReBAR advisory that Windows
  10 does not expose D3D12 `OPTIONS16` GPU upload heaps even with ReBAR
  enabled, and point Windows 11 users at the BIOS/driver requirement
  instead (#1235).

- `launcher` / `settings`: release `1.0.0`. The launcher now recognizes
  native `v1.0.x` installs (`EngineCompat::V10`, `native_series == (1, 0)`)
  alongside compatible v0.9.x, v0.8.x, v0.7.x and legacy v0.6.x installs, so
  a v1.0 package does not get rejected as an unsupported future version.
  Release metadata in `launcher/apps/larp-launcher/Cargo.toml` and
  `build.rs` was bumped to `1.0.0` / `1.0.0.0`.

### Ports after the v1.0 package (not built into the local v1.0 install)

- `trees`: let the change between tree models take 2x or 4x as long
  (#1128, upstream by brunofgmag). `LARP_TREE_CROSSFADE=2|4` widens the
  full-to-flat and flat-to-far model transitions instead of popping; unset
  keeps the title's distance. The visualsettings.dat getter hook is from
  vodka 0.9.1 `8cfadee4` by 0xcreate0 (GPL-3.0, credited in `CREDITS.md`).
  Needs build 1.0.2.1 and a full shader cache rebuild; read at start.
- `rr`: draw more samples of the reserve light in dark corners (#1126,
  upstream by brunofgmag). Contact occlusion cones run four rotations per
  pixel and the final gather lights each pixel with the weighted mean of
  four probes instead of one random draw. `LARP_LIGHT_MEAN=0` keeps the
  title's single draw; `LARP_LIGHT_WALK=1` walks probes in order. Default
  on costs about 0.3-0.6 ms/frame on the author's RTX 4080. Full shader
  cache rebuild required; both switches are part of the baked shader key.
- `rr`: blend raw reflections with the title's reserve light and settle
  rough surfaces (#1179, upstream by brunofgmag). With
  `LARP_RR_REFLECTION_CUT=1` (off by default), each raw opaque reflection
  ray is mixed with the reserve light the title keeps for it, held by the
  same samples each frame, while the title's own reflection lobe is kept
  for rough surfaces. `LARP_RR_RAW_LIGHT=0`, `LARP_RR_SETTLE=0` and
  `LARP_RR_SETTLED_ROUGH=0` turn the new pieces off;
  `diag.rr_settled_rough` changes the last live. Also warms the reserve
  light pipeline, captures the reflection ray's frame constants and own
  material, and widens the decode view heap from 12 to 16. Full shader
  cache rebuild required.
- `movies`: use the title's own Bink colour tables (#1335, upstream by
  sikrohytv125). The native Bink player hands the title the same limited
  BT.601 or full-range tables the title's player picks by the movie's
  0x10 flag, instead of always full-range BT.709, and reports the movie's
  own sound track count.
- `descriptor`: fit more view tables and wait for slots instead of
  dropping draws (#1339, upstream by sikrohytv125). Dynamic tables can
  split their slots into two runs around other tables' runs, and a
  recording thread whose slots are all held waits up to 400 ms for lists
  that have run to give some back instead of dropping a dispatch in a
  particle chain.
- `rr`: warm the wet-surface pass in the RR startup worker (#1334,
  upstream by sikrohytv125), instead of hitching the first frame that
  shows a wet surface for its roughly two-second compile.
- `heapfeed`: audit the explosion/fire compute shader's constant stores
  (#1142, upstream by binu3b3) by adding pipeline
  `e99d19aac5b0bcb4` to `AUDITED_ALIAS_PIPELINES`.
- `rt`: add `LARP_RT_ULTRA=gi` (#644, upstream by davemathews12; values
  from magomed8887-sys's larp-more-better-rdna2 `230cd8d`). Shortens GI
  and local-shadow history only, with no extra rays and reflections left
  alone; wired through lmb.toml environment building, the live F10
  setting, and the launcher registry/migrate token lists.
- `rt`: stop sun shadows of still objects breaking into dots (#578,
  upstream by manupa14). `LARP_FIRST_SPEED` (default on) stores zero speed
  for a drawable whose old position is the origin or whose first move is
  64 m or more in one frame. Retail build 1.0.2.1 (`b99f876b`) only;
  image hash and site bytes are checked before writing.
- `readback`: honour the destination corner and size of a texture read
  back (#606, upstream by davemathews12). The CPU path writes only the
  box the title asked for at its destination offset, keeping row tails,
  column offsets and array-slice gaps untouched instead of rewriting the
  whole destination row from offset zero; both `CopyTextureRegion` calls
  pass the destination x/y/z. Box origin, alignment, extents and
  pitch are checked, with empty boxes treated as no-ops. Pure-CPU tests
  added in `larp-gpu/src/resource.rs` and `list.rs`; no GPU readback was
  run on this host.

## Release v1.0

Tag `v1.0` is the first tagged fork release with built Windows x64 assets:
`larpp1337-v1.0-windows-x64.zip`, `SHA256SUMS.txt` and
`RELEASE_NOTES_v1.0.md`. The ZIP follows upstream's native Moonshot layout:
`larp-launcher.exe` plus `tools\` containing freshly built
`larp_runtime.dll` (x86-64-v3 `dist` profile), `larp_runtime_znver5.dll`
(AMD Zen 5 `release-znver5` profile), `larp_hal.dll`, `larp-convert.exe`,
`larp-baker.exe`, `larp-shader-baker.exe`, `scarlett-gut.exe`, detour
manifests and the upstream v0.9.0 redistributable runtime libraries
(SDL3, DirectStorage, Agility SDK, VC runtime, FSR, Streamline, XeSS).
`larp_hal.dll` is packaged from the upstream v0.9.0 release because
`larp-convert` pins its `HAL_SHA` (`66b97a85…`) and the HAL build's
title-specific `NVI_EXTRA_PLAN` input is not in this tree. Detour manifests
are staged with LF bytes so the pinned hashes (for example `cut10c_fixed.json`
`FIXED_SHA`) validate. `release-manifest.json` records version `1.0.0`, cache
epoch `v100-1` and per-file SHA-256/size; the ZIP stores forward-slash entry
names under `larpp1337-v1.0-windows-x64/`.
`docs/releases.md`, `docs/setup-and-quickstart.md`,
`docs/faq.md`, `docs/troubleshooting-and-crashes.md`,
`docs/launchers/README.md`, `README.md`, `THIRD-PARTY.txt` and
`launcher/distribution/README.txt` are updated for v1.0.

Not ported:

- #826 (`rrraw`): this tree no longer has `crates/larp-gpu/src/rrraw/`
  (raw Ray Reconstruction mismatch ring/state), so the patch has no target.
  The fork does not ship Ray Reconstruction hooks in v0.9.0.

## Verification

Checked on Windows x64 against `larp-gpu` unit tests:

- `cardmem::reserve::tests` — 4 tests passed
- `descriptor::stage::idle_tests::a_view_in_steady_use_is_never_let_go` — passed
- `mips::compaction_tests::a_look_reads_a_bounded_part_of_the_slots_under_one_hold_of_the_lock` — passed
- `mips::compaction_tests::a_look_drops_kept_textures_in_the_sparsest_heaps_only` — passed
- `draw::tests::in_place_vertex_updates_match_full_array_rebuild` — passed
- `draw::tests::repeated_input_writes_only_invalidate_views_read_by_the_recorded_layout` — passed
- `directslab::tests`, `ownedslab::tests`, `heaps::tests` (cardmem-related) and
  `texheap::compaction_tests` — 46 passed; 4 hardware-only tests ignored;
  `heaps::tests::private_data_failure_rolls_back_card_and_pc_buffers` fails on
  this host with D3D12 SDK configuration error `0x887E0003` (environmental,
  unrelated to this change)
- `host::flight_ranges::tests` — 3 tests passed
- `draw::tests::repeated_table_root_preserves_cache_only_without_refill_or_replacement` — passed
- `host::completion_reaper::tests` — 11 tests passed
- `draw::pc_pass::tests::vignette_target_for_bank_matches_only_the_target_table_cbv` — passed
- `pc_bindless::records::usage_tests` — 6 tests passed, plus
  `pc_bindless::tests::pc_bindless_list_pages_take_a_larger_free_room_once_their_share_is_full`
- `pacing::tests` — 19 tests passed
- `pager::tests::frame_generation_leaves_a_series_s_pool_on_an_eight_gb_card` — passed
- `larp-hle` `modules::dstorage` — 68 passed, 0 failed, 5 ignored
  (includes the #878, #842 and #844 tests)
- `larp-game` `hooks::tests` — 7 passed
- `larp` `smallpool::tests` — 5 passed
- `mips::kept_cap_tests` — 7 passed (includes the #879 kept-floor tests)
- `poolheap::replaced_tests` — 8 passed (includes the #854 heap-reuse tests)
- `pager::tests` — 51 passed, including the 4 #884 save-buffer lending tests
- `larp-game` `hooks::tests` — 7 passed; `cargo check -p larp --bin larp` passed
- `sampler::tests` — 18 passed (v0.9.1 hotfix)
- `shader_replace::gi_steady::tests` — 2 passed
- `rrhit::tests::opaque_reflection_cut_can_be_enabled_explicitly` — passed
- `hudless::tests::only_one_sdr_plane_is_tagged_as_premultiplied_ui` — passed
- `dlss_contract_audit` — 8 passed
- `larp-hle` bink_native movie test, `modules::bink::tests` (4),
  `settings::lmb_config::tests::startup_movies_off_skips_only_the_intro` — passed
- `larp-settings-core` — 47 passed
- launcher `startup_movies_never_disable_in_game_video` and
  `startup_movies_choices_keep_the_legacy_intro_default` — passed
- `larp-hle` `pipeline_env_emits_frame_warp_on_for_canonical_latency_mode` and
  `frame_warp_toggle_persists_across_migration_and_restart` — passed (#1044)
- launcher `unchanged_loaded_dll_is_skipped_without_failing_preflight` and
  `changed_in_use_dll_rotates_to_old_and_cleans_up_on_restart` — passed (#1040)
- `larp` `mods::fg_choice_tests::xinput_proxy_path_finds_root_and_native_bin_subdir`
  and `plan_installed_mods_discovers_bin_mods_and_plugin_host_in_moonshot_native_layout`
  — passed; `cargo check -p larp --bin larp` passed (#1051)
- `larp` lib `run::baked_v2::tests::cells_enable_16_10_virtual_hud_and_relax_pool_bounds`
  and `all_cell_indices_and_both_layouts` — passed; `larp-hle` `mapmouse::tests`
  — 14 passed (#1081)
- `larp-hle` `modules::dstorage` — 69 passed, 0 failed, 5 ignored (#843);
  `larp` `hooks::stream_speed::tests` — 4 passed; `larp-game` hook test and
  `cargo check -p larp --bin larp` — passed
- `larp-gpu` built and linked with #1065; `pt::tests::screen_ao` is gated on
  `screen_ao_shader` (DXC at build time) and did not run on this host
- `larp-shader` `--test scalar_number_or_mask` — 12 passed; `--test shadow_atlas`
  — 1 passed, 1 ignored; lib `lamp_shadow_tests` — 9 passed; `lds_preset_tests`
  — 4 passed; `nonrt_lowering_rules_cover_expected_hashes_and_key_distinctly`
  — passed (#830)
- `larp-gpu` `shadow_atlas::tests` — 3 passed; `cargo check -p larp-gpu --lib
  --features larp-formats/bcpack` passed (#830)
- `dlssfg::drive::tests` — 6 passed; `cargo check -p larp --bin larp` passed.
  `dlssfg::xefg_keep_tests` that create a D3D12 device fail on this host with
  the environmental D3D12 SDK configuration error `0x887E0003`; the other 88
  `dlssfg::` tests passed.
- `larp-shader` `--lib sun_alpha` — passed (#1224; corpus-gated test skipped on
  this host without `LARP_CORPUS_DXBC_DIR`).
- `larp-gpu` `--lib --features larp-formats/bcpack
  live_pacing_off_clears_reflex_limit_and_pacing_state` — passed (#1228).
- `larp-shader-baker` `passes::tests` — 6 passed (#1313).
- `larp-gpu` `framewarp::field::a_field_takes_small_turns_and_refuses_a_pole`,
  `slfg::menu_pause_tests::a_warp_s_field_is_tagged_then_cleared_and_nothing_is_added_without_one`
  — passed; `cargo check -p larp --bin larp` passed (#1124).
- `larp` `mods::fg_choice_tests::a_found_unlocker_yields_to_framewarp_unless_fg_is_allowed_or_its_dll_is_named`
  — passed; `larp-hle` `frame_warp_keeps_streamline_and_the_unlocker_only_with_frame_generation_allowed`
  and `ada_4x_through_the_unlocker_starts_with_frame_warp_only_where_both_are_allowed`
  — passed; `larp-settings-core` `mfg_and_warp_exclusions_and_refresh_limit_are_explicit`
  and `exhaustive_pipeline_matrix_has_no_silent_noops_or_broken_fixes` — passed
  in both the workspace and launcher copies (#1124).
- `larp-gpu` `--lib --features larp-formats/bcpack` targeted tests passed:
  `rt::live_parts_tests::full_live_spares_adapt_after_a_table_resize`,
  `rt::ptlas::tests::stable_cadence_keeps_explicit_overrides_and_default_policy`,
  `rt::ptlas::tests::destination_filter_preserves_colliding_slots_until_last_removal`,
  `descriptor::host::identity::tests::stable_records_respect_the_native_path_and_explicit_budget`,
  `draw::pc_pass::native::epoch_tests::view_marks_only_expose_this_draw_when_bindings_shrink_and_grow`,
  `deferred_batches_belong_to_each_recording_until_clear`, and
  `pt::tests::guide_holes_misses_and_unknown_geometry_have_distinct_outcomes`
  (#1246). The optional `pt_stable_shaders` tests and shaders require `DXC` at
  build time and did not compile on this host; GPU tests such as
  `pt_material_rotation_preserves_metadata_for_all_recording_lists` and
  `pt_material_subranges_keep_distinct_rows_until_the_list_is_abandoned` fail
  here with the environmental D3D12 SDK configuration error `0x887E0003`.
- `larp-gpu` `--lib --features larp-formats/bcpack` start-pacing tests passed:
  `a_frame_is_ahead_from_its_flip_until_its_present_returns`,
  `our_pause_takes_the_drivers_place_only_while_the_title_presents_and_no_cap_is_set`,
  `a_tick_with_frames_queued_ahead_is_held`,
  `the_card_rests_where_its_work_stops_inside_a_frame_and_before_the_next_one`,
  and `live_pacing_off_clears_reflex_limit_and_pacing_state` (#1127);
  `cargo check -p larp --bin larp` passed.
- `larp-hle` `--lib rtultra` — 35 passed, including
  `a_pane_at_full_rate_culls_no_ray_in_any_row_and_gets_its_stock_culls_back_when_it_stops`
  (#1135).
- `larp-hle` `--lib rtultra` — 36 passed, including
  `reflections_leave_out_the_last_picture_only_with_the_cut_under_ray_reconstruction`
  (#1136).
- `cargo check -p larp-gpu --lib --features larp-formats/bcpack` passed for
  #1139. Its GPU test
  `rrdecode::frontdoor::glass::tests::glass_in_front_is_told_as_its_own_surface_and_the_rest_is_left_alone_on_d3d12`
  could not run here: no D3D12 host device is available on this machine (same
  environmental failure as the other GPU tests).
- #1176: `cargo check -p larp-gpu --lib --features larp-formats/bcpack` and
  `cargo check -p larp --bin larp` passed;
  `rr_pane_memory::tests::an_image_behind_the_glass_is_found_where_the_last_camera_saw_it`
  passed and `settings::inbox::tests::the_memory_of_glass_changes_without_a_reset`
  passed. The D3D12 pane-memory GPU tests need the same unavailable host device
  and could not run here. (Running all `inbox::tests` in parallel can flake on
  the shared `last_inbox_seq` static; 41/41 pass with `--test-threads=1`.)
- #1274: `cargo check -p larp-gpu --lib --features larp-formats/bcpack` and
  `zero_gs_rect_wave_tests` (3 passed) passed. The regression test
  `photo_item_keeps_all_rows_across_target_reuse` is `#[ignore]`d as requiring
  a hardware D3D12 adapter with enhanced barriers and was not run here.
- Rename to `larpp1337`: `cargo check --workspace --all-targets` passed in
  `launcher/`; `larp-settings` 60 unit and 8 protocol tests passed;
  `larp-launcher` library filters passed (`updater` 45, `frontier` 95,
  `saves` 24, `achievements` 5, `mods::inventory` 3, `report` 28,
  `steam_shortcut` 6, `nv_heap` 19, `preflight` 23); launcher binary
  `every_tab_label_is_drawn_in_full_at_both_window_sizes` passed. The full
  launcher binary suite had 223 passed, 2 ignored, 2 symlink tests failed
  (`gui::legacy_cache::tests`, host symlink permissions), and
  `gui::smoke::smoke_exercises_all_destinations` failed because Steam was
  running (`Steam reopened`). `native_setup::tests::source_files_uses_microsoft_game_config_executable_name`
  also failed on a Windows filename-case expectation unrelated to branding.
- PowerShell launcher tests were not run: `pwsh` is not installed on this host.
- v1.0 batch (#1233, #1283, #1282, #1250, #1229, #1182, #1227, #1226, #1225,
  #1235): `larp-settings-core` 18 + 47 tests passed; `larp-hle` `settings::boot`
  27 tests, `lifecycle` 7, `settings::overlay` 57 passed; `larp` `first_person_fov`
  11 and `weather::tests` 12 plus `standalone_asi_in_bin_plugins_...` passed;
  `larp-gpu` `overlay::perf` 4, `nr::` 11, `monitor::` 2 passed; launcher
  `native_preflight` test passed; `cargo test -p larp -p larp-gpu -p larp-game
  -p larp-ingame-ui -p larp-hle --no-run --features larp-formats/bcpack` and
  launcher `cargo check -p larp-launcher -p larp-settings -p larp-settings-core`
  passed. `larp-hle` `gameinput` had one pre-existing failure on unmodified
  HEAD: `modules::gameinput::overlay::tests::start_held_while_the_chord_is_turned_off_is_released_and_never_sticks`
  ("RB reaches the chord row's tab"). GPU/in-game tests still cannot run on this
  host (no D3D12 device; `0x887E0003`).
- Launcher v1.0 support: `cargo test -p larp-settings -j 2 legacy` passed
  (5 passed, including `v09_and_v08_runtimes_are_native_while_v07_and_v06_stay_supported`
  with the new `v1.0.x` cases); `cargo test -p larp-launcher --lib
  v09_and_v08_runtimes_verify_natively` passed (now covers `v1.0.0` native and
  rejects `v1.1.0`).
- Release `v1.0` build: all release steps completed on this host with exit 0
  (`runtime-dist` x86-64-v3 Fat LTO, `runtime-znver5` Fat LTO, shader baker,
  `larp-convert`, `larp-baker`, `scarlett-gut`, `larp-hal`, launcher). The
  launcher was then rebuilt with the Windows Kits `rc.exe` on `PATH` so its
  icon, manifest and `1.0.0.0` version resource are embedded; its
  `--self-test` passed (`PASS v1.0.0 …`). The staged package was validated:
  every file in `release-manifest.json` matches its SHA-256 and size, the ZIP
  has 46 forward-slash entries under `larpp1337-v1.0-windows-x64/`, and
  `SHA256SUMS.txt` matches the ZIP and notes. No in-game/GPU test was possible
  on this host.

- Post-v1.0 port batch (not built into the local v1.0 install):
  - #1128: `cargo test -p larp-shader --lib tree` (12 passed);
    `cargo test -p larp-shader --test tree_crossfade` (1 passed).
  - #1126: `cargo test -p larp-shader --lib rr_raw` (11 passed at the
    time; 12 after #1179).
  - #1179: `cargo test -p larp-shader --lib rr_raw` (12 passed);
    `cargo test -p larp-hle --lib rtultra` (37 passed);
    `settings::inbox::tests::the_settled_rough_surfaces_change_without_a_reset`
    passed; `cargo check -p larp` passed. The `larp-gpu --lib
    --features larp-formats/bcpack frontdoor` tests ran 12 passed and 68
    failed only on this host's missing D3D12 device ("a host D3D12
    device").
  - #1335: `cargo test -p larp-hle --lib bink_native` (112 passed, 2
    ignored).
  - #1339: `cargo test -p larp-gpu --lib --features larp-formats/bcpack
    slotwait` (1 passed); descriptor D3D12 tests still fail on this host
    for want of a host D3D12 device.
  - #1334: covered by `cargo check -p larp` / the larp-gpu test build.
  - #1142: `cargo test -p larp-gpu --lib --features larp-formats/bcpack
    only_the_twenty_eight` (1 passed).
  - #644: `cargo test -p larp-hle --lib rtultra` (38 passed);
    `cargo test -p larp-hle --lib lmb_config` 56 passed and 2 async-writer
    timing tests failed once and passed on rerun; `cargo check -p
    larp-settings-core -p larp-launcher` in `launcher/` passed.
  - #578: `cargo test -p larp-hle --lib first_speed` (3 passed).
  - #606: `cargo test -p larp-gpu --lib --features larp-formats/bcpack
    readback_rows_tests` (4 passed) and `readback_extent` (1 passed);
    the earlier `readback` filter ran 17 passed / 7 failed / 7 ignored,
    every failure a host-device test ("no GPU host" / D3D12 SDK error),
    and `cargo check -p larp` passed.
  No in-game run or GPU timing was possible on this host.

Known gaps:

- `draw::table_memo_tests::a_table_filled_again_gets_a_view_of_the_new_length`
  is `#[ignore = "requires D3D12"]` and still needs a run on real D3D12 hardware.
- No in-game runtime, FPS or GPU memory measurement has been done on real
  gaming hardware for this pass; the release assets were built and packaged
  here, not run in the title.

## Branches

- `main` — imported v0.9.0 base plus all of the work above.
