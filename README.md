<picture>
  <source media="(prefers-color-scheme: dark)" srcset="branding/wordmark-on-dark.svg">
  <img src="branding/wordmark-on-light.svg" alt="SyncBridge" width="320">
</picture>

Connects your Android phone and your computer: files, clipboard, notifications, and your phone as a trackpad or slide remote.

**Early days.** The desktop interface is being built first. Nothing connects to a phone yet.

## Build

```bash
./build.sh
```

Choose what to build from the menu. The results go into `output/`. To skip the menu, see `./build.sh --help`.

You need:

- **Desktop app:** [Rust](https://rustup.rs). On a Mac, also Xcode and its Metal toolchain (`xcodebuild -downloadComponent MetalToolchain`).
- **Android app:** [Android Studio](https://developer.android.com/studio).

To run the desktop app while working on it:

```bash
cargo run --manifest-path rust/Cargo.toml -p syncbridge-desktop
```

## What's where

| Folder | |
|---|---|
| `rust/crates/desktop` | Desktop app, made with [GPUI](https://www.gpui.rs) |
| `rust/crates/core` | Shared logic, with no interface |
| `rust/crates/cli` | Command line tool |
| `android` | Android app |
| `branding` | Logo |
| `design/desktop` | Mockups and the [build plan](design/desktop/BUILD.md) |

Some artwork is from [Phosphor Icons](https://phosphoricons.com) (MIT).
