# Privacy and security

This page says what leaves each device and when, where it goes, what is kept and for how long, which permissions and system prompts are involved, and where the limits are. It describes the code as it is. It is not a security review.

## The short version

- There is no account and no server. SyncBridge only talks to the one device it is paired with, and to devices on the local network while it is looking for one to pair with. The one exception is "Check for updates", which asks GitHub for the newest release when its button is pressed.
- Everything a person sends goes over the link: one QUIC connection, encrypted with TLS 1.3, where both sides show a certificate and each accepts only the fingerprint it saved at pairing (`rust/crates/core/src/net/trust.rs`, `net/node.rs`).
- Questions for finding devices are plain text on the local network. They are sent with a time-to-live of 1, so they do not pass a router (`net/nearby.rs`).
- Files from the paired device are saved without a question, because "Take files without asking" is on from the start. Switched off, each file is asked about before it is saved. A web address is asked about before it is opened, always. Copied text, copied pictures, notifications and device details arrive without a question, and so does the request to ring the phone, which has a switch. Each has its own rules below.
- Nothing is queued for later. What cannot be delivered now fails or is dropped.

## What leaves the computer

| What | When | Who can receive it |
|---|---|---|
| The question "which phones are here?" | While the Connect screen's window is open and no phone is paired, every 2 seconds | Anyone on the local network. It says nothing about who asks |
| The computer's fingerprint, pairing port, name and kind ("Mac", "Linux computer" or "Windows computer") | The same period, as an answer to any device that asks which computers are here | Anyone on the local network who asks |
| The computer's name and kind, during pairing | When a phone uses the code, or connects to pair by number | The device that connected |
| The question "where are you?" | While a phone is paired and not connected, every second during each round of calling | Anyone on the local network can see it. Only the paired phone can tell it is meant for it |
| Files and folders | When the person drops, picks or hands them in | The paired phone, over the link |
| Copied text | While "Sync the clipboard" is on: every new copy of text. With it off: only a card the person sends again by hand | The paired phone, over the link |
| A copied picture, as a PNG or JPEG file of at most 5 MB | While "Sync the clipboard" is on: every new copy that is a picture and has no text, to a phone that said it takes pictures. Also when the person presses a picture's button, or "Send as a file", which sends it as a file the phone is asked about | The paired phone, over the link |
| System, model, chip, memory, disk, battery, uptime, SyncBridge version, and whether the phone may control this computer right now | When the phone connects, and every minute while it is connected. Sent again right away when the last one changes. There is no switch | The paired phone, over the link |
| What this computer can do: open web addresses, and on a Mac take pictures on its clipboard, press media keys and draw the pointer spot. A Windows computer says that it presses media keys | With the details above. There is no switch | The paired phone, over the link |
| On a Mac, how loud it plays from 0 to 100, and whether its sound is off | While the phone is connected and may use the remote, which means the remote's switch is on and macOS allows it: whenever the volume changes, at most four times a second, also when someone changes it at the Mac | The paired phone, over the link |
| The question whether the phone will show its alerts here. It carries nothing else | When someone presses "Ask (phone)" on the Alerts screen | The paired phone, over the link |
| A web address, to be opened on the phone after a yes there | When someone presses "Open on my phone" on a card of the Clipboard screen, or picks "Open (site) on my phone" in the Mac's menu bar icon's menu | The paired phone, over the link |
| The request to ring the phone, and the request to stop. They carry nothing else | When someone presses "Ring my phone" or "Stop ringing" | The paired phone, over the link |
| The key of a notification to close on the phone. It is the key the phone gave that notification | When someone presses the cross on a row of the Alerts screen | The paired phone, over the link |
| Yes or no to a web address the phone offered | When the person answers "Open (site) from (phone)?" | The paired phone, over the link |
| One request for the newest release of SyncBridge, which says which version asks | Only when "Check for updates" is pressed in Settings | GitHub, over HTTPS |

The computer's name is what the system calls it: the computer name on macOS and on Windows, the host name on Linux (`rust/crates/core/src/user.rs`).

## What leaves the phone

