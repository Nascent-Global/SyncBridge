# Architecture

This page describes the pieces of SyncBridge, which one runs where, how they talk to each other, and how the repository is laid out. For what goes over the network, see [protocol.md](protocol.md).

## The pieces

| Piece | Where it is | Language | Runs on |
|---|---|---|---|
| core | `rust/crates/core` | Rust | Inside the desktop app, inside the Android app (through the mobile bridge), and inside the CLI |
| Desktop app | `rust/crates/desktop` | Rust, GPUI 0.3.0 | macOS, Linux and Windows |
| Mobile bridge | `rust/crates/mobile` | Rust, UniFFI | Android, as `libsyncbridge.so` |
| Android app | `android/` | Kotlin, Jetpack Compose | Android (minimum SDK 31) |
| CLI | `rust/crates/cli` | Rust, ratatui | A computer, in a terminal |

There is one shared engine. The phone runs the same `core` as the computer, so pairing, trust and the protocol exist only once. Kotlin does the screens and everything specific to Android. The desktop crate only draws state and sends commands. `core` has no interface code in it, which is why the CLI can use it too.

On Windows, `rust/crates/core/src/net/networks.rs` only knows the one network Windows would use by itself, and `folders.rs`, `user.rs` and the name cleaning in `net/receive.rs` have branches for Windows. The desktop app's Windows code is under `rust/crates/desktop/src/windows/`, with a tray in `tray/windows.rs` and the remote in `remote/windows.rs`. It calls Windows' own functions, which are declared by hand. On other systems that code is compiled into the test build and runs against a stand-in for those functions (`windows/pretend.rs`).

```mermaid
flowchart LR
  subgraph Computer["Computer: macOS, Linux or Windows"]
    D["Desktop app<br/>rust/crates/desktop<br/>GPUI"]
    DC["core<br/>Link, Session, Search"]
    D -->|"commands"| DC
    DC -->|"events, polled"| D
  end

  subgraph Phone["Android phone"]
    K["Android app<br/>Kotlin, Compose"]
    B["EngineBridge.kt"]
    E["Engine<br/>rust/crates/mobile<br/>libsyncbridge.so"]
    PC["core<br/>Link, Session, Search"]
    K -->|"Bridge interface"| B
    B -->|"UniFFI calls"| E
    E -->|"EngineEvent list, polled"| B
    E --> PC
  end

  DC <-->|"QUIC: the link, pairing"| PC
  DC -.->|"UDP multicast, both ways: finding each other"| PC
```

## core

`core` is split in two. The top level (`rust/crates/core/src/`) has plain data and helpers: `Transfer`, `Clip`, `Phone`, `folders`, `format`, `user`. The `net` module has everything that touches the network.

The types an interface uses, all exported from `rust/crates/core/src/net/mod.rs`:

| Type | File | What it is |
|---|---|---|
| `Identity`, `Fingerprint` | `net/identity.rs` | This device's certificate and key, and the 32-byte hash that other devices recognise it by |
| `Me`, `Device`, `Paired` | `net/paired.rs` | This device as others see it, a paired device, and the saved list of paired devices |
| `Session`, `Event`, `Code` | `net/session.rs`, `net/pairing.rs` | Pairing in the background: showing a code, using a code, asking a device nearby, being found |
| `Search`, `Found` | `net/nearby.rs` | Looking for devices on the local network |
| `Link`, `LinkEvent`, `Save` | `net/link.rs` | The lasting connection to the paired device |
| `FileToSend`, `FolderToSend` | `net/send.rs` | A file or a folder that is ready to send |
| `Details`, `Alert` | `net/details.rs`, `net/alert.rs` | What a device says about itself, and a notification from the phone |
| `Side` | `net/mod.rs` | Whether this device is the computer or the phone. It decides the ports |
| `Node`, `Connection` | `net/node.rs` | A QUIC endpoint and one connection on it. Interfaces rarely use these directly |
| `Error` | `net/error.rs` | Everything that can go wrong, in words a person can read |

The pattern is the same for `Session` and `Link`. An interface starts one, reads its events whenever it likes with `events()`, calls functions on it to ask for things, and drops it to stop. Nothing an interface calls waits for the network, with one exception: dropping a `Session` or a `Link` says goodbye to the other device first, which can take up to half a second (`GOODBYE` in `net/background.rs`).

## Threads

`core` never asks the interface for a runtime. It brings its own.

