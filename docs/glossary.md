# Glossary

The project uses plain words for its own things, in the code, in the notes and in the apps. This page lists them, with where each one lives.

## The two devices

| Word | Meaning |
|---|---|
| The computer | The Mac or Linux computer. `Side::Computer` in `rust/crates/core/src/net/mod.rs` |
| The phone | The Android phone. `Side::Phone` |
| Side | Which of the two a device is. It decides the ports, and who decides when both call at once |
| Me | This device as others see it: its identity, name and model. `Me` in `net/paired.rs` |
| Device | A device this one has paired with: its fingerprint, last address, name and model. `Device` in `net/paired.rs` |

## Trust

| Word | Meaning |
|---|---|
| Identity | A device's own certificate and private key, made on first start. `net/identity.rs` |
| Fingerprint | The BLAKE3 hash of a device's certificate. It is how devices recognise each other |
| Pairing | How two devices that have never met learn each other's fingerprint |
| Code | What the computer shows to be scanned: its address, its fingerprint and a secret, written as a `syncbridge://` link and drawn as a QR code. `Code` in `net/pairing.rs` |
| Number | The six digits both screens show when pairing without a code, like "482 913". People compare them. `net/number.rs` |
| Paired | The saved list of trusted devices. Both apps keep one device in it. `Paired` in `net/paired.rs` |
| Session | One pairing running in the background. `Session` in `net/session.rs` |
| Disconnect | Forget the paired device. It has to be paired again afterwards |

## Finding each other

| Word | Meaning |
|---|---|
| Question | A small UDP message sent to everyone on the local network. There are two: "who is here?" and "where are you?". `net/nearby.rs` |
| Search | Asking "who is here?" over and over, and collecting the answers. `Search` |
| Found | A device that answered a search. What it says about itself is only a claim. `Found` |
| Beacon | The part that answers questions. `Beacon` |
| Nearby | Devices found on the same network that can be paired with |
| Moved | A paired device that turned up at another address. `Paired::moved` |

## The connection

| Word | Meaning |
|---|---|
| Link | The lasting connection between the two paired devices. It reconnects by itself and carries everything. `Link` in `net/link.rs`. "Over the link" means on this encrypted connection |
| Line | Inside the link: one QUIC connection that both devices agreed to use. There can be two for a moment |
| Spare | A line that is left over after both devices called at once. It closes when nothing uses it |
| Hub | The one task inside the link that makes every decision |
| Note | What another task inside the link tells the hub |
| Call | One device trying to connect to the other. Both call |
| Round | One try at calling, at most 5 seconds long |
| PICKED | The first stream on a connection, by which the computer says "let's use this one" |
| Here | The other device is connected. `LinkEvent::Here`, and `Reach.Here` on the phone |
| Away | The other device cannot be reached. Nothing can be sent, and nothing is kept for later |
| Reconnecting | On the phone: the first seconds without the computer, before the app says "away" |
| Wake | Telling the link to check right now, because the network changed or the device woke up. `Link::wake` |
| Node | A QUIC endpoint: this device on the network. `Node` in `net/node.rs` |
| Stream | One exchange on the link. Each file, clip and so on gets its own. The kinds are FILE, FOLDER, CLIP, DETAILS, ALERT, PICKED and PING |

## What moves

| Word | Meaning |
|---|---|
| Offer | A file or a folder the other device wants to send. It waits for a yes or a no. `Offer` in `net/receive.rs`, `LinkEvent::Offered` |
| Take it, No thanks | The yes and the no to an offer, as the phone words them |
| Take without asking | The switch that answers yes to every offer from the paired device |
| Transfer | One file, or one folder with everything in it, on its way or done. `Transfer` in `rust/crates/core/src/transfer.rs` and in `link/Bridge.kt` |
| Clip | A piece of copied text, sent so the other device can paste it. `Clip` |
| Alert | A notification that showed up on the phone, sent so the computer can show it. `Alert` in `net/alert.rs`. The phone's unfinished tab for choosing apps is also called Alerts |
| Details | What a device says about itself: system, model, memory, battery and so on. `Details` in `net/details.rs` |
| Facts | Details as the phone's Home tab shows them, one line each. `Fact` in `link/Bridge.kt` |
| Inbox | Where received files go. `Downloads/SyncBridge` on the computer, `Download/SyncBridge` on the phone |
| Partial | A file or folder that is still arriving, under a hidden name. It deletes itself unless it completes |