| What | When | Who can receive it |
|---|---|---|
| The question "which computers are here?" | While the app is looking for a computer to pair with | Anyone on the local network. It says nothing about who asks |
| The phone's name and model | During pairing | The computer it pairs with |
| The question "where are you?" | While a computer is paired and not connected | Anyone on the local network can see it. Only the paired computer can tell it is meant for it |
| Files | When the person picks or shares them | The paired computer, over the link |
| Copied text | With sync on: what the phone copied, each time the app is in front. Also when the person taps send, shares text, or picks "Send to Mac" over selected text | The paired computer, over the link |
| A copied picture, as a PNG or JPEG file of at most 5 MB | With sync on and a computer that takes pictures: a picture that was just copied, while the app is in front, unless it is marked as sensitive. Also when the person taps send on its card. "Send as a file" sends it as a file the computer is asked about | The paired computer, over the link |
| A web address, to be opened on the computer after a yes there | When "Open on my computer" is picked in another app's share menu. The entry is only there while the computer says it opens web addresses | The paired computer, over the link |
| A screenshot, as a file | Only after a tap on the notification that offers it | The paired computer, over the link |
| Notifications: a key, the app's name, the title and the text | Only when the switch on the Alerts tab is on and Android's notification access was granted. Then every notification that passes the filter | The paired computer, over the link |
| The Android version and the battery, and whether this phone's alerts are shown on the computer | When the computer connects, and every minute while it is connected. Sent again right away when the alerts switch or Android's access changes. There is no switch | The paired computer, over the link |
| What this phone can do: open web addresses, take pictures on its clipboard, close a notification that was closed on the computer (while alerts are on), and ring (while "Let (name) ring this phone" is on) | With the details above, and again when one changes | The paired computer, over the link |
| The question whether the phone may be the computer's remote. It carries nothing else | When the person taps "Ask (name)" on the Remote tab | The paired computer, over the link |
| Pointer movement, the two mouse buttons, scrolling, "next" and "back", typed text with Enter and Backspace, and to a Mac: six media keys, a volume level, mute, and the pointer spot on or off | While the Remote tab is in front, after the computer said yes | The paired computer, over the link |
| That the ring was stopped on the phone, and yes or no to a web address the computer offered | When the person taps "Stop", or answers "Open (site) from (name)?" | The paired computer, over the link |
| One request for the newest release of SyncBridge, which says which version asks | Only when "Check for updates" is tapped in Settings | GitHub, over HTTPS |

The phone's name is Android's device name, or the model if there is none. The model is the maker and the model (`link/EngineBridge.kt`). The app itself sends the system and the battery (`tellAboutThisPhone`). Whether alerts are on is added by the engine, from what the app last told it (`set_alerts_on`).

The notification filter (`link/AlertListener.kt`) leaves out SyncBridge's own notifications, ongoing ones, group headers, anything the posting app marked as secret, and repeats. So does everything from an app that was switched off on the page behind "Apps" on the Alerts tab. The app's name is read from the notification. A name that an app puts there to stand in for its own is only believed from apps that Android allows to do so, and a package name is never sent in place of a name. Android's placeholder for sensitive content that it hid from SyncBridge is passed on like any other text.

## What is kept, and for how long

### On the computer

| What | Where | For how long |
|---|---|---|
| Identity: certificate and private key | `identity` in the data folder, readable only by the user | Until the file is deleted |
| The paired phone: fingerprint, last address, name, model | `paired` in the data folder | Until "Disconnect" |
| The switches, whether macOS was already asked about the remote, and whether the first start was shown | `settings` in the data folder | Until changed. "Take files without asking" and the remote's switch are kept for each phone, under its fingerprint. Another phone starts with everything on: its files are taken without a question, and it may use the remote |
| Received files | `Downloads/SyncBridge` | Until the person deletes them |
| Copied text, from both devices | Memory only, at most 50 | Three hours each, or until the app quits |
| Copied pictures, from both devices, each with a small preview | Memory only, in the same list, at most 64 MB together. The newest always stays | Three hours each, or until the app quits |
| A picture that goes as a file, after "Send as a file" | `clipboard` in the data folder, in a folder of its own, readable only by the user | Until SyncBridge next starts, which removes it |
| Notifications from the phone | Memory only, at most 100 | Until the app quits, or until one is closed here or gone from the phone |
| The list of transfers, the phone's battery, whether the phone says its alerts are on, what the phone said it can do, whether it rings, and whether its low battery was already said | Memory only | Until the app quits. The battery is cleared when the phone goes away |
| The login item, if switched on | A LaunchAgent on macOS, an autostart entry on Linux, a value under the person's own Run key in the registry on Windows | Until switched off |