| Thread | Started by | What runs on it |
|---|---|---|
| "link" | `Link::start` | A single-threaded Tokio runtime. One task, the `Hub`, makes every decision. Other tasks wait for something slow and leave the hub a note |
| "pairing" | `Session::show_code`, `use_code`, `ask`, `be_found` | A single-threaded Tokio runtime for one pairing |
| "search" | `Search::start` | A plain loop with a UDP socket that asks who is there and collects answers |
| "ask paired" | The link, during each round of calling | A plain loop that asks where the paired device is |
| "beacon" | The link, and `Session::be_found` | A plain loop that answers questions from other devices |

The "link" and "pairing" threads are made by `Background` in `rust/crates/core/src/net/background.rs`. Events come out of them through a standard channel, and `events()` drains it without waiting. Commands go into the link through a Tokio channel. The discovery threads are made by `Running` in `net/nearby.rs`. Each one repeats a short step until its owner is dropped, and notices that within 100 milliseconds.

Looking through a folder before sending it can take a while, so it runs on Tokio's blocking pool (`FolderToSend::open` in `net/send.rs`).

## The desktop app

The desktop app runs on GPUI's main thread. Its state lives in entities that outlive the windows: `SyncBridge` in `app.rs`, the screens, and the two small windows. `background.rs` owns them all in a global called `Running`.

The `Link` belongs to the Files screen (`rust/crates/desktop/src/screens/files/transfers.rs`), and everything shares that one link. The Files screen polls it on a timer: every 40 milliseconds while a file is moving, every 200 milliseconds while the phone is here, and once a second while it is away. What it reads either changes its own list of transfers or is passed on as a GPUI event. `app.rs` subscribes to those events and hands them to the screen they belong to.

| `LinkEvent` | Becomes | Ends up in |
|---|---|---|
| `Here`, `Away` | `PhoneSeen` | `SyncBridge` in `app.rs`: the sidebar, the tray's status line, saving the phone's new address |
| `Offered` | `FileOffered` | The Files screen's list, and `background::file_offered`, which decides between the bubble and the big window |
| `Progress`, `Saved`, `Sent`, `Failed` | A new status on a `Transfer` | The Files screen, the bubble, the small sending window |
| `Clip` | `ClipArrived` | The Clipboard screen, and the computer's clipboard while sync is on |
| `Alert` | `AlertArrived` | The Alerts screen (`Notifications` in the code), and a system notification |
| `Details` | `PhoneDetails` | The battery line under the phone in the sidebar |
| `ClipSent`, `ClipFailed` | `ClipReached`, `ClipNotSent` | The clip's card on the Clipboard screen |
| `Stopped` | Every unfinished transfer fails | The Files screen shows the reason |

In the other direction, the Clipboard screen emits `ClipCopied` when something new is copied, and `app.rs` passes it to the Files screen's `send_clip`. `app.rs` also asks `about.rs` for the computer's details and passes them to `send_details`. That work runs on GPUI's background executor, because one of the system tools it calls is slow.

Other timers: the Connect screen checks its pairing sessions every 150 milliseconds, and the Clipboard screen looks for a new copy every 500 milliseconds.

More in [desktop.md](desktop.md).

## The Android app

The Android app has three layers.

1. **The engine** (`rust/crates/mobile`). `Engine` wraps `core` for one phone and one computer. See [engine.md](engine.md).
2. **The bridge** (`android/app/src/main/java/com/nascent/syncbridge/link/`). `Bridge` is an interface with everything the screens know and can ask for. `EngineBridge` is the real one. There is one `EngineBridge` for the whole app, held by `SyncBridgeApp`, so the connection outlives the screens.
3. **The screens** (Compose). They only know `Bridge`. Its values are Compose state, so screens redraw by themselves when something changes.

`EngineBridge` sends requests to the engine on one background thread, so they keep their order. It reads what happened by calling `Engine.events()` in a loop and puts the results into Compose state on the main thread. The foreground service, `LinkService`, does not own the connection. It watches the same state and keeps the notifications up to date.

More in [android.md](android.md).

## How a file from the computer reaches the phone's screen

```mermaid
sequenceDiagram
  participant DS as Desktop Files screen
  participant DL as Desktop Link thread
  participant PL as Phone Link thread
  participant EN as Engine
  participant EB as EngineBridge
  participant UI as Phone screens

  DS->>DL: link.send(path)
  DL->>PL: FILE stream with size and name
  PL-->>EN: Offered event waits in a channel
  EB->>EN: events() a few times a second
  EN-->>EB: EngineEvent.Offered
  EB->>UI: a new Transfer in Compose state
  UI->>EB: answerOffer(id, true)
  EB->>EN: accept(id, fd)
  EN->>PL: link.accept with an open file
  PL->>DL: YES
  DL->>PL: the file, then its checksum
  PL->>DL: YES, it was saved
  DL-->>DS: Sent event, read on the next poll
  PL-->>EN: Saved event waits in a channel
  EB->>EN: events()
  EN-->>EB: EngineEvent.Saved
  EB->>UI: the Transfer is Finished
```