## The phone app

| Word | Meaning |
|---|---|
| Engine | The Rust code the phone runs: `rust/crates/mobile`, built as `libsyncbridge.so`. `Engine` is its one object |
| Bridge | Two things. In Rust, the `mobile` crate is "the bridge" between Kotlin and `core`. In Kotlin, `Bridge` is the interface the screens talk to (`link/Bridge.kt`), and `EngineBridge` is the real one |
| Helper | The foreground service that keeps the app alive while it is closed. `LinkService` |
| Connect by itself | The choice to stay connected while the app is closed. The other choice is "Only while SyncBridge is open" |
| Notices | The phone's own notifications: the quiet one of the helper, one per offer, one for copied text. `link/Notices.kt` |
| Standing | What the helper has to tell at a given moment, as one value. `Standing` in `link/Notices.kt` |
| Stage | Everything before there is a computer, drawn as one scene. `Stage.kt` |
| Shell | The app once there is a computer: tabs and a bar at the bottom. `Shell.kt` |
| Slot | On the Files tab, where a file from the computer comes out like paper from a printer |
| Papers | On the Files tab, the three sheets behind the send button that can be flicked up to send |
| Bubble (phone) | On the Files tab, the speech bubble under the slot that holds the computer's question and then the progress |
| Sheet | A small panel over another app: the send sheet and the offer sheet |
| Keep running | The Settings page that lists what a phone needs so the helper is not stopped |
| Unfinished | Screens that only look right so far. `SHOW_UNFINISHED` shows them in the debug app only |

## The desktop app

| Word | Meaning |
|---|---|
| The big window | The main window with the sidebar and the screens |
| The small windows | The bubble and the sending window. `rust/crates/desktop/src/small/` |
| Bubble (desktop) | A small window that hangs under the menu bar icon when the phone sends a file. `small/bubble.rs` |
| Sending window | The small window that shows files handed in from outside on their way to the phone. `small/sending.rs` |
| Outside | Anything that reaches the app from outside its window: "Open With", the Dock icon, "Send to phone", the Share menu, the command line. `outside/` |
| Service | The macOS mechanism behind "Send to phone" in the right-click menu. `outside/service.rs` |
| Share extension | The small program inside the app that puts "SyncBridge" in the macOS Share menu. `share-extension/` |
| Tray | The icon in the menu bar on macOS or the system tray on Linux. `tray/` |
| The Dock rule | In the Dock while the big window is open, only in the menu bar once it is closed |
| Quietly | Started by the system at login, with `--in-background`, so no window opens. `startup.rs` |
| Surroundings | The network the computer is on and whether it just woke up. `screens/files/surroundings.rs` |
| Data folder | Where the app keeps its identity, its paired phone and its settings. `rust/crates/core/src/folders.rs` |

## Trying things without the other device

| Word | Meaning |
|---|---|
| Stand-in computer | A real program built on `core` that plays the computer for the phone, over the real protocol. The notes use the word for what the phone app was tried against on an emulator. The CLI's "Show pairing code" and "Computer: connect" can serve as one |
| Test CLI | `rust/crates/cli`. It can play either device |
| Pretend phone | A phone that lives inside the desktop app, in debug builds. It has a real `Link`, and its files never leave the computer. `rust/crates/desktop/src/pretend.rs` |
| Pretend computer | A fake computer inside the Android debug app, behind the "Try" chip. It has no network behind it at all. `android/app/src/debug/.../TryOut.kt` |

The difference matters: a stand-in and the pretend phone speak the real protocol. The pretend computer only feeds the screens made-up state.

## Design

| Word | Meaning |
|---|---|
| The notes | `design/desktop/BUILD.md` and `design/android/BUILD.md`: long running notes on what was built and why |
| The goal | `design/GOAL.md`: what SyncBridge is for, what it leaves out, and its stages |
| Stage (of the project) | One of the four steps in the goal: Connected, Shared, In control, Public |
| Mockup, picture | A drawing of a screen, written as a web page by a Python script in `design/`. Each change to the look gets a picture and an approval first |
| Round | One set of Android mockups, `round2` to `round10` in `design/android/` |
| The slanted edge | The shape that appears where things pass between the two devices, in both apps |