While clipboard sync is on, text and pictures from the phone are also placed on the computer's clipboard. Notifications from the phone are also handed to the system's notification centre, and so is the one that says the phone's battery is low. What the system does with them after that is outside SyncBridge.

### On the phone

| What | Where | For how long |
|---|---|---|
| Identity: certificate and private key | `engine/identity` in the app's private files. Left out of cloud backups and device transfers | Until the app's data is cleared |
| The paired computer: fingerprint, last address, name, model | `engine/paired`, in the same folder | Until "Disconnect" |
| When the last notification went to the computer, and the name of the app it came from. Not its title or text | `SharedPreferences`, so the Alerts tab can say that it works. Left out of backups like the switches | Until the next one. Removed on disconnect and when another computer is paired |
| What was shown or asked once: that the Permissions page after pairing is still due, which permissions Android no longer asks about, when the phone maker's "start by itself" page was opened, which lines of help under a file were shown, and how often the paper on Files lifted | `SharedPreferences` | Until the app's data is cleared |
| Switches, among them "Let (name) ring this phone", "Natural scrolling" and "Pointer speed" | `SharedPreferences`. Left out of cloud backups and device transfers, so a restored phone is asked again | Until changed. "Connect by itself" and "Take files without asking" are reset on disconnect, and come back when the same computer is paired again |
| The folder that was chosen for screenshots: Android's address for it, and Android's own record that this app may read it | `SharedPreferences`, and Android's list of persisted permissions. Nothing from the folder is copied or kept | Until "Remove" on the Permissions page, until another folder is chosen, or until the app's data is cleared. It survives a restart |
| Received files | `Download/SyncBridge` in shared storage | Until the person deletes them |
| Copied text, from both devices | Memory only, at most 50. Never written to storage | Three hours each, or until the app closes |
| Copied pictures: only the newest, from either device, with a small preview | Memory, in the same list | Until a newer picture, three hours, "Clear", disconnect, or until the app closes |
| The newest picture from the computer, while it is on this phone's clipboard | One file in `clipboard-picture/` in the app's cache, under a name made on the phone. Other apps reach it only through a provider that isn't exported, and only the app that pastes | Until a newer picture arrives, "Clear", disconnect, or another computer is paired. If the app is killed first, the file stays until one of those, or until Android clears the cache |
| Which notifications the computer may close: the keys of those this phone sent it | The engine's memory, at most 256 | Until the notification is gone from the phone, or the computer goes away |
| Which screenshots were already offered | Memory only, at most 50 | Until the background service stops |
| What the computer said about itself | Memory only | Until disconnect or until the app closes |
| The last text passed on for each notification, to avoid repeats | Memory only, at most 200 | Until the notification is removed or the listener stops |

The app writes this phone's fingerprint to Android's system log when the engine starts. A fingerprint is not a secret: a device shows it to be recognised. It also writes one line when a picture from the computer was refused, with nothing about the picture.

## What is asked first, and what is not

What the receiving device asks its person about, and what arrives without a question:

| Thing | Is the receiver asked? |
|---|---|
| A file or folder | No, while "Take files without asking" is on for this partner, which it is from the start: pairing is the yes. Switched off, each one asks. The choice is kept for that partner, and another partner starts with it on |
| Copied text | No. With sync on, it is placed on the clipboard directly. With sync off, it is only listed, and a tap copies it |
| A copied picture | No, by the same rule as text. Each app first reads how large the picture says it is, and one that can't be opened is not listed and not put on the clipboard |
| A web address | Yes, each time, on the device where it would open: "Open (site) from (name)?" with the whole address. "Take files without asking" doesn't answer it. After a no, every offer gets a no for 30 seconds without a question |
| A notification from the phone | No, on the computer. The computer's switch is on at first. On the phone the switch is on for a computer that was just paired, and nothing is sent before Android's notification access was granted, which the person does on Android's own page. The computer can ask for it, and then the phone asks its person: only "Allow" on a question that is still showing switches it on |
| Closing a notification on the phone | No. The phone closes only what it had passed on to this computer, and only while its alerts are on |
| Ringing the phone | No. "Let (name) ring this phone" is on at first, in the phone's Settings. A phone on silent or in Do Not Disturb makes no sound, and one on vibrate only vibrates |
| The phone as the computer's remote | The switch on the computer is on for a phone that was just paired, and what was chosen is kept for that phone. Nothing moves before macOS allows Accessibility, which the person does there. The phone can ask, and then the computer asks its person. Media keys, the volume and the pointer spot are part of the remote and are not asked about on their own |
| A screenshot from the phone | Nothing leaves the phone without a tap on the offer. The computer then asks like for any file |
| Device details, and what each device can do | No, and there is no switch |

## Permissions and system prompts

### macOS

| Prompt or setting | Why |
|---|---|
| Local network access | To find the phone and talk to it. The bundle's text for the prompt is "SyncBridge looks for your phone on this network, and sends files to it." If it is refused, the Connect screen says so and offers to open the settings |
| Notifications | macOS asks once whether SyncBridge may show notifications. They carry the phone's notifications |
| The Share menu extension | Has to be switched on once in System Settings. The extension is sandboxed and never opens the files it is handed |
| Login item | "Start with this Mac" writes a LaunchAgent into the user's `Library/LaunchAgents` |

The app asks for Accessibility for the remote, because macOS wants that for moving the pointer. Flipping the remote's switch doesn't make macOS ask. The line under the switch says that macOS hasn't allowed it yet, and "Continue" there asks. Media keys for the phone are posted the same way as the pointer's movements and clicks, and only in an open remote. The volume is read and set through the system's audio interface, which asks for no permission. It's used for nothing else. To notice Esc pressed twice, it asks macOS whether that one key is down, a hundred times a second and only while the phone is in control. It never reads what is typed.

On a Mac, Settings has a Permissions page with a line for the local network, notifications, controlling this computer and the Share menu. Each says how it stands and has one button. The same lines come up once at the first start, before the code to scan, and nothing on them asks by itself: the app doesn't use the network until "Continue" on the Local network line or "Done" was pressed, so macOS's question about the local network follows a click.

To notice a new copy, the app asks macOS how often the clipboard has changed, which does not read the clipboard. It reads the text, or a picture if there is no text, only when that number moved, and only while sync is on.

The menu of the menu bar icon reads the clipboard's text when it is opened, to offer "Open (site) on my phone". It does so only while "Sync the clipboard" is on and an address could be offered, and never reads what a password manager marked. It keeps the text only if it is one web address, shows the site's name in the menu, and sends nothing before that line is chosen.

### Linux

The desktop app shows notifications through the desktop's notification service and writes an autostart entry if the login switch is on. With the remote switched on, the phone moves the pointer and types there too: on X11 and on desktops built on wlroots without a question from the system, on GNOME and KDE under Wayland after the desktop asked once.

A firewall on Linux asks nobody, so the app looks whether firewalld or ufw is on, which anyone logged in may read. It changes the firewall only after "Continue" on its Local network line: the desktop's own password window opens (polkit, through `pkexec`), and the password goes to the system, never to SyncBridge. After a yes, UDP ports 48368, 48371, 28373 and 28374 are let in, now and after a restart, in the firewall's usual zone. Nothing else in the firewall is touched and nothing is switched off. What is run as an administrator is written in the app and made of those four numbers only: for ufw its own tool, for firewalld a shell that calls firewalld's tool twice. Taking SyncBridge off the computer leaves the four ports open; `sudo ufw delete allow 48368,48371,28373,28374/udp`, or `sudo firewall-cmd --permanent --remove-port=…/udp` for each port and a reload, closes them.

### Windows

