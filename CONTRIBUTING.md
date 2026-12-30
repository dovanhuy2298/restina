# Contributing

Bug reports and pull requests are welcome, in English or Vietnamese.

## Scope

Restina does one thing with as little as possible. Please open an issue before
adding a feature, and expect questions about anything that adds a dependency,
a background thread or a settings window.

## Workflow

```sh
cargo fmt
cargo test --lib              # runs on any OS
docker build --output=dist .  # tests, then builds dist/restina.exe
```

CI also runs Clippy with warnings denied, and starts the app on real Windows.

## Code layout

| File | Role |
| --- | --- |
| `src/config.rs` | Interval and texts |
| `src/wide.rs` | UTF-16 helpers, unit-tested |
| `src/app.rs` | Hidden window, timer, message loop |
| `src/tray.rs` | Tray icon, reminder, menu |
| `src/startup.rs` | Start with Windows |
| `src/main.rs` | Entry point |
| `build.rs` | Embeds the icon and version info |
| `assets/` | Icon sources; run `make_icon.py` after editing them |

Logic that does not need Win32 belongs in the library (`src/lib.rs`), where it
can be tested. Every `unsafe` block needs a `SAFETY` comment.

## Releasing

1. Update the version in `Cargo.toml`, run `cargo test --lib` to refresh
   `Cargo.lock`, and move the changelog entries under the new version.
2. Commit, then `git tag v0.2.0 && git push origin main v0.2.0`.

The release workflow runs CI, then publishes the executable and its SHA-256.
