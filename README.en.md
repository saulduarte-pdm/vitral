<p align="center">
  <img src="docs/img/vitral-banner-en.png" alt="Vitral: two screens, a different wallpaper on each, and the app's compact window" width="100%">
</p>

<p align="center">
  <a href="README.md">Français</a> · <strong>English</strong>
</p>

<p align="center">
  <a href="https://github.com/saulduarte-pdm/vitral/releases/latest"><strong>Download</strong></a> ·
  <a href="docs/UTILISATION.md">User guide (French)</a> ·
  <a href="CHANGELOG.md">Changelog (French)</a>
</p>

Vitral rotates your pictures and videos as wallpapers, **one per monitor**, on
Windows 11. It was born on a real-time audio workstation, so it has to stay out
of the way. Between two changes it does not touch the disk and keeps no image in
memory.

One executable to run. No installer, no account, no telemetry.

## What it does

- **One wallpaper per screen**: images and videos, from the folders you choose.
  One video at a time, or one per screen if you turn the option on.
- **Favorites and bans**: a star to keep, a ban to never see again. Play only
  favorites, or everything but them.
- **Profiles**: several sets of folders, each with its own history.
- **Quiet by design**: it lives in the notification area and can freeze a screen
  covered by a full-screen app.
- **Global shortcuts**: next, previous, pause, favorite, ban.
- **Instant black**: one button blanks the wallpapers and locks the rotation.
- **Screensaver**: Vitral can also be the Windows screensaver.
- **Six languages**: French, English, Spanish, Portuguese, Hindi, Chinese.

## Install

1. Download `vitral.zip` from
   [Releases](https://github.com/saulduarte-pdm/vitral/releases/latest).
2. Extract it to a folder of yours, for example `%LOCALAPPDATA%\Vitral\`.
3. Run `vitral.exe`, add a picture folder, start.

> [!NOTE]
> The executable is not signed. On first launch SmartScreen may show "Windows
> protected your PC". Choose "More info", then "Run anyway".

The published version is **0.20.0** (2026-09-09). This page describes `main`,
which will become **0.21.0**: the Modern interface, the screensaver, per-screen
freezing and the "all but favorites" mode only arrive with it. Until then,
build from source to try them.

A new installation opens in Modern, shown above. If you already used Vitral, it
keeps Legacy; you can switch in Settings.

## Quiet first

- No image is decoded or loaded in RAM: the Windows shell paints the wallpaper,
  mpv plays the videos.
- No disk activity between two changes.
- No folder watching: folders are read on demand.
- No polling loop: the app sleeps until the next change.

## Privacy

No account, no telemetry, no Internet connection. Settings and history stay in
`%APPDATA%\Vitral`.

## Build

Windows 11, [Rust](https://rustup.rs/) and the Visual Studio Build Tools (C++).

```powershell
git clone https://github.com/saulduarte-pdm/vitral.git
cd vitral
rustc --edition 2021 -O -o tools/rustc_wrapper.exe tools/rustc_wrapper_bin.rs
cargo build --release
```

Videos also need an `mpv.exe` next to `target/release/vitral.exe`.

## License

Vitral's code is [MIT](LICENSE), copyright (c) 2026 SaulDuarte. The zip also
contains `mpv.exe`, a separate GPL program, and Rust libraries: see
[THIRD-PARTY-NOTICES.txt](packaging/store/THIRD-PARTY-NOTICES.txt).

The screens in the banner are an illustration. The window is a real capture,
taken on Windows 11 with test files.