Windows' firewall asks once, when SyncBridge first listens on the network. Notifications show until someone switches them off in Windows' Settings. Windows lets a program move the pointer and type without asking, so for the remote the switch in SyncBridge alone decides. The remote can't reach a window that runs as administrator, the sign-in screen or the lock screen. Starting with the computer writes one value under the person's own Run key.

### Android

The full list with reasons is in [android.md](android.md#permissions). In short: local network access (Android 17 and later) and the camera are asked when first needed. Notifications, the battery exemption and showing over other apps are asked only after a tap, on the Permissions page or on Home's card. Notification access is granted on a page of Android's own settings, which the app opens after a tap. So is Usage access, which the app uses only to tell whether the home screen is in front when a question arrives. The Permissions page lists all of them with one sentence of why and whether each is allowed, and comes once after "Yes, every time".

Three more things:

- `VIBRATE` is granted at install. It is used only when the computer rings a phone that is set to vibrate.
- The Screenshots folder is not a permission. The person picks one folder in Android's own file picker, and Android then lets the app read what is in that folder, for reading only, until "Remove". The app asks for no photos or storage permission. It lists the folder's files (name, kind, size and time) when Android says something changed, at most every 4 seconds and only while the computer is connected, and opens a new screenshot once to make the small picture on its offer.
- "Hold to point" reads the gyroscope while the circle is held, 50 times a second, which Android allows without a permission. The readings become pointer movement and are not kept.

## How trust works

A fuller account is in [protocol.md](protocol.md).

- Each device makes its own certificate. Its fingerprint is the BLAKE3 hash of that certificate.
- Pairing is the only way a fingerprint becomes trusted. After pairing, each side accepts link connections only from that one fingerprint, and connects only to a device that shows it.
- The TLS handshake proves the other device holds the private key for its certificate. Remembered sessions are switched off so that this check cannot be skipped.
- Pairing with a code: the phone sends the secret only to a device that shows the fingerprint from the code, so nobody in between can learn it. The secret works once.
- A code can reach the phone as a `syncbridge://` link, which any app or web page can open. The phone never uses such a link by itself. It asks "Connect to a computer?", shows the address the link points at and the name of the computer it would replace, and pairs only after "Connect" (`MainActivity.kt`).
- The phone refuses every code, scanned or from a link, that does not point at a number address on a local network (`localHostOf` in `link/LocalAddress.kt`, called from `EngineBridge.useCode`). It does not look up names.
- Pairing by number: the number is made from both certificates and two random values that are locked in before either side sees the other's. Someone in the middle would cause two different numbers. The person at the computer compares them. The phone has said yes already, by the tap on the computer's name.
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

## Limits

**Finding devices is not authenticated.** The questions and answers are plain text, and anyone on the network can send either. An answer proves nothing. While a device waits to be paired, it tells its fingerprint, name and kind to anyone on the local network who asks. The phone does this while the app is looking for a computer.

**"Where are you?" can be recognised by someone who knows both fingerprints.** Such a person could tell that the question is for a certain device, and so that the pair exists on this network. They cannot use it to get in. A device does not answer the same question twice, among the last 64 it answered.

**A pairing code is a key for five minutes.** Anyone who sees the code can pair, once. "Copy link" puts the same code on the clipboard as text.

**Pairing by number is checked at the computer only.** The tap on the computer's name is the phone's yes, so nobody compares anything at the phone. That keeps a wrong phone off the computer, as long as its person looks at the number before saying "Yes, they match". It doesn't keep the phone from a wrong computer. Anything on the same network can call itself a computer, by any name, and if it's the one that gets tapped it can say yes by itself. The phone is then paired with it: it takes its files without asking, and sends it the phone's notifications where Android allows reading them, until someone disconnects. The sign is a phone that says it's connected while the real computer never asked anything. On a network with strangers on it, scan the code instead: it carries the computer's fingerprint, so only that computer can answer. The chance of the numbers matching by luck is one in a million per try, and a device answers at most five such visits in three minutes, whatever becomes of them. A stranger can use those five up and block pairing by number meanwhile. The code still works.

**Strangers can get in the way while a device waits to be paired.** They get 16 KB each and 128 connections in all, so they can't fill its memory. But with enough silent connections they can hold up pairing for about 10 seconds at a time.

**Once allowed at the computer, the phone can do whatever a mouse can.** It can move the pointer, click, scroll and press next and back, and a pointer can press any button and paste. It can type (see below). On a Mac it can also press the media keys, set the volume anywhere from 0 to 100 and mute it, and switch a ring around the pointer on and off. Stopping it at the computer holds until it's allowed again there.

**Trust does not expire.** A paired device stays trusted until "Disconnect". Disconnecting tells the other device if it's connected. If it's away, or the message is lost, it keeps its record until it's disconnected there too.

**Whoever has the identity file can pretend to be the device.** On a computer the file is readable only by the user. On the phone it is in the app's private files and left out of backups and transfers. So are the phone's two preference files. Nothing else the app keeps in its files on the phone is excluded from backup (`android:allowBackup="true"` in the manifest). The picture in the cache is not backed up, because Android leaves an app's cache out by itself.

**Clipboard sync is on by default and sends what is copied.** On macOS, text that a password manager marked as concealed or transient is skipped. On Android, text marked as sensitive is not sent by itself, and that mark exists from Android 13 on. On Windows, a clip that carries one of Windows' own privacy marks is skipped. On Linux there is no such mark to read, so everything copied as text is sent while sync is on. Text only ever goes to the paired device.

**Notifications are passed on with their text.** Once the phone's switch and Android's access are both on, every notification that passes the filter is sent, including what a message says. It then shows in the computer's notification centre, where anyone looking at the computer can read it. Which apps may pass is chosen on the page behind "Apps" on the Alerts tab. Without a computer the switch is off. A computer that is newly paired starts with it on, and nothing is sent before Android's access is granted.

**The phone looks at which app is in front, once per question, if Usage access is allowed.** When a question arrives while SyncBridge is closed, the app asks Android whether the launcher was the last thing resumed, to decide between the sheet and a notification. It reads nothing about other apps beyond that, keeps nothing and sends nothing. Without Usage access the question is always a notification.

**Copied pictures cross without a question, like copied text.** With sync on, a picture copied on one device lands on the other's clipboard. On the phone, any app that pastes can read it, and a keyboard app can read a picture on the clipboard as it can read any clip. The picture is lent by an address that is only good for that one file, and the provider behind it isn't exported, so no app can ask it for anything by itself. Other apps can't make SyncBridge send the picture in its cache or a file in the Screenshots folder either: an address that another app shares or copies is refused when it is SyncBridge's own or leads through a chosen folder (`share/Lent.kt`). Each app opens a picture from the other device to make its preview, with Android's own decoder on the phone and GPUI's on the computer, after it has read how large the picture says it is. Nothing else about the file is checked. A device takes at most 2 pictures at once and 8 in 10 seconds, of 5 MB each.

**A paired device can put a question about a web address on the other one.** It can't open anything: only "Open" there does, and after a no it gets a no for 30 seconds, and for more than 6 questions in a minute. What may be asked about is narrow: `http` or `https`, a plain host of at most 60 letters, nothing in front of the host, and no letters that hide, turn text around or only look like another. An address can still lead somewhere unwanted. The phone says so when it is plain http, a device on the phone's own network, or the phone itself. The computer names the site and shows the address, and says nothing more about it.

**On the phone, any app in front can make the computer ask about an address.** "Open on my computer" is a share entry that every app can start, like "Send to my computer". It offers the address without a tap in SyncBridge, and the computer then asks its person. Nothing opens without a yes there.

**The paired computer can ring the phone.** It needs no yes on the phone. A ring lasts a minute at most and the phone takes 4 in 5 minutes, so a computer that keeps asking can have it ring four minutes in every five. The phone's own setting decides what that is: its ringtone at the ringer's volume, vibration on vibrate, and no sound on silent or in Do Not Disturb. No volume is changed. "Stop" on the phone ends it, also on a locked phone, and "Let (name) ring this phone" in Settings turns it off for that computer. While a ring is up over the app, a question under it takes no yes.

**The paired computer can close notifications on the phone,** but only ones the phone had passed on to it since it connected, and only while alerts are on: at most 200 in 10 seconds. Closing a notification this way can't be undone.

**A screenshot's offer can be brought up by another app.** The offer comes by itself, and any app that saves a picture whose name begins with "Screenshot", or into a folder called Screenshots, inside the chosen folder can cause one. The notification shows a small picture of it, which is hidden on a locked phone that hides private notifications. Nothing is sent without a tap, a tap in the notification's first second doesn't count, and "Send" needs the phone unlocked.

**The paired phone can type on the computer.** With the remote open, what's typed on the phone goes into whatever field the computer is typing in, also one that runs it as a command. The remote is on from the start for a paired phone, and macOS has to allow Accessibility first. Only text, Enter and Backspace can be sent: no control characters, no Cmd, Ctrl or shortcut, at most 256 bytes a piece and 4,096 bytes a second. Esc twice, locking and sleep stop it like the rest of the remote. What was typed isn't saved, logged or put on the clipboard on either device. On the phone the current line stays in memory until Enter, a click or closing the keyboard, and the phone's keyboard is asked not to learn from it. A password typed this way shows in that line.

**What was chosen for a device is kept for it.** Each app keeps the choices for the last five devices under each one's fingerprint, never its name, and only the choices. On the phone they're left out of Android's backups. Disconnecting does not erase them: pairing the same device again restores them.

**The paired computer can put a question on the phone.** "Show this phone's alerts on (name)?" comes up over the app, or as a notification while the app is closed. Nothing is switched on without a tap on "Allow" while the question is still showing. A yes only counts once the question has been in sight for a second, counted anew after anything of the app's own lay over it, and on a notification from when it was posted. "Allow" on the notification needs the phone unlocked. While a control that allows something shows (the pairing number, a pairing link's question, a file's, the alerts or a web address's question, the Alerts tab, Settings and Permissions), SyncBridge hides other apps' windows, so none can take that tap (`ui/InPlainSight.kt`). It doesn't hide them on the other screens, because screen dimmers and filters are such windows too. A question that was taken away is never answered. After a no the phone says no by itself for 30 seconds, and more than 6 questions in a minute get a no too. The same limits hold the other way round, for the phone's question about the remote.

