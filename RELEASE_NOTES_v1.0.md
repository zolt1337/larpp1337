# larpp1337 v1.0 — Windows x64

First tagged `1.0` release of **larpp1337**, a personal, experimental fork of
[Larp More Better](https://github.com/larp-more-better/larp-more-better)
v0.9.0 (Moonshot) with the upstream v0.9.1 hotfix fixes merged.

This release ships built binaries for Windows x64. It is not source-only and
contains no game files, textures, saves, or other proprietary title data.

## Download

- `larpp1337-v1.0-windows-x64.zip` — desktop launcher (`larp-launcher.exe`),
  release manifest, licenses/notices, redistributable runtime libraries, and
  `tools\` with freshly built `larp_runtime.dll`,
  `larp_runtime_znver5.dll`, `larp_hal.dll`, `larp-convert.exe`,
  `larp-baker.exe`, `larp-shader-baker.exe`, `scarlett-gut.exe` and detour
  manifests.
- `SHA256SUMS.txt` — SHA-256 checksums for the zip and these notes.
- `RELEASE_NOTES_v1.0.md` — this file.

GitHub's automatic "Source code" archives are source snapshots only and are
not the playable package. See `docs/releases.md` for layout and upgrade steps.

## What is in v1.0

### Runtime performance, memory and fidelity

- Graphics and memory-scheduling work ported onto v0.9.0: single batched
  heap-ahead submits, ordered refresh waits, small-texture deduplication,
  post-warmup DXIL shedding, empty-submission range skipping, single-pass
  linear video uploads, and upscaler-aware streamed texture detail.
- VRAM and heap management: Windows card reserve (`LARP_CARD_RESERVE`),
  steadier descriptor retention, bounded compaction scans, earlier slab/heap
  trimming over the card target, direct-slab and owned-slab tightening, kept
  texture floor under target (`LARP_KEPT_FLOOR_MB`), alias-pool heap reuse,
  and save-buffer memory lending while a save waits.
- Draw/descriptor/host hot paths: in-place vertex-buffer views, retained input
  bindings, table-root write elision, per-thread in-flight range lookup cache,
  completion-reaper assistance (`LARP_REAP_ASSIST`), and pc-bindless record
  coalescing with an 8 MiB persistent reserve cap.
- Pacing and latency: Auto (VRR) frame pacing cap just under refresh, Reflex
  live-limit clearing, opt-in start pacing (`LARP_START_PACE`), Reflex 2 Frame
  Warp persistence, and Frame Warp with Streamline frame generation (opt-in).
- DirectStorage: default IO priorities preserved, FIFO status ordering and
  bounded barrier overrides, and the worker priority/duplication shield.
- Rendering and shaders: Vignette CB4 override for PC bindless pipelines,
  16:10 virtual HUD and baked map reticle hooks, local RT shadow fixes, glass
  and water reflection handling under Ray Reconstruction (glass guides and
  short reflection memory), opt-in full-rate opaque RT reflections and
  screen-space contact occlusion, the opt-in PT 6.3 profile
  (`LARP_PT_STABLE`), and batched sun-leaf alpha lowering.
- Shader baker: deduplicate passes sharing stage programs.
- Native/input/tools: first-person FOV camera handoff hook in `larp_runtime`,
  `cmpxchg16b` register pinning in the async order ring, standalone `.asi`
  plugin loading from `plugins\` / `bin\plugins\` without an XInput host,
  weather watchdog no longer gated on the save cheat flag, configurable
  performance overlay key (`LARP_PERF_OVERLAY_KEY`), `3840x1080` (32:9)
  resolution preset, and `LARP_MONITOR` support for initial window placement
  and first borderless entry.

### Launcher, setup and packaging

- `larpp1337` branding across launcher UI, window titles, executable metadata,
  logs, docs, and `%LOCALAPPDATA%\larpp1337`.
- Native root layout probing for DLSS 5 NR / Streamline / DLSS model folders
  under `bin\dlssnr`, `bin\streamline`, `bin\dlss`, `bin\sm86`.
- Windows 10 ReBAR `OPTIONS16` advisory in native preflight.
- Launcher updater skips unchanged files and rotates locked DLLs safely;
  release asset selection prefers `larpp1337`-prefixed ZIPs and verifies
  `SHA256SUMS.txt`.
- Launcher version is `1.0.0` and now accepts native `v1.0.x` installs in
  addition to compatible `v0.9.x`, `v0.8.x`, `v0.7.x` and legacy `v0.6.x`
  installs.
- Updated release guide, quick-start, FAQ, troubleshooting and third-party
  notices for the native v1.0 layout.

## Upgrading from earlier versions

- Extract the v1.0 package to a fresh folder. Keep your legally owned source
  title directory separate.
- Preserve `data\`, `lmb.toml`, and any `mods\`, `mfg\`, or `bin\dlssnr\`
  folders you use. Keep completed texture packs in `packs\` to avoid re-baking.
- This release uses cache version / shader cache epoch `v100-1`; let the
  runtime rebuild shader and pipeline caches once on first launch.
- On first run, `larp-launcher.exe` checks the native install and opens
  **Native Setup** if `larp.exe` or the runtime/HAL files need conversion.

## Verification and limitations

- Built from this repository's source tree with the fork's `dist`
  (x86-64-v3) and `release-znver5` runtime profiles, plus release builds of
  the launcher and helper tools.
- Unit and regression tests covering the ported changes pass on the build
  host (see `FORK_NOTES.md` for the test list). `larp-hle` has one known
  pre-existing `gameinput` test failure present on unmodified upstream HEAD;
  D3D12 hardware tests and some D3D12 SDK tests cannot run on the build host
  (no usable host D3D12 device / `0x887E0003`).
- **FPS, frame-time and GPU memory gains have not been measured on real
  hardware and are not claimed.** Test in-game on your own system with your
  legally owned title files.

## Notices

- No proprietary title files or copyrighted game assets are included.
- Only use title files you legally own. This fork does not host, link to, or
  endorse pirated copies, cracked builds, leaked developer builds, or
  pre-modded game dumps.
- Unofficial personal fork; not affiliated with or endorsed by the upstream
  project, Rockstar Games, Take-Two Interactive, Microsoft, or any other
  publisher or platform holder.
- Licensed under GPL-3.0-or-later; see `LICENSE`, `THIRD-PARTY.txt`,
  `CREDITS.md`, and the corresponding source at
  <https://github.com/zolt1337/larpp1337>.
