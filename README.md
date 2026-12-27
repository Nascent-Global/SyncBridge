<picture>
  <source media="(prefers-color-scheme: dark)" srcset="branding/wordmark-on-dark.svg">
  <img src="branding/wordmark-on-light.svg" alt="SyncBridge" width="320">
</picture>

SyncBridge connects one Android phone with one Mac or Linux computer on the same Wi-Fi. There is no account and no server: the two devices talk to each other directly, and nothing leaves your network.

## What it does today

- **Files and folders** go both ways. Nothing is saved without your yes, unless you switch that off for your own device.
- **Copied text** syncs. What you copy on the computer is ready to paste on the phone. From the phone, "Send to Mac" in the text selection menu sends what you selected.
- **The phone's notifications** show up as notifications on the computer.
- **Sending from anywhere:** the phone's share sheet, and on a Mac the Share menu and "Send to phone" in the Finder.
- **It keeps running** with the window closed, and finds the other device again by itself.

Still to come: the phone as a trackpad and as a slide remote. Windows is being worked on and doesn't run yet. iPhone is not planned.

[The docs folder](docs/README.md) explains how it all works and what has and hasn't been tried.

## Install

Every release has the apps ready to use, on the [releases page](https://github.com/Nascent-Global/Syncbridge/releases): an APK for the phone, and downloads for a Mac, for Linux and for Windows.

On a Mac or on Linux, one line fetches the newest release for your computer, checks it against the release's list of checksums and puts it in place. Running it again later updates it:

```bash
curl -fsSL https://raw.githubusercontent.com/Nascent-Global/Syncbridge/main/install.sh | sh
```

It needs no sudo. On a Mac the app goes into Applications; on Linux the program goes into `~/.local/bin` and SyncBridge is added to your app menu. To take one release in particular, put `SYNCBRIDGE_VERSION=v0.2.0` in front of `sh`. While the repository is private the line only works with the GitHub tool installed and signed in (`gh auth login`), which the script then uses.

On Windows, unzip the download and run `SyncBridge.exe`. On the phone, open the APK.

### Build it yourself

One script builds everything from the source:

```bash
./build.sh
```

It shows a menu of what to build and puts the results in `output/`. To see what is missing on your computer before building anything:

```bash
./build.sh all --check
```

### You need

| To build | Install first |
|---|---|
| Anything | [Rust](https://rustup.rs) |
| The desktop app on a Mac | Xcode, then `xcodebuild -downloadComponent MetalToolchain` |
| The desktop app on Linux | A C compiler, CMake, pkg-config, and the development files for fontconfig, xkbcommon and Wayland (see below) |
| The Android app | [Android Studio](https://developer.android.com/studio) with the NDK, `cargo install cargo-ndk`, and `rustup target add aarch64-linux-android x86_64-linux-android` |

The phone needs Android 12 or newer.

### On a Mac

1. Build the app:

   ```bash
   ./build.sh desktop --release
   ```

2. Drag `output/SyncBridge.app` into your Applications folder and open it from there. Keep only one copy of the app on the Mac: with two, macOS may start the older one from the Share menu.
3. The first time, macOS asks whether SyncBridge may find devices on your local network. Allow it, or it can't see your phone.
4. To get "SyncBridge" in the Share menu, switch it on once: System Settings, General, Login Items & Extensions, Extensions, Sharing. "Edit Extensions…" at the bottom of any Share menu leads to the same place.
5. The first notification from your phone makes macOS ask whether SyncBridge may show notifications. Allow that too if you want them.

The app stays in the menu bar when you close its window. "Start with this Mac" is in its Settings.

### On Linux

The Linux version is written but has not been run by the people building SyncBridge so far. Expect rough edges, and please report them.

1. Install what the build needs. On Debian or Ubuntu that is likely:

   ```bash
   sudo apt install build-essential cmake pkg-config libfontconfig-dev libxkbcommon-dev libxkbcommon-x11-dev libwayland-dev libvulkan1
   ```

2. Build the app:

   ```bash
   ./build.sh desktop --release
   ```

3. Install it for your user. This copies the program to `~/.local/bin`, and adds it to your app menu with its icons:

   ```bash
   output/desktop-linux/install.sh
   ```

   To take it away again:

   ```bash
   output/desktop-linux/install.sh --remove
   ```

SyncBridge shows a tray icon through the StatusNotifier service. GNOME needs the AppIndicator extension for that; without an icon, closing the window quits the app.

### On Windows

SyncBridge builds for Windows and has never been started there. The engine, the command line tool and the desktop app build on one of GitHub's Windows machines. Until someone has tried it on a Windows computer, treat it as untested. `./build.sh desktop` runs in Git Bash and puts `SyncBridge.exe` in `output/desktop-windows/`.

### On the phone

1. Build the app. This also builds the engine, the part written in Rust:

   ```bash
   ./build.sh android
   ```

2. Put `output/SyncBridge-debug.apk` on the phone. With the phone connected by USB and USB debugging on:

   ```bash
   adb install -r output/SyncBridge-debug.apk
   ```

   Without a cable, copy the file to the phone and open it there. Android asks once whether your file manager may install apps.

`./build.sh android --release` builds a smaller app, but nothing signs it yet, so a phone refuses to install it.

### Connect the two

1. Put both on the same Wi-Fi. Both bands of one router count as the same network; a guest network does not.
2. Open SyncBridge on the computer and on the phone.
3. On the phone, pick your computer from the list, or scan the code the computer shows.
4. Both show a number. If they match, confirm. If they differ, cancel: someone else may be in between.

That is done once. After that they find each other by themselves.

Worth switching on, on the phone:

- **Keep SyncBridge running**, in Settings, walks through what your phone needs so that things arrive while the app is closed.
- **Show this phone's alerts**, on the Alerts tab, sends what arrives on the phone to the computer. The phone asks for permission to read notifications. On a Mac, allow banners for SyncBridge in System Settings, under Notifications, or they arrive silently.

### If they don't find each other

- Check that both are on the same network, and that the computer isn't on a VPN that hides the local network.
- On a Mac, look in System Settings, Privacy & Security, Local Network, and make sure SyncBridge is allowed.
- A firewall has to let SyncBridge receive on UDP ports 48368 and 48371 on the computer.
- Quit and reopen the desktop app.

## Work on it

```bash
cargo run --manifest-path rust/Cargo.toml -p syncbridge-desktop
```

runs the desktop app without bundling it. On a Mac, the Share menu, notifications and the Dock behaviour only work in the bundled app from `./build.sh desktop`.

```bash
cargo test --manifest-path rust/Cargo.toml --workspace
```

runs the tests. Quit the desktop app first: one test needs the port it listens on.

For the Android app, open the `android` folder in Android Studio. Run `rust/crates/mobile/build-android.sh` once before that, and again whenever the Rust code changes.

## What's where

| Folder | |
|---|---|
| `rust/crates/core` | Everything with no interface: pairing, finding devices, the link, what travels over it |
| `rust/crates/desktop` | The desktop app, made with [GPUI](https://www.gpui.rs) |
| `rust/crates/mobile` | The engine the Android app loads, and the script that builds it |
| `rust/crates/cli` | A command line tool for trying the link |
| `android` | The Android app |
| `docs` | [How it all works](docs/README.md) |
| `design` | [What it's for](design/GOAL.md), the mockups, and the build notes for the [desktop](design/desktop/BUILD.md) and the [phone](design/android/BUILD.md) |
| `branding` | The logo |

SyncBridge is free and open source, under the [MIT license](LICENSE).

Some artwork is from [Phosphor Icons](https://phosphoricons.com) (MIT).