**The `syncbridge-send:` address is open to any app.** On macOS, any app or web page can ask the system to open such an address. All this can do is offer a file to the user's own phone, in a window the user sees. What it may name is limited: nothing hidden, nothing in a Library folder except what is inside a cloud's folder, not the home folder or anything above it, and at most 100 files. A folder it may name is sent with the hidden files in it.

**"Send what I copied" sends without asking again.** It's an activity of its own that other apps can't start, and the button needs the phone unlocked. An app that was given notification access can press it, like any button on a notification. Text marked as private is sent when someone presses it, and never shown.

**On the phone, any app in front can send text to the computer.** The share entry takes text from the app that opens it and sends it without a tap. With sync on at the computer, it lands on the clipboard there.

**The macOS app is signed without a certificate.** `bundle-mac.sh` signs the app and its extension ad hoc. That works on the computer it was built on. Giving the app to someone else needs a real certificate.

**Only a pairing code's address is checked for being local.** The engine refuses a code that points anywhere but a local address, and the phone looks before that too. After pairing, the link connects to the address it saved or learned from an answer on the local network, and nothing in the engine refuses an address because it is not a local one. The multicast questions do not leave the local network. The check goes by the kind of address. A network that hands out public addresses to its own devices is refused too.

**Some networks stop devices from finding each other.** Scanning the code can still work, unless the network blocks all traffic between devices.

**Battery.** A quiet connection still sends a keep-alive every 5 seconds. What that costs on a phone has not been measured.

**"Check for updates" reaches GitHub.** It is the only request SyncBridge makes beyond the local network, and it is made only when its button is pressed. It is one HTTPS request to GitHub's list of SyncBridge's releases, made by the app itself on the phone and by the system's own `curl` on the computer. It says which version of SyncBridge asks, and GitHub sees the address it comes from, as with any request. Nothing is downloaded, no redirect is followed, and "Open" only opens a page of SyncBridge's own releases on GitHub, in the browser.

**Untested parts.** [status.md](status.md) lists what has not been tried between real devices. For those parts, this page says what the code does.
