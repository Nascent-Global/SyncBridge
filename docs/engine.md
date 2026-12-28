# The engine

"The engine" is the Rust code the phone runs: the crate `rust/crates/mobile`, which wraps `core` for one phone and one computer and makes it callable from Kotlin.

Kotlin cannot call Rust by itself. Everything marked `uniffi` in this crate gets a Kotlin twin, written by the `uniffi-bindgen` tool, and that twin calls into the compiled library through JNA.

| File | What it holds |
|---|---|
| `rust/crates/mobile/src/lib.rs` | `Engine`, with everything the app may ask for |
| `rust/crates/mobile/src/events.rs` | `EngineEvent`, `Computer`, `Problem`, `EngineError`: what the engine answers |
| `rust/crates/mobile/src/keys.rs` | `SentKeys`: which notifications the computer may close |
| `rust/crates/mobile/src/bindgen.rs` | The small program that writes the Kotlin half |
| `rust/crates/mobile/src/tests.rs` | Tests that go the whole way as the app does |
| `rust/crates/mobile/uniffi.toml` | The Kotlin package name and the library name |
| `rust/crates/mobile/build-android.sh` | Builds the library for Android and writes the Kotlin half into the app |

## How it works

There is one `Engine` per app. It remembers who this phone is (its identity) and which computer it belongs to (its one paired device), in the folder it is given.

The app asks for things with the functions of `Engine`. It reads what happened with `Engine::events`, a few times a second. There are no callbacks from Rust into Kotlin.

Nothing in the engine waits for the network, with one exception: ending a pairing or a connection says goodbye first, which can take half a second. So the app calls every function from a background thread.

