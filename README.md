<picture>
  <source media="(prefers-color-scheme: dark)" srcset="branding/wordmark-on-dark.svg">
  <img src="branding/wordmark-on-light.svg" alt="SyncBridge" width="320">
</picture>

SyncBridge makes an Android phone and a computer feel like one device. One phone with one computer, on the same Wi-Fi. There is no account and no server: the two talk to each other directly, and nothing leaves your network.

## What it does

- **Files and folders** go both ways. Nothing is saved without your yes.
- **The clipboard** is shared: text, links and pictures.
- **Notifications** from the phone show on the computer, and closing one there closes it on the phone.
- **The phone is a remote** for the computer: trackpad, keyboard, media keys and volume, and a pointer for slides.
- **Links** open on the other device.
- **Ring my phone** from the computer.
- **Share from anywhere**: the phone's share sheet, the Finder, the Share menu, or by dropping files on the icon.
- **It stays in the background** under its icon in the menu bar or tray, and finds the other device again by itself.

## Status

| | |
|---|---|
| Android 12 and later | Works |
| macOS on Apple silicon | Works |
| Linux, x86-64 | Untested |
| Windows 10 and 11, x86-64 | Untested |
| iPhone | Not planned |

## Install

Downloads for every system are on the [download page](https://nascent-global.github.io/Syncbridge/) and on the [releases page](https://github.com/Nascent-Global/Syncbridge/releases).

**Mac and Linux.** One line installs the newest release, and updates it when run again:

```bash
curl -fsSL https://raw.githubusercontent.com/Nascent-Global/Syncbridge/main/install.sh | sh
```

It needs no sudo. On a Mac the app goes into Applications. On Linux the program goes into `~/.local/bin` and SyncBridge is added to the app menu. To install one release in particular, put `SYNCBRIDGE_VERSION=v0.2.0` in front of `sh`.

**Mac, by hand.** Unzip `SyncBridge-mac-arm64.zip` and move SyncBridge into Applications.

**Linux, by hand.** `SyncBridge-linux-x86_64` is the program itself. Allow it to run with `chmod +x SyncBridge-linux-x86_64`, then start it.

**Windows.** `SyncBridge-windows-x86_64.exe` is the program itself. Run it. If Windows shows "Windows protected your PC", choose "More info", then "Run anyway".

**Android.** Open `SyncBridge-android.apk` on the phone, and allow your browser or file app to install it.

## Connect

1. Put both on the same Wi-Fi. A guest network doesn't count.
2. Open SyncBridge on the computer and on the phone.
3. On the phone, tap the computer when it's found. Both show a number: if they match, choose "Yes, they match" on the computer.
4. Or scan the code the computer shows, which connects at once.

That's done once. After that they find each other by themselves, and each app asks for the permissions it needs, with a line about what each is for.

### If they don't find each other

- Check that both are on the same network, and that the computer isn't on a VPN that hides it.
- On a Mac, allow SyncBridge under System Settings, Privacy & Security, Local Network.
- A firewall on the computer has to let SyncBridge receive on UDP ports 48368, 48371, 28373 and 28374. There's no need to switch the firewall off.
  - On Linux with firewalld or ufw, SyncBridge asks for that itself: press "Continue" on its "Local network" line, on the first start or in Settings under Permissions, and give your password in the window that opens. Or do it by hand:
  - With firewalld: `sudo firewall-cmd --permanent --add-port=48368/udp --add-port=48371/udp --add-port=28373/udp --add-port=28374/udp`, then `sudo firewall-cmd --reload`.
  - With ufw: `sudo ufw allow 48368,48371,28373,28374/udp`.
- Quit and reopen the desktop app.

### Nix on Linux

On x86-64 Linux, Nix can install the prebuilt release and its libraries. With flakes enabled:

```bash
nix profile install github:Nascent-Global/Syncbridge
```

Or add `github:Nascent-Global/Syncbridge` as a flake input named `syncbridge` and add
`inputs.syncbridge.packages.${pkgs.stdenv.hostPlatform.system}.default` to
`environment.systemPackages`.

## Build from source

```bash
./build.sh
```

shows a menu of what to build and puts the results in `output/`. `./build.sh all --check` says what's missing on your computer first.

| To build | Install first |
|---|---|
| Anything | [Rust](https://rustup.rs) |
| The desktop app on a Mac | Xcode, then `xcodebuild -downloadComponent MetalToolchain` |
| The desktop app on Linux | A C compiler, CMake, pkg-config, and the development files for fontconfig, xkbcommon, Wayland and X11 |
| The Android app | [Android Studio](https://developer.android.com/studio) with the NDK, `cargo install cargo-ndk`, and `rustup target add aarch64-linux-android x86_64-linux-android` |

To run the desktop app without bundling it:

```bash
cargo run --manifest-path rust/Cargo.toml -p syncbridge-desktop
```

To run the tests, with the desktop app closed:

```bash
cargo test --manifest-path rust/Cargo.toml --workspace
```

For the Android app, run `rust/crates/mobile/build-android.sh` once, then open the `android` folder in Android Studio.

## What's where

| Folder | |
|---|---|
| `rust/crates/core` | The engine: pairing, finding devices, the link, and what travels over it |
| `rust/crates/desktop` | The desktop app, made with [GPUI](https://www.gpui.rs) |
| `rust/crates/mobile` | The engine as the Android app loads it |
| `rust/crates/cli` | A command line tool for trying the link |
| `android` | The Android app |
| `docs` | [How it works](docs/README.md) |
| `website` | The download page: one static page that asks GitHub for the releases |

## License

[MIT](LICENSE). Icons are from [Phosphor Icons](https://phosphoricons.com) (MIT).
