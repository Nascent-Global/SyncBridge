# Privacy and security

This page says what leaves each device and when, where it goes, what is kept and for how long, which permissions and system prompts are involved, and where the limits are. It describes the code as it is. It is not a security review.

## The short version

- There is no account and no server. SyncBridge only talks to the one device it is paired with, and to devices on the local network while it is looking for one to pair with.
- Everything a person sends goes over the link: one QUIC connection, encrypted with TLS 1.3, where both sides show a certificate and each accepts only the fingerprint it saved at pairing (`rust/crates/core/src/net/trust.rs`, `net/node.rs`).
- Questions for finding devices are plain text on the local network. They are sent with a time-to-live of 1, so they do not pass a router (`net/nearby.rs`).
- Files are asked about before they are saved, unless "Take files without asking" was switched on. Copied text, notifications and device details arrive without a question, and each has its own rules below.
- Nothing is queued for later. What cannot be delivered now fails or is dropped.

## What leaves the computer

| What | When | Who can receive it |
|---|---|---|
| The question "which phones are here?" | While the Connect screen's window is open and no phone is paired, every 2 seconds | Anyone on the local network. It says nothing about who asks |
| The computer's fingerprint, pairing port, name and kind ("Mac" or "Linux computer") | The same period, as an answer to any device that asks which computers are here | Anyone on the local network who asks |
| The computer's name and kind, during pairing | When a phone uses the code, or connects to pair by number | The device that connected |
| The question "where are you?" | While a phone is paired and not connected, every second during each round of calling | Anyone on the local network can see it. Only the paired phone can tell it is meant for it |
| Files and folders | When the person drops, picks or hands them in | The paired phone, over the link |
| Copied text | While "Sync the clipboard" is on: every new copy of text. With it off: only a card the person sends again by hand | The paired phone, over the link |
| System, model, chip, memory, disk, battery, uptime, SyncBridge version, and whether the phone may control this computer right now | When the phone connects, and every minute while it is connected. Sent again right away when the last one changes. There is no switch | The paired phone, over the link |
| The question whether the phone will show its alerts here. It carries nothing else | When someone presses "Ask (phone)" on the Alerts screen | The paired phone, over the link |

The computer's name is what the system calls it: the computer name on macOS, the host name on Linux (`rust/crates/core/src/user.rs`).

## What leaves the phone

| What | When | Who can receive it |
|---|---|---|
| The question "which computers are here?" | While the app is looking for a computer to pair with | Anyone on the local network. It says nothing about who asks |
| The phone's name and model | During pairing | The computer it pairs with |
| The question "where are you?" | While a computer is paired and not connected | Anyone on the local network can see it. Only the paired computer can tell it is meant for it |
| Files | When the person picks or shares them | The paired computer, over the link |
| Copied text | With sync on: what the phone copied, each time the app is in front. Also when the person taps send, shares text, or picks "Send to Mac" over selected text | The paired computer, over the link |
| Notifications: a key, the app's name, the title and the text | Only when the switch on the Alerts tab is on and Android's notification access was granted. Then every notification that passes the filter | The paired computer, over the link |
| The Android version and the battery, and whether this phone's alerts are shown on the computer | When the computer connects, and every minute while it is connected. Sent again right away when the alerts switch or Android's access changes. There is no switch | The paired computer, over the link |
| The question whether the phone may be the computer's remote. It carries nothing else | When the person taps "Ask (name)" on the Remote tab | The paired computer, over the link |
| Pointer movement, the two mouse buttons, scrolling, and "next" and "back" | While the Remote tab is in front, after the computer said yes | The paired computer, over the link |

The phone's name is Android's device name, or the model if there is none. The model is the maker and the model (`link/EngineBridge.kt`). The app itself sends the system and the battery (`tellAboutThisPhone`). Whether alerts are on is added by the engine, from what the app last told it (`set_alerts_on`).

The notification filter (`link/AlertListener.kt`) leaves out SyncBridge's own notifications, ongoing ones, group headers, anything the posting app marked as secret, and repeats. So does everything from an app that was switched off on the page behind "Apps" on the Alerts tab. The app's name is read from the notification. A name that an app puts there to stand in for its own is only believed from apps that Android allows to do so, and a package name is never sent in place of a name. Android's placeholder for sensitive content that it hid from SyncBridge is passed on like any other text.

## What is kept, and for how long

### On the computer

