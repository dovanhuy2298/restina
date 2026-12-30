<p align="center"><img src="assets/icon.svg" width="112" alt=""></p>

# Restina

[![CI](../../actions/workflows/ci.yml/badge.svg)](../../actions/workflows/ci.yml)
[![License: MIT](https://img.shields.io/badge/license-MIT-blue.svg)](LICENSE)

A tiny Windows tray app that reminds you to rest your eyes every hour.

[Tiếng Việt](README.vi.md)

- **Small:** one executable of about 30 KB, no installer, no runtime.
- **Idle:** sleeps between reminders instead of polling.
- **Private:** no network access and no data collection.
- **No admin rights:** starts with Windows through your own user account.

The name is *rest* + *retina*. The app's texts are in
Vietnamese; see [Customise](#customise) to change them.

## Install

1. Download `restina.exe` from [Releases](../../releases).
2. Put it in a permanent folder, such as `C:\Tools`.
3. Run it once. From then on it starts when you sign in.

The executable is not code-signed, so SmartScreen may warn you. You can check
the download against the published SHA-256, or [build it yourself](#build).

## Use

Right-click the closed-eye icon in the notification area:

| Menu item | Action |
| --- | --- |
| **Nhắc thử** | Show a reminder now |
| **Thoát** | Quit until the next sign-in |

The hour is counted from when the app starts, normally at sign-in, and keeps
running while the screen is locked.

**No notification?** Turn off Do Not Disturb (Focus Assist on Windows 10).

**Moved the file?** Run it once from the new place to update autostart.

## Customise

Edit [`src/config.rs`](src/config.rs) to change the interval and the reminder
text, then rebuild. Menu labels are in [`src/tray.rs`](src/tray.rs).

## Build

With Docker, on any OS:

```sh
docker build --output=dist .
```

Or with Rust 1.78+ and MinGW-w64:

```sh
rustup target add x86_64-pc-windows-gnu
cargo build --release --target x86_64-pc-windows-gnu
```

The MSVC target is not supported.

## Uninstall

Quit the app, delete the file, then remove the autostart entry:

```bat
reg delete HKCU\Software\Microsoft\Windows\CurrentVersion\Run /v Restina /f
```

## Contributing

See [CONTRIBUTING.md](CONTRIBUTING.md). Licensed under [MIT](LICENSE).