The dotted arrows are events, and the answers to `events()`. An event waits in a channel until the interface asks. Neither interface is ever called back by the network code.

## The CLI

`rust/crates/cli` is a terminal program with a list of tools on the left (`src/tools.rs`). It exists to try `core` without a phone or without the desktop app.

| Tool | What it does |
|---|---|
| Show pairing code | Plays the computer and shows a code, on port 48370, or on any free one if that's taken |
| Enter pairing code | Plays the phone and uses a pasted code |
| Be a phone nearby | Plays a phone that the desktop app can find on the network |
| Find a computer | Plays a phone that looks for a computer and asks it to pair |
| Phone: connect | Starts a `Link` as the phone. Files dragged into the terminal are sent |
| Computer: connect | Starts a `Link` as the computer. The desktop app has to be closed, because both use the same port |
| File size, Clipboard text, Your name | Small checks of `format`, `Clip` and `user` |

Each role keeps its own identity and its own list of paired devices under `test-cli/computer` and `test-cli/phone` in the data folder (`rust/crates/cli/src/job.rs`), so both roles can run on one computer.

A program built on `core` that plays the computer for the phone is called a "stand-in computer". The CLI's "Show pairing code" and "Computer: connect" can serve as one.

## Where things are kept

| What | Computer | Phone |
|---|---|---|
| Identity (certificate and key) | `identity` in the data folder | `engine/identity` in the app's private files |
| Paired device | `paired` in the data folder | `engine/paired` in the app's private files |
| Settings | `settings` in the data folder | Android `SharedPreferences` named `settings` |
| Received files | `Downloads/SyncBridge` in the home folder | `Download/SyncBridge` in shared storage |

The data folder on a computer is `~/Library/Application Support/SyncBridge` on macOS, `$XDG_DATA_HOME/syncbridge` or `~/.local/share/syncbridge` on Linux, and `%LOCALAPPDATA%\SyncBridge` on Windows (`rust/crates/core/src/folders.rs`).

## Layout of the repository

| Folder | What it holds |
|---|---|
| `rust/crates/core` | Everything that has no interface: identity, pairing, finding devices, the lasting connection, the stream protocol, sending and receiving. Both apps and the command line tool use it |
| `rust/crates/desktop` | The desktop app |
| `rust/crates/mobile` | The bridge between `core` and the Android app. It builds into `libsyncbridge.so`, and UniFFI writes its Kotlin half |
| `rust/crates/cli` | A terminal tool for trying `core` without the apps. It can play the phone or the computer |
| `android/` | The Android app, in Kotlin with Jetpack Compose |
| `branding/` | The logo as SVG files, and `export.sh`, which regenerates the desktop icons from `icon.svg` |
| `build.sh` | Builds the apps into `output/`. See the [README at the top of the repository](../README.md) |
| `install.sh` | Installs the newest release on a Mac or on Linux |
| `VERSION` | The one version number that every part carries |
| `docs/` | These pages |

Inside `rust/crates/core/src`:

| Path | What it holds |
|---|---|
| `net/` | The network code. See [protocol.md](protocol.md) for a file-by-file account |
| `transfer.rs`, `clip.rs`, `phone.rs` | Plain data the desktop app and the CLI show: a file on its way, a piece of copied text, the paired phone |
| `folders.rs` | Where SyncBridge keeps its own files and received files on a computer |
| `format.rs` | Sizes and times as people read them ("1.4 MB", "2 hr ago") |
| `user.rs` | The user's first name, and the computer's name and kind |

## Where to start reading the code

1. `rust/crates/core/src/net/protocol.rs`. Its header comment lists every kind of stream in a few lines each.
2. `rust/crates/core/src/net/link.rs`. `Link` is the lasting connection. Its `LinkEvent` and its public functions are what both apps are built on.
3. `rust/crates/core/src/net/session.rs`, then `pairing.rs` and `number.rs`. This is how two devices come to trust each other.
4. For the desktop: `rust/crates/desktop/src/main.rs`, then `background.rs`, `app.rs` and `screens/files/transfers.rs`, which holds the `Link`.
5. For Android: `rust/crates/mobile/src/lib.rs` and `events.rs`, then `android/app/src/main/java/com/nascent/syncbridge/link/Bridge.kt` and `EngineBridge.kt`, then `SyncBridgeApp.kt`, `MainActivity.kt` and `Shell.kt`.