| What | Where | For how long |
|---|---|---|
| Identity: certificate and private key | `identity` in the data folder, readable only by the user | Until the file is deleted |
| The paired phone: fingerprint, last address, name, model | `paired` in the data folder | Until "Disconnect" |
| Four switches, whether macOS was already asked about the remote, and whether Permissions came up after the first pairing | `settings` in the data folder | Until changed. "Take files without asking" and the remote's switch go off when the phone changes |
| Received files | `Downloads/SyncBridge` | Until the person deletes them |
| Copied text, from both devices | Memory only, at most 50 | Three hours each, or until the app quits |
| Notifications from the phone | Memory only, at most 100 | Until the app quits |
| The list of transfers, the phone's battery, whether the phone says its alerts are on | Memory only | Until the app quits. The battery is cleared when the phone goes away |
| The login item, if switched on | A LaunchAgent on macOS, an autostart entry on Linux | Until switched off |

While clipboard sync is on, text from the phone is also placed on the computer's clipboard. Notifications from the phone are also handed to the system's notification centre. What the system does with them after that is outside SyncBridge.

### On the phone

| What | Where | For how long |
|---|---|---|
| Identity: certificate and private key | `engine/identity` in the app's private files. Left out of cloud backups and device transfers | Until the app's data is cleared |
| The paired computer: fingerprint, last address, name, model | `engine/paired`, in the same folder | Until "Disconnect" |
| When the last notification went to the computer, and the name of the app it came from. Not its title or text | `SharedPreferences`, so the Alerts tab can say that it works. Left out of backups like the switches | Until the next one. Removed on disconnect and when another computer is paired |
| What was shown or asked once: that the Permissions page after pairing is still due, which permissions Android no longer asks about, when the phone maker's "start by itself" page was opened, which lines of help under a file were shown, and how often the paper on Files lifted | `SharedPreferences` | Until the app's data is cleared |
| Switches | `SharedPreferences`. Left out of cloud backups and device transfers, so a restored phone is asked again | Until changed. "Connect by itself" and "Take files without asking" are reset on disconnect |
| Received files | `Download/SyncBridge` in shared storage | Until the person deletes them |
| Copied text, from both devices | Memory only, at most 50. Never written to storage | Three hours each, or until the app closes |
| What the computer said about itself | Memory only | Until disconnect or until the app closes |
| The last text passed on for each notification, to avoid repeats | Memory only, at most 200 | Until the notification is removed or the listener stops |

The app writes this phone's fingerprint to Android's system log when the engine starts. The code comments treat fingerprints as not secret.

## What is asked first, and what is not

`design/GOAL.md` promises "Nothing arrives without your yes". This is how the code stands today:

| Thing | Is the receiver asked? |
|---|---|
| A file or folder | Yes, each time, unless "Take files without asking" is on for this partner. That switch is off at first and goes off again when the partner changes |
| Copied text | No. With sync on, it is placed on the clipboard directly. With sync off, it is only listed, and a tap copies it |
| A notification from the phone | No, on the computer. The computer's switch is on at first. The phone has to opt in twice before anything is sent: its own switch, and Android's notification access. The computer can ask for it, and then the phone asks its person: only "Allow" on a question that is still showing switches it on |
| The phone as the computer's remote | Yes, on the computer. Its switch is off at first and goes off again when the phone changes, and macOS has to allow it too. The phone can ask, and then the computer asks its person |
| Device details | No, and there is no switch |

## Permissions and system prompts

### macOS

| Prompt or setting | Why |
|---|---|
| Local network access | To find the phone and talk to it. The bundle's text for the prompt is "SyncBridge looks for your phone on this network, and sends files to it." If it is refused, the Connect screen says so and offers to open the settings |
| Notifications | macOS asks once whether SyncBridge may show notifications. They carry the phone's notifications |
| The Share menu extension | Has to be switched on once in System Settings. The extension is sandboxed and never opens the files it is handed |
| Login item | "Open when the Mac starts" writes a LaunchAgent into the user's `Library/LaunchAgents` |

The app asks for Accessibility for the remote, because macOS wants that for moving the pointer. Flipping the remote's switch doesn't make macOS ask. The line under the switch says that macOS hasn't allowed it yet, and "Continue" there asks. It's used for nothing else. To notice Esc pressed twice, it asks macOS whether that one key is down, a hundred times a second and only while the phone is in control. It never reads what is typed.

On a Mac, Settings has a Permissions page with a line for the local network, notifications, controlling this computer and the Share menu. Each says how it stands and has one button. The page comes up once by itself after the first phone was connected, and nothing on it asks by itself.

To notice a new copy, the app asks macOS how often the clipboard has changed, which does not read the clipboard. It reads the text only when that number moved, and only while sync is on.

