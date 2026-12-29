# larpp1337 v1.0.1 downloads and upgrades

Download `larpp1337-v1.0.1-windows-x64.zip` from [Releases](https://github.com/zolt1337/larpp1337/releases/tag/v1.0.1).

This Windows x64 package is built from this fork's source tree and includes the desktop launcher plus freshly built runtime, HAL and setup tools. It does not contain game files, textures, saves or other proprietary title data. You must supply your own legally owned Xbox Series (GDK) title directory.

| Release file | Contents |
|---|---|
| `larpp1337-v1.0.1-windows-x64.zip` | Desktop launcher (`larp-launcher.exe`), release manifest, licenses/notices, redistributable runtime libraries, and `tools\` with `larp_runtime.dll`, `larp_runtime_znver5.dll`, `larp_hal.dll`, `larp-convert.exe`, `larp-baker.exe`, `larp-shader-baker.exe`, `scarlett-gut.exe` and detour manifests |
| `SHA256SUMS.txt` | SHA-256 checksum of the release ZIP (also used by the launcher's built-in updater) |
| `RELEASE_NOTES_v1.0.1.md` | Hotfix highlights and verification notes for this release |

GitHub's automatically generated "Source code" archives are source-only and are not the playable package.

## Package layout

```text
larpp1337-v1.0.1-windows-x64\
├── larp-launcher.exe
├── release-manifest.json
├── README.txt
├── LICENSE
├── THIRD-PARTY.txt
├── SDL3.dll
├── dstorage.dll
├── dstoragecore.dll
├── msvcp140.dll
├── vcruntime140.dll
├── vcruntime140_1.dll
├── D3D12\D3D12Core.dll
├── bin\
│   ├── fsr\
│   ├── streamline\
│   └── xess\
└── tools\
    ├── larp-convert.exe
    ├── larp-baker.exe
    ├── larp-shader-baker.exe
    ├── scarlett-gut.exe
    ├── larp_hal.dll
    ├── larp_runtime.dll
    ├── larp_runtime_znver5.dll
    └── *.json  (detour and cut manifests)
```

On first run, `larp-launcher.exe` opens **Native Setup** when the game files are not ready yet. Setup converts your legally owned title directory into a local native install (`larp.exe` in the install folder), choosing the standard runtime or the Zen 5 runtime when appropriate.

## Upgrading from earlier versions

Extract the new package into a fresh folder. Keep your existing saves and configuration:

- Copy `data\` (or back it up first), `lmb.toml`, and any `mods\` / `mfg\` / `bin\dlssnr\` folders you use.
- Keep completed texture packs in `packs\` if you want to avoid re-baking them.
- Shader and pipeline caches are invalidated when the runtime or shader cache epoch changes; let the new build rebuild them once.

The launcher's built-in updater checks this repository's GitHub Releases feed and selects the `larpp1337`-prefixed ZIP asset. `SHA256SUMS.txt` is used to verify the download.

## Verifying a download

```powershell
Get-FileHash .\larpp1337-v1.0.1-windows-x64.zip -Algorithm SHA256
Get-Content .\SHA256SUMS.txt
```

The hash must match the entry in `SHA256SUMS.txt` and the release page. Inside the ZIP, `release-manifest.json` lists the packaged files with their SHA-256 hashes and sizes.
