# Features

This page lists what a person can do with SyncBridge today. For each feature it says how it behaves on the phone and on the computer, which switches and limits it has, and how far it is.

The status words mean:

- **Works and tried**: the notes in `design/desktop/BUILD.md` or `design/android/BUILD.md` record that it was tried, and say on what.
- **Built**: the code is there. The notes either say it was not tried on a device, or do not say.
- **Not built**: there is no working code for it.

"The computer" is a Mac or a Linux computer. Windows is not supported.

## Overview

| Feature | Status |
|---|---|
| Pairing with a code | Works and tried, on an emulator against a stand-in computer |
| Pairing by comparing a number | Built. The notes do not record a test |
| Files, both ways | Works and tried, on an emulator and over Wi-Fi with a real phone |
| A folder from the computer to the phone | Works and tried, with a real phone running Android 16 |
| A folder from the phone to the computer | Not built |
| Clipboard text, both ways | Built. The notes do not record a test on a device |
| Pictures on the clipboard | Not built |
| The phone's notifications on the computer | Built, not tried on a phone |
| Details each device tells about itself | Built. The Linux half was never run |
| Sending from outside the phone app | Built. Sharing from a cold start was tried on an emulator |
| Sending from outside the desktop app | Built. The notes say none of it had been seen on a screen when it was written |
| Staying connected in the background | Built. Coming back after a restart was tried on an emulator. Not tried on a real phone with a battery saver |
| The remote: trackpad and slides | Built. Tried from a phone on an emulator to a stand-in computer. The pointer has not been seen moving on a Mac |

## Pairing

Pairing makes one phone and one computer trust each other. Each device keeps one partner. Pairing again replaces it.

**On the computer.** Without a phone, the desktop app shows only the Connect screen (`rust/crates/desktop/src/screens/connect/`). While its window is open it does three things at once:

- It shows a QR code. The code is a link, and "Copy link" copies it as text. A code works once and for five minutes, and a fresh one replaces it. A new code is also made when the computer's address changes.
- It lets phones on the network find it. When a phone asks to pair, the screen shows "Does (the phone's name) show (number)?" with "Yes, connect" and "Cancel".
- It looks for phones on the network and lists up to three. Clicking one asks it to pair. The Android app answers while it looks for a computer and is on screen.

Closing the window stops all three.

**On the phone.** Until there is a computer, the app is all about connecting (`Stage.kt` and `connect/`). On Android 17 and later it first explains and asks for access to the local network. Then it looks for computers. One computer nearby gets the whole screen with a "Connect" button. Several are a plain list. Tapping one asks it to pair, and both show a number to compare. The round button opens the camera to scan the computer's code instead. The code is a `syncbridge://` link, so the phone's own camera app can open it too.

A link that opens the app from outside is not used right away, because any app or web page can make one. The phone asks "Connect to a computer?", says which address the link points at and, if a computer is paired, that it will take its place, and offers "Connect" and "No thanks". Every code, from a link or from the scanner, must point at a number address on a local network. One that points anywhere else is refused, and a name is never looked up.

When pairing fails, the phone has a screen for each reason: the computer said no, it took too long, the code is spent, or it cannot be reached (`Failed` in `connect/ConnectScreens.kt`). A code that was refused for pointing outside the network shows the screen for a spent code. It has no sentence of its own yet.

Pairing with another computer empties the phone's lists, as disconnecting does. What was allowed for the computer before isn't carried over: "Take files without asking" and "Show this phone's alerts" are off again, and the phone asks anew whether to connect by itself.

After pairing, the phone asks "Connect by itself from now on?". "Yes, every time" keeps the connection alive while the app is closed. "Only while SyncBridge is open" does not. Staying connected comes with a small notification, and the question says so.

When a code fails while the phone has a computer, that one stays, and a sheet says what went wrong and that it's still there.

**Disconnecting.** On the computer: "Disconnect" under the phone in the sidebar, or in Settings. On the phone: on Home. Both ask first. If the other device is connected, it is told, forgets this one too, and says who disconnected. With the phone app closed, a quiet notification says it. If the other device is away, or the message is lost, it keeps its record until it is disconnected there too, and the question says so. Quitting, restarting or losing the network never disconnects anyone.