### Linux

The desktop app shows notifications through the desktop's notification service and writes an autostart entry if the login switch is on. None of this was tried, according to the notes.

### Android

The full list with reasons is in [android.md](android.md#permissions). In short: local network access (Android 17 and later) and the camera are asked when first needed. Notifications, the battery exemption and showing over other apps are asked only after a tap, on the Permissions page or on Home's card. Notification access is granted on a page of Android's own settings, which the app opens after a tap. The Permissions page lists all of them with one sentence of why and whether each is allowed, and comes once after "Yes, every time".

## How trust works

A fuller account is in [protocol.md](protocol.md).

- Each device makes its own certificate. Its fingerprint is the BLAKE3 hash of that certificate.
- Pairing is the only way a fingerprint becomes trusted. After pairing, each side accepts link connections only from that one fingerprint, and connects only to a device that shows it.
- The TLS handshake proves the other device holds the private key for its certificate. Remembered sessions are switched off so that this check cannot be skipped.
- Pairing with a code: the phone sends the secret only to a device that shows the fingerprint from the code, so nobody in between can learn it. The secret works once.
- A code can reach the phone as a `syncbridge://` link, which any app or web page can open. The phone never uses such a link by itself. It asks "Connect to a computer?", shows the address the link points at and the name of the computer it would replace, and pairs only after "Connect" (`MainActivity.kt`).
- The phone refuses every code, scanned or from a link, that does not point at a number address on a local network (`localHostOf` in `link/LocalAddress.kt`, called from `EngineBridge.useCode`). It does not look up names.
- Pairing by number: the number is made from both certificates and two random values that are locked in before either side sees the other's. Someone in the middle would cause two different numbers.
- A device's name is whatever it calls itself. It is shown to people and never used to recognise a device.

## How received files are handled

Source: `rust/crates/core/src/net/receive.rs`.

- Only the last part of a file's name is kept, so a sender cannot choose a folder. Control characters are removed.
- Inside a folder that is arriving, every part of every path is cleaned the same way, and a path that tries to lead out with `..` is refused.
- Nothing that already exists is replaced. A second file gets "(2)" in its name.
- A file arrives under a hidden temporary name and gets its real name only after its BLAKE3 checksum fits. A folder gets its real name only after every file in it fits. What does not complete deletes itself. If the app was killed before it could, the leftovers are removed when something is saved there a day or more later: only what carries exactly SyncBridge's own hidden name.
- A stated length is checked against the limit before any memory is set aside for it.
- On the phone, only `content://` addresses are accepted from other apps' share menus, because a path could point at the app's own private files.
- On the phone, an offer bigger than the free space is refused before it is accepted. A single file's hidden entry in `Download/SyncBridge` is deleted on every way a transfer can fail, and entries left by an earlier run are deleted at start. Only entries that Android says this app made, that are still unfinished and that are in that folder are deleted.

## Honest limits

These follow from the code and from what its comments and the notes say.

**Finding devices is not authenticated.** The questions and answers are plain text, and anyone on the network can send either. An answer proves nothing. While a device waits to be paired, it tells its fingerprint, name and kind to anyone on the local network who asks. The phone does this while the app is looking for a computer.

**"Where are you?" can be recognised by someone who knows both fingerprints.** The comment in `net/nearby.rs` says so. Such a person could tell that the question is for a certain device, and so that the pair exists on this network. They cannot use it to get in. A device does not answer the same question twice, among the last 64 it answered.

**A pairing code is a key for five minutes.** Anyone who sees the code can pair, once. "Copy link" puts the same code on the clipboard as text.

**Pairing by number depends on people comparing.** If both people say yes without looking, someone in the middle can pair. The chance of the numbers matching by luck is one in a million per try, and a device answers at most five such visits in three minutes, whatever becomes of them. A stranger can use those five up and block pairing by number meanwhile. The code still works.

**Strangers can get in the way while a device waits to be paired.** They get 16 KB each and 128 connections in all, so they can't fill its memory. But with enough silent connections they can hold up pairing for about 10 seconds at a time.

**Once allowed at the computer, the phone can do whatever a mouse can.** It can move the pointer, click, scroll and press next and back. There is no message for a letter, but a pointer can press any button and paste. Stopping it at the computer holds until it's allowed again there.

**Trust does not expire.** A paired device stays trusted until "Disconnect". Disconnecting tells the other device if it's connected. If it's away, or the message is lost, it keeps its record until it's disconnected there too.

**Whoever has the identity file can pretend to be the device.** On a computer the file is readable only by the user. On the phone it is in the app's private files and left out of backups and transfers. So are the phone's two preference files. Nothing else the app keeps on the phone is excluded from backup (`android:allowBackup="true"` in the manifest).

**Clipboard sync is on by default and sends what is copied.** On macOS, text that a password manager marked as concealed or transient is skipped. On Android, text marked as sensitive is not sent by itself, and that mark exists from Android 13 on. On Linux there is no such mark to read, so everything copied as text is sent while sync is on. Text only ever goes to the paired device.

**Notifications are passed on with their text.** Once the phone's switch and Android's access are both on, every notification that passes the filter is sent, including what a message says. It then shows in the computer's notification centre, where anyone looking at the computer can read it. Which apps may pass is chosen on the page behind "Apps" on the Alerts tab. The switch goes off when the computer is disconnected or replaced.

**The phone looks at which app is in front, once per question, if Usage access is allowed.** When a question arrives while SyncBridge is closed, the app asks Android whether the launcher was the last thing resumed, to decide between the sheet and a notification. It reads nothing about other apps beyond that, keeps nothing and sends nothing. Without Usage access the question is always a notification.

**The paired phone can type on the computer.** With the remote open, what's typed on the phone goes into whatever field the computer is typing in, also one that runs it as a command. The remote is on from the start for a paired phone, and macOS has to allow Accessibility first. Only text, Enter and Backspace can be sent: no control characters, no Cmd, Ctrl or shortcut, at most 256 bytes a piece and 4,096 bytes a second. Esc twice, locking and sleep stop it like the rest of the remote. What was typed isn't saved, logged or put on the clipboard on either device. On the phone the current line stays in memory until Enter, a click or closing the keyboard, and the phone's keyboard is asked not to learn from it. A password typed this way shows in that line.

**What was chosen for a device is kept for it.** Each app keeps the choices for the last five devices under each one's fingerprint, never its name, and only the choices. On the phone they're left out of Android's backups. Disconnecting no longer takes them back: pairing the same device again restores them.

**The paired computer can put a question on the phone.** "Show this phone's alerts on (name)?" comes up over the app, or as a notification while the app is closed. Nothing is switched on without a tap on "Allow" while the question is still showing. On the sheet, a tap in the first 0.6 seconds doesn't count. "Allow" on the notification needs the phone unlocked. While a control that allows something shows (the pairing number, a pairing link's question, a file's or the alerts question, the Alerts tab, Settings and Permissions), SyncBridge hides other apps' windows, so none can take that tap (`ui/InPlainSight.kt`). It doesn't hide them on the other screens, because screen dimmers and filters are such windows too. A question that was taken away is never answered. After a no the phone says no by itself for 30 seconds, and more than 6 questions in a minute get a no too. The same limits hold the other way round, for the phone's question about the remote.

**The `syncbridge-send:` address is open to any app.** On macOS, any app or web page can ask the system to open such an address. All this can do is offer a file to the user's own phone, in a window the user sees. What it may name is limited: nothing hidden, nothing in a Library folder except what is inside a cloud's folder, not the home folder or anything above it, and at most 100 files. A folder it may name is sent with the hidden files in it.

**"Send what I copied" sends without asking again.** It's an activity of its own that other apps can't start, and the button needs the phone unlocked. An app that was given notification access can press it, like any button on a notification. Text marked as private is sent when someone presses it, and never shown.

**On the phone, any app in front can send text to the computer.** The share entry takes text from the app that opens it and sends it without a tap. With sync on at the computer, it lands on the clipboard there.

**The macOS app is signed without a certificate.** `bundle-mac.sh` signs the app and its extension ad hoc. That works on the computer it was built on. Giving the app to someone else needs a real certificate.

**Only a pairing code's address is checked for being local.** The engine refuses a code that points anywhere but a local address, and the phone looks before that too. After pairing, the link connects to the address it saved or learned from an answer on the local network, and nothing in the engine refuses an address because it is not a local one. The multicast questions do not leave the local network. The check goes by the kind of address. A network that hands out public addresses to its own devices is refused too.

**Some networks stop devices from finding each other.** The notes list this as a risk. Scanning the code can still work, unless the network blocks all traffic between devices.

**Battery.** A quiet connection still sends a keep-alive every 5 seconds. The notes say this has to be measured on a phone and probably slowed down when idle.

**Real devices.** Parts of this were tried on an emulator and with a real phone, and parts were not tried at all. See [status.md](status.md) for what was and was not tried.
