# SyncBridge documentation

SyncBridge pairs one Android phone with one Mac or Linux computer on the same local network. Windows is being added: it builds, and has never been started on a Windows computer. Once paired, the two stay connected over QUIC (an encrypted transport on top of UDP) and move things between them: files and folders, copied text, the phone's notifications, and a few details each device tells about itself. There is no account and no server. Using the phone as a trackpad and as a slide remote is planned but not built. Windows is not supported.

These pages describe the code as it is. Everything in them comes from the source or from the running notes in `design/desktop/BUILD.md` and `design/android/BUILD.md`. Where the notes and the code disagree, the code is what is described.

To build or install SyncBridge, see the [README at the top of the repository](../README.md). These pages do not repeat those steps.

## Map of the docs

| Page | What it covers |
|---|---|
| [architecture.md](architecture.md) | The pieces, which one runs where, how an event travels from the network to a screen, threads |
| [protocol.md](protocol.md) | Everything on the wire: identities, pairing, finding devices, the lasting connection, every kind of stream |
| [features.md](features.md) | What a person can do today, feature by feature, with switches, limits and a status for each |
| [desktop.md](desktop.md) | A map of the desktop app: modules, screens, running in the background, files from outside, settings |
| [android.md](android.md) | A map of the Android app: packages, the bridge, the foreground service, permissions, components |
| [engine.md](engine.md) | The Rust library the Android app loads: its functions, its events, how Kotlin polls it |
| [privacy-and-security.md](privacy-and-security.md) | What leaves each device, what is kept and for how long, permissions, honest limits |
| [status.md](status.md) | What is done, what is built but untested, what is not built, known gaps, the stages |
| [glossary.md](glossary.md) | The project's own words |

## Map of the repository

| Folder | What it holds |
|---|---|
| `rust/crates/core` | Everything that has no interface: identity, pairing, finding devices, the lasting connection, the stream protocol, sending and receiving. Both apps and the command line tool use it |
| `rust/crates/desktop` | The desktop app for macOS and Linux, drawn with GPUI 0.3.0 |
| `rust/crates/mobile` | The bridge between `core` and the Android app. It builds into `libsyncbridge.so`, and UniFFI writes its Kotlin half |
| `rust/crates/cli` | A terminal tool for trying `core` without the apps. It can play the phone or the computer |
| `android/` | The Android app, in Kotlin with Jetpack Compose |
| `design/` | `GOAL.md` (what SyncBridge is for, and its stages), the two `BUILD.md` notes, mockup pages and the Python scripts that write them, and `reel/` (a teaser video made from the drawings) |
| `branding/` | The logo as SVG files, and `export.sh`, which regenerates the desktop icons from `icon.svg` |
| `build.sh` | Builds the apps into `output/`. See the top-level README |
| `docs/` | These pages |

Inside `rust/crates/core/src`:

| Path | What it holds |
|---|---|
| `net/` | The network code. See [protocol.md](protocol.md) for a file-by-file account |
| `transfer.rs`, `clip.rs`, `phone.rs` | Plain data the desktop app and the CLI show: a file on its way, a piece of copied text, the paired phone |
| `folders.rs` | Where SyncBridge keeps its own files and received files on a computer |
| `format.rs` | Sizes and times as people read them ("1.4 MB", "2 hr ago") |
| `user.rs` | The user's first name, and the computer's name and kind |

## The mockups

The mockups are web pages in `design/desktop/` and `design/android/`, with pictures of them in each folder's `images/`. They are not written by hand. Python scripts next to them write the pages: `build.py`, `connect.py`, `pair.py` and `next.py` for the desktop; `build.py`, `states.py`, `default.py`, `home.py`, `choose.py`, `clearer.py`, `motion.py` and `round2.py` to `round10.py` for Android. The notes say each change to the look gets a picture and an approval before the app changes.

## Where to start reading the code

1. `rust/crates/core/src/net/protocol.rs`. Its header comment lists every kind of stream in a few lines each.
2. `rust/crates/core/src/net/link.rs`. `Link` is the lasting connection. Its `LinkEvent` and its public functions are what both apps are built on.
3. `rust/crates/core/src/net/session.rs`, then `pairing.rs` and `number.rs`. This is how two devices come to trust each other.
4. For the desktop: `rust/crates/desktop/src/main.rs`, then `background.rs`, `app.rs` and `screens/files/transfers.rs`, which holds the `Link`.
5. For Android: `rust/crates/mobile/src/lib.rs` and `events.rs`, then `android/app/src/main/java/com/nascent/syncbridge/link/Bridge.kt` and `EngineBridge.kt`, then `SyncBridgeApp.kt`, `MainActivity.kt` and `Shell.kt`.
6. `design/desktop/BUILD.md` and `design/android/BUILD.md` for why things are the way they are.
