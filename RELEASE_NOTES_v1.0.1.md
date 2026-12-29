# larpp1337 v1.0.1 — Windows x64 hotfix

Hotfix for **larpp1337 v1.0**, a personal, experimental fork of
[Larp More Better](https://github.com/larp-more-better/larp-more-better)
v0.9.0 (Moonshot) with the upstream v0.9.1 hotfix fixes merged.

This release ships built binaries for Windows x64. It is not source-only and
contains no game files, textures, saves, or other proprietary title data.

## Download

- `larpp1337-v1.0.1-windows-x64.zip` — desktop launcher (`larp-launcher.exe`),
  release manifest, licenses/notices, redistributable runtime libraries, and
  `tools\` with freshly built `larp_runtime.dll`,
  `larp_runtime_znver5.dll`, `larp_hal.dll`, `larp-convert.exe`,
  `larp-baker.exe`, `larp-shader-baker.exe`, `scarlett-gut.exe` and detour
  manifests.
- `SHA256SUMS.txt` — SHA-256 checksums for the zip and these notes.
- `RELEASE_NOTES_v1.0.1.md` — this file.

GitHub's automatic "Source code" archives are source snapshots only and are
not the playable package. See `docs/releases.md` for layout and upgrade steps.

## What changed

- **Native Setup conversion fixed.** `scarlett-gut.exe` built from Windows
  checkouts with `core.autocrlf=true` embedded `cut10c_fixed.json` with CRLF
  line endings, so its SHA-256 did not match the LF-pinned manifest staged by
  `larp-convert`. Setup stopped with
  `M6.2 needs both readback rows and cut10c_fixed.json`. The tool now compares
  against the pinned LF SHA-256, the hash-pinned manifest directories force LF
  line endings, and a regression test covers the embedded manifest.
- **Launcher version `1.0.1`** with the same runtime, HAL, shader baker,
  conversion tools and compatibility with existing `v1.0.x` installs.
- All v1.0 runtime, memory, pacing, rendering, launcher and packaging
  improvements remain included; see `RELEASE_NOTES_v1.0.md` for the full list.

## Upgrading from v1.0

- Extract the v1.0.1 package into a fresh folder. Keep your existing saves and
  configuration (`data\`, `lmb.toml`, and any `mods\` / `mfg\` folders you
  use).
- If Native Setup failed under v1.0 before creating `larp.exe`, point the new
  launcher at the same source title folder and run Native Setup again.
- The built-in launcher updater also offers v1.0.1 because the release
  manifest version is `1.0.1`.

## Verification

- `scarlett-gut` unit test
  `cut10c::tests::embedded_fixed_manifest_matches_larp_convert_pin` passed.
- The failing `scarlett-gut patch` invocation was rerun against the retail
  title executable with the packaged detour/byte-patch manifests: exit code 0,
  544 detours baked, 23 byte patches baked with SHA-256
  `261a174dfbfb73f5274e1eb839b265dc340bb19bd791b624e75e31242cf95dfc`, and
  output image SHA-256
  `4c84b798d380060bcdb57ef6c9a380d487873bcad927cfad85de206943548079`
  matching the keep-index0 Bink/HTTP rehost pin.
- `scarlett-gut verify` on that output returned `passed=true` with 387 extra
  detours and 23 byte patches verified and no errors.
- The v1.0.1 package was validated against `release-manifest.json` file hashes
  and sizes, forward-slash ZIP entries, and `SHA256SUMS.txt`. Real gameplay
  and GPU/FPS measurements were not available on this host.
