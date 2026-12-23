# Building the SyncBridge desktop app

Target: the screens in `images/`. Tested with GPUI 0.3.0 on macOS.

## Order of work

The interface comes first. Networking comes after, using QUIC.

1. **Window and sidebar** (done)
2. **Files screen** (done)
3. **Connect screen**, the first screen (done)
4. **Clipboard screen** (done), then **Notifications, Trackpad, Slides and Settings**
5. **Finding, pairing and sending over QUIC**, desktop and Android together
6. **Menu bar, dark mode, packaging**

## How to split the code

- `crates/core`: devices, transfers, pairing, networking. No GPUI in here, so the CLI can use it too.
- `crates/desktop`: only draws state and sends commands.
- They talk through two channels: the UI sends commands ("send this file"), core sends events back ("64% done"). The UI never waits on the network.

## Step 1: window and sidebar (done)

The code is in `rust/crates/desktop/src/`:

```text
main.rs          starts the app and opens the window
app.rs           app state, shortcuts, window layout
assets.rs        builds the icons and artwork into the app
theme.rs         colours and sizes
screens/
  mod.rs         the list of screens, the pane and its header
  connect/       the first screen: looking for a phone
  files/         the Files screen
  clipboard/     the Clipboard screen
sidebar/
  mod.rs         the column and its collapse animation
  header.rs      room for the window buttons, and a place to drag from
  device.rs      the phone, or its colour bar when collapsed
  nav.rs         the rows: features, settings, collapse
ui/              shared pieces: buttons, segmented control, progress bar, icon...
```

- **State lives in the `SyncBridge` struct.** Change a field, call `cx.notify()`, and GPUI calls `render` again.
- **The sidebar is one flowing column.** Nothing has a fixed position. Icons stay still on collapse because both states use the same row padding, and the phone area is the same height in both.
- **Its content is laid out at the final width straight away**, and only the edge animates. Otherwise everything would shift about during the collapse.
- **To add an icon:** put the `.svg` in `assets/icons/` and add its path to the list in `assets.rs`.

## Step 2: Files screen (done)

- **No made-up data in the app.** With nothing to show, a screen gets a helpful empty state instead.
- `core/src/`: `transfer.rs`, `phone.rs`, `user.rs` (the person's first name) and `format.rs` (sizes and times as text).
- `screens/files/mod.rs`: the screen and its state. `row.rs`: the rows. `empty.rs`: the interactive empty screen.
- Files you choose or drop are added as "Waiting for phone". Nothing is sent yet.
- **`FilesScreen` is its own `Entity`**, so it keeps its state when you open another screen. Build the other screens the same way.
- `SyncBridge.phone` is `None` until pairing sets it. The sidebar shows an empty outline until then.
- `assets/art/` comes from Phosphor Icons (MIT). Keep its `LICENSE` file, and include it when you ship the app.
- Still to do: the real phone drawing in the sidebar.

## Step 3: Connect screen (done)

- `screens/connect/mod.rs`: the text. `radar.rs`: the signal animation, and the cards for phones that are found.
- **It doesn't search yet.** `ConnectScreen.phones` is always empty. Fill it once networking exists, and the cards appear by themselves.

## Step 4: Clipboard screen (done)

- `screens/clipboard/mod.rs`: the list, the open item and the "Send what I copy" switch. `empty.rs`: the interactive empty screen.
- **Nothing is synced yet.** `ClipboardScreen.clips` is always empty, and the switch only remembers its position while the app is open.
- The switch is off by default, because people copy passwords.
- `core/src/clip.rs` only holds text for now. Pictures need adding when syncing is built.
- `ui/drawings.rs` has the phone and laptop drawings. Reuse them in other empty screens.

## Step 5: networking, for later

- QUIC for everything between the computer and the phone. It includes TLS, so remember each device's certificate when pairing.
- Transfer: write to a temporary file, check a hash, then rename it.
- Build it in `core` and drive it from the CLI first. Connect the interface once that works.
- macOS asks before an app may use the local network. Add `NSLocalNetworkUsageDescription` in `bundle-mac.sh`, and design a screen for when it's refused.

## Things that affect the design

- **Clipboard from the phone can't be fully automatic.** Android 10 and later stops apps reading the clipboard in the background. Computer to phone can sync by itself; phone to computer needs a tap, such as a Quick Settings tile or the share menu. That's why the switch says "Send what I copy".
- **Notifications** need the user to turn on notification access for the Android app.
- **Trackpad and slides** need Accessibility permission on macOS. On Linux with Wayland, each desktop handles this differently, so test it early.
- **Menu bar or tray:** GPUI 0.3.0 has none, so this needs another crate, such as `tray-icon`.
- **Staying open after the window closes:** that's GPUI's default on macOS. Linux needs `QuitMode::Explicit`, and a tray icon so people can get back to the app.
- **GNOME on Wayland** doesn't draw a title bar, so SyncBridge will need its own there.