Inside, `Engine` holds a `Search`, a pairing `Session`, a second one that answers computers looking for phones, a `Link` and the paired `Device` behind one lock (`State` in `lib.rs`). These are the same `core` types the desktop app uses. See [architecture.md](architecture.md#core).

## Functions

Rust names are given here. In Kotlin they are in camel case: `stop_looking` is `stopLooking`. Functions marked "can fail" throw `EngineException` in Kotlin.

### Starting

| Function | What it does |
|---|---|
| `Engine::new(folder, name, model)` | Creates the engine. `folder` is the app's own folder, `name` is what the phone is called, `model` is what it is. It makes the identity on the first start, loads the paired computer, and starts the link if there is one. Can fail |
| `fingerprint()` | This phone's fingerprint, as 64 hexadecimal characters. Can fail |
| `computer()` | The computer this phone belongs to, if any |

### Finding and pairing

| Function | What it does |
|---|---|
| `look()` | Starts looking for computers on the network. Android must have allowed that. While nothing is paired, a computer that looks for phones hears that this one is near. It can't pair that way: one that asks is told no, and the app never hears of it. Can fail |
| `stop_looking()` | Stops looking, and being heard of. Call it when the app leaves the screen, and `look` when it is back. Both are quick and can be called twice. A pairing that was started with `connect` goes on |
| `nearby()` | The computers that answered lately, in the order they were found |
| `is_blocked()` | True when the network cannot be searched: no connection, or no permission. The Kotlin app does not call it |
| `connect(id)` | Asks a computer from `nearby` to pair: the one tap. Both then show a number, and the engine says yes for the phone by itself, so only the computer's person answers. Can fail |
| `use_code(code)` | Pairs with the computer whose QR code said `code`. Can fail, also when the address in the code is not on a local network |
| `answer_number(number, matches)` | The way out while a number shows: a no ends the pairing without an event. `number` is the one that was on the screen, and a no never counts for another one. A yes does nothing, because the engine has said it already |
| `stop_pairing()` | Ends the pairing that is under way |
| `disconnect()` | Forgets the computer, and tells it so if it is connected. It has to be paired again afterwards. A pairing that is under way ends, and one that had just worked is forgotten too. Also call it after `Forgotten`. Can fail, and then the two are still paired |

A pairing can work just before the app ends it. Then the computer counts the two as paired, so the engine does too: `stop_pairing`, `stop_looking`, `connect`, `use_code` and a no are all followed by `Paired` in that case, and `connect` and `use_code` start nothing new.

### The connection

| Function | What it does |
|---|---|
| `wake()` | Call this when the network changed, the phone woke up, or someone tapped "Try again". If the link had given up or never started, it starts a new one. Can fail |

### Files

| Function | What it does |
|---|---|
| `send(fd, name, size)` | Offers a file to the computer. `fd` is an open file, which now belongs to the engine. Returns the id that later events carry. Can fail |
| `accept(id, fd)` | Says yes to a file. It is written into `fd`, an open and empty file, which now belongs to the engine |
| `accept_folder(id, place)` | Says yes to a folder. It is saved in `place`, a folder the app may write to, under its own name, or "name (2)" if that is taken |
| `decline(id)` | Says no to an offer |
| `cancel(id)` | Stops one file, in either direction |

The file descriptors are how Android's rules are met. Android hands apps open files instead of paths. The Kotlin side opens the file, detaches the descriptor, and passes the number. From then on the engine owns it and closes it when done (`owned` in `lib.rs`).

There is no function for sending a folder from the phone.

### Text, notifications, details

| Function | What it does |
|---|---|
| `send_clip(text)` | Sends copied text to the computer. `ClipSent` or `ClipFailed` follows, with the id this returns. Can fail |
| `send_alert(key, app, title, text)` | Shows a notification from this phone on the computer. Nothing follows. While the computer is away it is dropped |
| `send_alert_gone(key)` | Takes a notification away on the computer. `key` is what it was sent with. Nothing follows. While the computer is away it is dropped |
| `open_remote()` | Asks to be the computer's trackpad and slide remote. Call it when that screen opens. `RemoteOpened` or `RemoteRefused` follows |
| `ask_remote()` | Asks the person at the computer to allow the remote. `RemoteAnswered` follows, after 2 minutes at the latest. Calling it again before that does nothing |
| `set_alerts_on(is_on)` | Whether this phone's notifications are shown on the computer: the switch is on and Android allows it. Call it at start, when it changes, and after pairing or disconnecting. The computer hears it right away |
| `answer_alerts(is_on)` | Replies to `AlertsAsked`. Say yes once it works, after `set_alerts_on(true)` |
| `close_remote()` | Call it when that screen goes away. The computer lets go of everything that is held down |
| `remote_move(dx, dy)`, `remote_scroll(dx, dy)` | The pointer, or the fingers, moved this far, in points. Positive is right and down. Does nothing unless the remote is open, like the next two. Movements are added up, so call it for every touch |
| `remote_button(button, is_down)` | `RemoteButton` is `Left` or `Right`. A click is a call with true and one with false |
| `remote_key(key, is_down)` | `RemoteKey` is `Next` or `Back`, for slides |
| `remote_still_down()` | A finger is still down. Call it every half second while a button or key is held, from the screen itself. After a second and a half without this or any input, everything is let go on the computer |
| `send_details(os, battery, is_charging)` | Tells the computer about this phone: the system, like "Android 16", and the battery from 0 to 100. Nothing follows |

### What the computer has to say it can do

Each of these only works with a computer that said it can do it, in the `Details` event. Without that the call does nothing or says so, and nothing is sent.

| Function | What it does |
|---|---|
| `set_can(open_links, take_pictures, close_alerts, ring)` | What this app can do: ask its person about a web address and open it, take pictures on the clipboard, close a notification that was closed on the computer, and ring. All off until it's called. Call it at start and when one changes. The computer hears it right away. What's off never comes as an event. It stays when another computer is paired |
| `offer_address(address)` | Offers a web address, to be opened on the computer if its person says yes. Returns the id of `AddressAnswered`. One waits at a time: a new one takes the place of the one before, which gets `NoAnswer`. Can fail, when the text isn't a web address that passes `web_address` |
| `answer_address(id, opens)` | Replies to `AddressAsked`. The app opens the address itself after a yes |
| `send_picture(bytes)` | Sends a copied PNG or JPEG to the computer. Returns the id of `ClipSent` or `ClipFailed`. Fails with `EngineError.TooBig` when it's over 5 MB, before anything is sent, so the app can offer to send it as a file. Fails too when it isn't a PNG or a JPEG |
| `take_picture()` | The picture that the computer copied, after the `Picture` event: `CopiedPicture` with `is_png` and `bytes`. It's the newest one, handed over once |
| `remote_media(key, is_down)` | `MediaKey` is `PlayPause`, `Next`, `Previous`, `VolumeUp`, `VolumeDown` or `Mute`. Pressed and let go like `remote_key`. Needs `takes_media` |
| `remote_spot(is_on)` | The spot around the computer's pointer, for slides. Needs `shows_spot` |
| `remote_volume(level)` | Sets how loud the computer plays, from 0 to 100, for a slider. Call it for every move of the slider: they are added up to the last. Needs `volume` in the details |
| `remote_mute(is_muted)` | Switches the computer's sound off or on again. Needs `volume` too |
| `ring_stopped()` | Someone stopped the ring on the phone. The computer hears it. No `RingStop` follows |

Two functions that don't need an engine:

| Function | What it does |
|---|---|
| `web_address(text)` | The web address that the text is, with its scheme in small letters, or nothing. The same check the engine uses on both devices before an address is shown or opened |
| `max_picture_bytes()` | 5,242,880. Look at a file's size before reading it |

`send_alert` remembers the key it was called with while the computer is connected, and `send_alert_gone` forgets it. That's how `AlertClosed` only ever names a notification that this phone sent since the computer arrived: at most 256 keys of at most 1,024 bytes are remembered, the oldest is forgotten first, and all of them when the computer goes away.

### Reading what happened

| Function | What it does |
|---|---|
| `events()` | Everything that happened since the last call, oldest first. Pairing events come before link events |

## Events

`EngineEvent` in `rust/crates/mobile/src/events.rs`. Ids are signed 64-bit numbers here, because that is what Kotlin has. An id is never used again while the app runs, also not after `Stopped` and `wake` or after pairing with another computer.

| Event | Fields | Meaning |
|---|---|---|
| `Number` | `number`, `name` | The number to show after `connect`, while the person of the computer called `name` compares it with theirs. The engine has said yes for the phone already. `Paired` or `PairingFailed` follows, and `answer_number` with a no is the way out |
| `Paired` | `computer` | Both trust each other from now on. The engine has replaced any earlier computer and started connecting |
| `PairingFailed` | `why`, `reason` | Pairing did not work. `why` is a `Problem`. `reason` is English text for the log |
| `Here` | | The computer is connected. The engine has saved its address, so next time it calls there first. Also comes again when the computer has another address |
| `Away` | | The connection is gone. The engine keeps trying. Nothing can be sent until `Here` |
| `Forgotten` | | Someone disconnected this phone, on the computer. Follows `Away`. The engine has stopped connecting, and `wake` does nothing. Call `disconnect` to forget the computer here too |
| `Offered` | `id`, `name`, `size`, `files` | The computer wants to send this. `files` is the number of files when it is a folder, and then `size` is all of them together. Answer with `accept`, `accept_folder` or `decline` |
| `Progress` | `id`, `bytes`, `size` | How far a file is, in either direction |
| `Saved` | `id` | A file or folder from the computer is complete |
| `Sent` | `id` | The computer has the file |
| `Failed` | `id`, `reason` | One file did not make it |
| `Clip` | `text` | The computer copied this text |
| `ClipSent` | `id` | The computer has the text that was sent |
| `ClipFailed` | `id`, `reason` | It does not have it |
| `Details` | `os`, `model`, `chip`, `memory_used`, `memory_all`, `disk_free`, `disk_all`, `battery`, `is_charging`, `uptime`, `version`, `allows_remote`, `takes_text`, `opens_links`, `takes_pictures`, `takes_media`, `shows_spot`, `volume`, `is_muted` | What the computer said about itself. Each field is missing when the computer could not find it out. The four from `opens_links` on are false from an older computer. `volume` is how loud it plays from 0 to 100: it comes again when that changes, at most four times a second, and it's missing from a computer that can't tell |
| `Picture` | `is_png`, `size` | The computer copied a picture. Get it with `take_picture` |
| `AddressAsked` | `id`, `address` | The computer's person would like this web address opened here. `address.text` is the address, which was checked. Ask, and call `answer_address`. One at a time |
| `AddressAskOver` | `id` | Nobody waits for that answer any more. Take the question away |
| `AddressAnswered` | `id`, `answer`, `wait` | What became of `offer_address`, with the values of `RemoteAnswer` |
| `AlertClosed` | `key` | The computer's person closed this notification there. `key.text` is the key that `send_alert` was called with |
| `RingStart` | | Ring now, until `RingStop` |
| `RingStop` | | Stop ringing. Always comes, a minute after `RingStart` at the latest, unless the app called `ring_stopped` |
| `RemoteOpened` | | The computer said yes. What the person does from now on arrives |
| `RemoteRefused` | `why` | A `RemoteProblem`: `NotAllowed` (the person at the computer has not allowed it, or stopped it), `TooOld` (SyncBridge there has to be updated) or `Away` |
| `RemoteAnswered` | `answer`, `wait` | What became of `ask_remote`, a `RemoteAnswer`: `Yes` (now call `open_remote`), `No`, `NoAnswer`, `TooOld` or `Away`. `wait` is how many seconds asking again gets the same no |
| `AlertsAsked` | | The computer's person would like this phone's notifications there. Ask, and call `answer_alerts` |
| `AlertsAskOver` | | Nobody waits for that answer any more. Take the question away |
| `RemoteClosed` | `by_computer` | It was open and is not any more. True when it was ended at the computer, false when it was closed here or the connection was lost |
| `Stopped` | `reason` | The engine gave up on the connection. `wake` starts again |

`Problem`, the reason pairing failed, so the app can say it in its own words:

| Value | Meaning |
|---|---|
| `Declined` | The computer said no, or the numbers were different |
| `NoAnswer` | The computer took too long to answer |
| `BadCode` | The code was already used, is too old, or is not one of SyncBridge's |
| `Unreachable` | The computer could not be reached at all |
| `Other` | Anything else |

`Computer` is a record with `id` (the fingerprint as text), `name`, and `is_mac`. `is_mac` is true when the computer's model is exactly "Mac", which is what the desktop app sends on macOS.

`address` and `key` are a `Hidden`: a record with one field, `text`. Printing an event shows how long that is and not what it says, so neither ends up in a log.

When the app drops its computer while a question about an address is open or the phone rings, the engine says `AddressAskOver` and `RingStop` itself, like `AlertsAskOver`.

Some things `core` reports never reach Kotlin. `LinkEvent::Alert` and `LinkEvent::AlertGone` are dropped, because only a phone sends those. The same goes for what a computer hears about a ring, and for an `AlertClosed` with a key that this phone didn't send. The pairing events `Waiting` and `Code` are dropped, because there is nothing to show for them, and the phone never shows a code.

## How Kotlin polls it

Source: `android/app/src/main/java/com/nascent/syncbridge/link/EngineBridge.kt`.

`EngineBridge` creates the engine once, on a background thread, with the folder `engine/` inside the app's private files.

All calls into the engine go through one single-threaded dispatcher, so they keep their order. A loop (`listen`) calls `events()` and, while the app is looking for computers, `nearby()`. It then handles each event on the main thread, where it becomes Compose state. Then it pauses:

| When | Pause |
|---|---|
| A file is moving | 33 milliseconds |
| A screen of the app is showing | 150 milliseconds |
| No screen is showing | 1 second |

A request that arrives before the engine is running waits for it. That matters for a pairing link that opened the app.

## How it is built into the app

The crate builds a library named `syncbridge`, so Android loads it as `libsyncbridge.so` (`rust/crates/mobile/Cargo.toml`). `rust/crates/mobile/build-android.sh` builds it for Android and runs `uniffi-bindgen` to write the Kotlin half. Both land in the Android app:

| What | Where |
|---|---|
| The compiled library, one per processor type | `android/app/src/main/jniLibs/` |
| The Kotlin half, in the package `com.nascent.syncbridge.engine` | `android/app/src/main/java/com/nascent/syncbridge/engine/` |

Git ignores both, so they have to be built before the Android app can be. The script has to run again whenever something in `rust/crates/core` or `rust/crates/mobile` changed. The app depends on the JNA library to load the engine (`android/app/build.gradle.kts`).

For the tools this needs and the exact steps, see the [README at the top of the repository](../README.md).

## Tests

`rust/crates/mobile/src/keys.rs` tests which keys can be closed. The rest are in `rust/crates/mobile/src/tests.rs`. `what_is_private_stays_out_of_what_is_printed` and `the_app_can_ask_what_passes` need no connection, and `a_web_address_is_offered_each_way`, `an_address_question_never_outlives_its_computer`, `a_copied_picture_goes_each_way`, `the_computer_closes_only_what_it_was_shown`, `the_computer_rings_the_phone` and `media_keys_and_the_spot_reach_the_computer` use the real ports like the others. `pairs_connects_and_moves_files` goes the whole way as the app does, on one computer: it pairs with a code, connects, moves a file in each direction, then checks details, a notification, the phone's battery, copied text each way, a folder from the computer, and that the pairing is remembered after a restart and forgotten after disconnecting. It uses the real ports, so it cannot run while SyncBridge itself is open on the same computer. `ids_are_never_used_again` checks that a new link never repeats an id. `one_tap_pairs_when_the_computer_says_yes` goes the way the apps pair, and `a_computer_that_asks_is_turned_away` checks that nothing on the network can start a pairing with the phone. Their devices reach each other directly, so they run on any network. `they_hear_of_each_other_on_the_network` is the one test that searches, and needs a network that carries multicast. `disconnecting_reaches_the_other_side` and `a_notification_can_be_taken_away` cover those two. `a_no_only_counts_for_the_number_that_was_seen`, `pairing_that_just_worked_counts`, `stopping_in_the_middle_leaves_nothing_half_done` and `looking_can_stop_and_start_often` cover pairings that are interrupted. `the_phone_controls_the_computer` covers the remote, and `the_computer_asks_for_the_phones_notifications` covers asking the other way round and what each side knows about the other. `a_question_never_outlives_its_computer` checks that the app is told to take a question away. `pairing_problems_have_a_kind` checks that each failure maps to a `Problem`.