Details of both ways of pairing are in [protocol.md](protocol.md#pairing).

## Files and folders

**Sending from the computer.** On the Files screen, drop files or folders anywhere on the window, or use "Choose files". The desktop sends one at a time, oldest first (`send_next` in `screens/files/transfers.rs`). Each one is offered to the phone and waits for a yes. A folder goes as one thing: the row shows how many files are in it and their size together, and the phone is asked once.

**Receiving on the phone.** The app goes to the Files tab when something is offered. The question is in a bubble under the slot, with "No" and "Take it", then the progress with a cross to stop it. A single file is saved through Android's MediaStore into `Download/SyncBridge`. It is hidden from other apps until it is complete. A folder is written by the engine straight into `Download/SyncBridge`, and Android is then told to look at the folder so the gallery finds new pictures. An offer bigger than the free space is turned down with "No room for it" before the computer is told yes. If the file cannot be opened, or cannot be shown to other apps at the end, its hidden entry is deleted and the list says it failed. Hidden, unfinished entries that an earlier run of the app left in `Download/SyncBridge` are deleted when the app starts.

With the app closed, the offer arrives as a notification with "No thanks" and "Take it". Tapping the notification opens a small sheet with bigger buttons (`link/OfferActivity.kt`). That sheet opens by itself if "Ask over other apps" was allowed, once for each offer. Tapped away, the question waits in the notification. Notifications that an earlier run of the app left behind are taken away when the app starts, because they can no longer be answered.

**Sending from the phone.** On the Files tab, tap the send button to open Android's file picker, or flick a paper up. Each picked file is opened and handed to the engine as an open file. The phone cannot send a folder.

A file that arrived opens after a tap on its row, in whatever app shows that kind. The other app may read that one file and nothing else. Files that would install something, like an APK or a certificate, have no "Open". A folder opens Download/SyncBridge.

**Receiving on the computer.** If the big window is in front and showing Files, the question is there. Otherwise, on a Mac, a bubble opens under the menu bar icon with the question (or, when files are taken without asking, with the file arriving), then the progress, then where the file went. Where there is no bubble, the big window opens on Files to ask. Received files go to `Downloads/SyncBridge` in the home folder. Several files can arrive at once.

**Switches.**

| Switch | Where | Default | What it does |
|---|---|---|---|
| Take files without asking | Settings, on each device | Off | Answers yes to everything the paired device offers. It belongs to the device it was switched on for: after disconnecting, or with another device, it is off again. On the phone, with the app closed, one quiet notification says what was saved, and counts the files when there are several |

**Limits and behaviour.**

- Nothing is queued while the other device is away. A file sent then fails right away with the reason, and can be tried again by hand.
- On the phone, something shared from another app can only be tried again while that app still lends it. After that the row says "Share it again from the app it came from".
- The computer says the phone is away only after 2 seconds without it, so short drops are not mentioned. After starting or waking up it says "Looking for (the phone's name)" until it knows. Files added in the meantime wait those few seconds for the answer, and then go or fail (`screens/files/presence.rs`). The phone shows "reconnecting" first and "away" after 12 seconds (`GIVE_UP` in `link/EngineBridge.kt`).
- A file shared into the phone app right after it opened waits up to 8 seconds for the computer before it gives up.
- Existing files are never replaced. A second `photo.jpg` becomes `photo (2).jpg`.
- A folder arrives whole or not at all. A folder can hold at most 100,000 files, and symbolic links, empty folders and `.DS_Store` files are left out.
- Every file is checked against a BLAKE3 checksum before it is kept.
- Either side can stop a transfer halfway.
- While its background service runs, the phone stays awake while a file is moving, and never longer than an hour.

**Tried.** According to the notes: a file each way on an emulator against a stand-in computer, files over real Wi-Fi with a real phone, and a folder from the computer to a real phone running Android 16, where a second one became "Trip (2)". The notes also record that speed depends on the Wi-Fi band. With the phone on 2.4 GHz and the computer on 5 GHz of the same router, 2.5 MB took about 20 seconds to the phone and 1 second back. With both on 5 GHz it took under a second each way. Not tried: the phone's hotspot, and Linux.

## Clipboard

Only text is synced. Pictures are not sent.

**On the computer.** The Clipboard screen is one list of cards. Lighter cards came from the phone and have a copy button. Darker ones were copied on the computer and have a button that sends them again. While "Sync the clipboard" is on:

- What is copied on the computer goes to the phone. The app looks for a new copy every half second. On macOS it asks how often the clipboard has changed, which does not read it, and only reads when that number moved. Anything a password manager marked as concealed or transient is skipped. On Linux there is no such number and no such mark, so the text itself is compared.
- What the phone sends lands on the computer's clipboard, ready to paste. It is not sent back.
- Text that is copied while the phone is away is not listed and not sent. When the phone comes back, the last text that was sent is sent once more, in case the phone missed it.

With the switch off, the phone's text is only listed, and its copy button puts it on the clipboard.

**On the phone.** The Clipboard tab is the same list. Darker cards are from the computer. With sync on:

- What the computer copies is put on the phone's clipboard by itself, also while the app is not on screen, because writing the clipboard is allowed in the background.
- What the phone copies goes up only while the app is in front. Android 10 and later lets nobody read the clipboard otherwise. Only what is new goes by itself: not text that came from the computer, and not text copied before the last one that went up, the last one that came down, or the pairing (`copiedUpTo`). What the phone holds and has not sent is the top card, with a send button.
- Text that a password manager marked as sensitive is shown as "Something private" and is not sent by itself. It is sent if the person taps send.

The quiet notification has "Send what I copied" while the computer is there. It opens a small sheet that reads the clipboard, sends it and closes, because Android lets only a window in front read it. The phone has to be unlocked. What came from the computer, and what isn't text, isn't sent, and the sheet says so. A copied file never counts as text.

When the whole text from the computer is one plain web address, its card also has "Open". Anything that could mislead, like another name before the host, has none (`clipboard/WebAddress.kt`).

With sync off and the app not on screen, text from the computer arrives as a quiet notification, without a sound, with "Copy here". The background service posts it, so this needs "Connect by itself" to be on.

**Switches.**

| Switch | Where | Default | Remembered as |
|---|---|---|---|
| Sync the clipboard | Clipboard screen and Settings on the computer | On | `sync-clipboard` in the settings file |
| Sync | Clipboard tab on the phone | On | `syncs_clipboard` in the phone's preferences |

**Limits.**

- One clip can be at most 1 MiB of text (`MAX_CLIP`).
- Each device lists at most 50 clips, and forgets a clip three hours after it was copied.
- The lists live in memory only. They are gone when the app quits, and on the phone they are never written to storage.
- There is no question before a clip arrives.

**Not built.** Pictures, and a Quick Settings tile on the phone for sending what is copied without opening the app.

## Notifications from the phone

A notification that arrives on the phone is shown on the computer as one of the computer's own.

**On the phone.** "Show this phone's alerts" on the Alerts tab is off until someone switches it on. Switching it on opens Android's page for notification access, because the phone has to allow that too. The switch shows as on only when both are true. `link/AlertListener.kt` then hears every notification and skips:

- SyncBridge's own notifications.
- Ongoing ones, such as music, a download, or a call in progress.
- The header of a group.
- Anything the posting app marked as secret.
- A notification that says the same as last time.
- Anything from an app switched off on the Alerts tab. The tab lists the apps with an icon on the home screen. Other apps always pass.
- Everything while the phone is in use (screen on and unlocked), if "Only while this phone is locked" is on.

What is sent: a key, the app's name, the title and the text. While the computer is away, a notification is dropped, not kept for later. The app's name is taken from the notification itself, so apps without an icon on the home screen have one too. If the notification does not say, the name is left empty. A package name is never sent in its place.

**On the computer.** `alerts.rs` shows it through the system: the notification centre on a Mac, the desktop's notification service on Linux. The headline is the app and the title, like "Messages: Zoë". A newer notification with the same key replaces the older one. The Alerts screen lists what arrived, newest first, at most 100, until SyncBridge quits. A number beside "Notifications" in the sidebar counts what came since someone last looked.

**Switches.**

| Switch | Where | Default | What it does |
|---|---|---|---|
| Show this phone's alerts | Alerts tab on the phone | Off | Nothing leaves the phone while it is off |
| Only while this phone is locked | Alerts tab on the phone | On | Nothing is sent while the phone is in use |
| One for each app | Alerts tab on the phone | On | Off, that app's notifications stay on the phone |
| Show alerts on this computer | Alerts screen and Settings on the computer | On | Off, nothing from the phone is shown or listed |

**Limits.** A notification is cut to 4096 bytes. macOS asks once whether SyncBridge may show notifications, in a prompt that leaves after a few seconds. Until someone allows it, notifications land in the notification centre without a banner. On a Mac, nothing is shown when the app runs outside an app bundle, as with `cargo run`.

A notification that leaves the phone, because it was read or swiped away, leaves the computer about 2 seconds later: from its notification centre and from the list. The wait is there because many apps take one away and post it anew for every update (`link/PassedAlerts.kt`).

**Not built.** Answering from the computer.

**Tried.** See [status.md](status.md).

## Details each device tells about itself

**The computer tells the phone** its system, model, chip, memory, disk, battery, uptime and the version of SyncBridge. It does so when the phone arrives and every minute after (`tell_about_this_computer` in `rust/crates/desktop/src/app.rs`). The phone's Home tab shows these as lines, with thin bars for memory, disk and battery. Home also shows how fast the last file went, which the phone measures itself.

`about.rs` finds the details out by running the system's own tools and reading its files: `sw_vers`, `system_profiler`, `sysctl`, `vm_stat`, `pmset` and `df` on a Mac; `/etc/os-release`, `/proc`, `/sys` and `df` on Linux. The notes say the Linux half is written but was never run.

**The phone tells the computer** which Android version it runs and its battery, when the computer arrives and every minute after (`tellAboutThisPhone` in `link/EngineBridge.kt`). The computer shows only the battery, under the phone's name in the sidebar, like "82%, charging". The line is empty while the phone is away.

There is no switch for this. Nothing else about either device is sent.

## Sending from outside the apps

**On the phone.** These lead to a small sheet over the other app (`share/SendActivity.kt`). The main app does not open, and the sheet closes by itself.

| Entry | What it sends |
|---|---|
| "Send to my computer" in any app's share menu | Files. Text that is not a file, like a link from the browser, goes as copied text |
| "Send to Mac" or "Send to computer" in the menu over selected text | The selected text, as copied text. It never touches the phone's clipboard |

Only `content://` addresses are taken from other apps. Without a paired computer, the sheet says so and nothing is kept.

**On the computer.** Files handed in from outside go to a small window, 340 points wide, that shows them on their way and closes 1.5 seconds after everything has arrived (`small/sending.rs`). The big window does not open, also when the app is started this way. If the phone has not connected yet, the window waits ("Looking for it") until the phone is here or has clearly been away for 2 seconds.

| Entry | Platform | How it reaches the app |
|---|---|---|
| "Open With" in the Finder, or dropping on the Dock icon | macOS | `CFBundleDocumentTypes` in the bundle's `Info.plist` |
| "Send to phone" in the right-click menu | macOS | A macOS Service, `outside/service.rs` |
| "SyncBridge" in the Share menu | macOS | A share extension that opens a `syncbridge-send:` address |
| "Open With" in a file manager | Linux | `assets/linux/com.nascent.syncbridge.desktop` passes the files as arguments |
| Files named on the command line | Both | `outside::from_arguments` |

The macOS entries exist only for the bundled app, not for `cargo run`. The Share menu entry has to be switched on once in System Settings. More in [desktop.md](desktop.md#files-from-outside).

**Tried.** The notes record sharing from a cold start on an emulator for the phone. For the desktop they say none of it had been seen on a screen when it was written. A known gap on Linux: "Open With" starts a second SyncBridge if one is already running, and that one cannot reach the phone.

## Look and keyboard on the computer

The desktop app is light or dark like the computer, and changes along with it. There's no setting for that. Every control can be reached with Tab and pressed with Enter or Space, and a ring shows where the keyboard is. Cmd (Ctrl on Linux) with 1, 2 and 3 opens Files, Clipboard and Alerts, and with a comma Settings. A question about a file or a pairing number never has the focus by itself, so typing can't answer it.

A card from the phone whose whole text is one plain web address has "Open", by the same rule as on the phone (`screens/clipboard/address.rs`).

The small sending window can be hidden while the files go on. It comes back if one of them fails, and "Try again" sends only those.

## The remote

The phone is the computer's trackpad, and turns its slides.

**On the phone.** The Remote tab has two modes. Trackpad: one finger moves the pointer, a tap clicks, two fingers scroll, a tap with two fingers is a right click, and "Click" held while moving drags. Slides: "Next" and "Back", and the phone's volume keys do the same. The remote is only open while that screen is in front: leaving the tab or the app, the screen going off and the phone locking all end it.

**The computer has to say yes.** Until it has, the phone shows "(name) hasn't said yes to this yet" and "Ask (name)". Tapping that makes the computer ask its person, "Let (phone) move the pointer and press keys here?", in the bubble under the menu bar icon or in the big window, with "No thanks" and "Allow". The answer comes back to the phone, and a yes opens the pad. The same choice is a switch in the computer's Settings, "Let this phone control it". It's off at first, and off again for another phone.

**macOS has to allow it too.** Moving the pointer needs the Accessibility permission. When someone says "Allow" and it's missing, macOS shows its own question, and the line under the switch in Settings has "Open settings", which opens that page. The phone hears its yes the moment macOS allows it.

**Stopping it.** On the computer: Esc twice within a second on its own keyboard, "Stop the remote" in the menu bar icon's menu, or the switch. Each of those switches it off, and the phone has to ask again. It also ends, without being switched off, when the screen locks or sleeps, the phone leaves, or the app quits. Everything that was held is let go of.

**What it can and can't do.** The phone can send pointer movement, the two mouse buttons, scrolling, and "next" and "back". There is no message for a letter. But a pointer can do whatever a mouse can: press buttons, and paste what's on the clipboard. So while the phone is in control, text copied on the phone is only listed on the computer and not put on its clipboard, and a file the phone offers waits until the remote is over.

**Limits.** Not on Linux yet: the switch is there and says so. The macOS app is signed without a certificate, so macOS is expected to forget the permission each time the app is built again.

**Tried.** From a phone on an emulator to a stand-in computer: asking, yes and no, moving, tapping, "Click" held for five seconds, the slide keys, the volume keys, a stop from the computer, and the screen going off. Not tried: a real Mac moving its pointer.

## Running in the background

**On the computer.** Closing the window keeps SyncBridge running, as long as there is an icon in the menu bar or the system tray to bring it back. The link stays up without a window, and files keep arriving. On a Mac the app is in the Dock while its big window is open, and only in the menu bar once that is closed. Quitting with the keyboard needs two presses within 2 seconds while the window is open. "Open when the Mac starts" (or "the computer") starts SyncBridge at login without a window. More in [desktop.md](desktop.md#running-in-the-background).

**On the phone.** With "Connect by itself" on, a foreground service keeps the app alive with one quiet notification that says how things stand. It starts again after the phone restarts or the app is updated. When the network changes, the phone calls the computer again. With "Ask me first", nothing runs once the app is closed. The "Keep SyncBridge running" page in Settings lists what a phone needs so the service is not stopped. More in [android.md](android.md#the-foreground-service).

Closing the app, also by swiping it away, keeps it connected. Stopping it on purpose, with "Force stop" or from the list of apps running in the background, keeps it stopped until someone opens it. While the computer is out of range the notification changes once, to "Away", and when it was swiped away it isn't shown again until the app was open.

**Tried.** Coming back after a restart and the computer going away were tried on an emulator. Starting at login on a Mac with the LaunchAgent in place was not tried. Real phones with battery savers were not tried.

## Not built

- Sending a folder from the phone.
- Pictures on the clipboard.
- The Quick Settings tile on the phone.
- Answering notifications from the computer.
- Windows, iPhone, transfers over the internet, linking without Wi-Fi, screen mirroring, calls and SMS. `design/GOAL.md` leaves these out on purpose.
