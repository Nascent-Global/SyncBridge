# Features

This page lists what a person can do with SyncBridge. For each feature it says how it behaves on the phone and on the computer, and which switches and limits it has.

"The computer" is a Mac, a Linux computer or a Windows computer. Where the three differ, the text says so, and [desktop.md](desktop.md) has the details. Whether a feature works, is untested or is not built is in [status.md](status.md).

## Pairing

Pairing makes one phone and one computer trust each other. Each device keeps one partner. Pairing again replaces it.

Each device asks once. The phone finds the computer, and one tap on it connects. The computer then asks its person whether the phone that's connecting is the right one.

**On the computer.** Without a phone, the desktop app shows the Connect screen (`rust/crates/desktop/src/screens/connect/`), and Settings over it when someone opens them. Without a phone, the panel under its icon shows the same: the code, "Copy link", and the number to compare when a phone asks. It lists no phones. While the window or the panel is open it does three things at once:

- It shows a QR code. The code is a link, and "Copy link" copies it as text. A code works once and for five minutes, and a fresh one replaces it. A new code is also made when the computer's address changes.
- It lets phones on the network find it. When a phone asks to pair, the screen shows "Does (the phone's name) show (number)?" with "Yes, they match" and "No".
- It listens for phones on the network, which is how it knows that it may use the local network. It doesn't list them and never asks one to pair. Under the code it says "Or open SyncBridge on your phone and tap (this computer's name)".

They stop once neither the window nor the panel is open.

**On the phone.** A phone that never had SyncBridge starts with the first start (see [Permissions](#permissions)), and then, until there is a computer, the app is all about connecting (`Stage.kt` and `connect/`). It looks for computers. One computer nearby gets the whole screen with a "Connect" button. Several are a plain list. Tapping one is the phone's yes, once it has been in sight for a second, so that a finger already on its way to something else doesn't count: both then show a number, and only the computer's person answers. The phone says "Look at (name)" and "If it shows (number) too, click “Yes, they match” there", draws the computer with the same number on its screen, and has "Don't connect" as the way out. The round button opens the camera to scan the computer's code instead. The code is a `syncbridge://` link, so the phone's own camera app can open it too.

A link that opens the app from outside is not used right away, because any app or web page can make one. On a phone that is still in its first start, it waits until that is over. The phone asks "Connect to a computer?", says which address the link points at and, if a computer is paired, that it will take its place, and offers "Connect" and "No thanks". Every code, from a link or from the scanner, must point at a number address on a local network. One that points anywhere else is refused, and a name is never looked up.

When pairing fails, the phone has a screen for each reason: the computer said no, it took too long, the code is spent, or it cannot be reached (`Failed` in `connect/ConnectScreens.kt`). A code that was refused for pointing outside the network has a sentence of its own: "That code points outside your network, so SyncBridge won't use it."

Pairing with another computer empties the phone's lists, as disconnecting does. What was chosen for a device belongs to that device: each app keeps the choices for the last five under the fingerprint that pairing proved, never under a name, and they come back when that same device is paired again, also after "Disconnect". On the phone that's "Connect by itself", "Take files without asking", alerts with "Only while this phone is locked" and the apps switched off, clipboard sync, and "Let (name) ring this phone". On the computer it's "Take files without asking" and the remote's switch. A device that was never here starts with everything on: alerts, the remote, ringing, staying connected, and its files taken without a question. A broken line among the phone's remembered computers counts as a computer that was never here.

On the computer, "Yes, they match" connects at once, because the phone has said yes already. With a phone that still runs an older SyncBridge, which asks its person too, the screen shows that the yes was taken: the number stays, the button can't be pressed again, and it says "Waiting for (name)", and in the window also "Tap “Yes, they match” there too".

Nothing on the network can start a pairing with the phone. A computer that asks one is told no, and the phone shows nothing. What this way of pairing checks, and what it doesn't, is in [privacy-and-security.md](privacy-and-security.md#limits).

After pairing, nothing more is asked, and no page comes on either device: each asked for what it needs at its first start. The phone stays connected by itself from the start, also while the app is closed, with a small notification that says how things stand. "Connect by itself" in Settings can be set to "Only while SyncBridge is open" instead. See [Permissions](#permissions).

When a code fails while the phone has a computer, that one stays, and a sheet says what went wrong and that it's still there.

**Disconnecting.** On the computer: the "Disconnect" button under the phone in the sidebar, or in Settings. On the phone: the "Disconnect" button on Home, on a line of its own. Both ask first, "Disconnect (name)?" with "Disconnect" and "Stay connected". If the other device is connected, it is told, forgets this one too, and says who disconnected. With the phone app closed, a quiet notification says it. If the other device is away, or the message is lost, it keeps its record until it is disconnected there too, and the question says so. Quitting, restarting or losing the network never disconnects anyone. A disconnect that someone began on the phone is finished at its next start if the app ended in the middle of it.

Details of both ways of pairing are in [protocol.md](protocol.md#pairing).

## Files and folders

**Sending from the computer.** On the Files screen, drop files or folders anywhere on the window, or use "Choose files". "Send files…" in the menu of the menu bar or tray icon opens the same file picker while there's a phone. The desktop sends one at a time, oldest first (`send_next` in `screens/files/transfers.rs`). Each one is offered to the phone and waits for a yes. A folder goes as one thing: the row shows how many files are in it and their size together, and the phone is asked once.

**Receiving on the phone.** The app goes to the Files tab when something is offered. The question is in a bubble under the slot, with "No thanks" and "Take it", then the progress with a cross to stop it. A single file is saved through Android's MediaStore into `Download/SyncBridge`. It is hidden from other apps until it is complete. A folder is written by the engine straight into `Download/SyncBridge`, and Android is then told to look at the folder so the gallery finds new pictures. An offer bigger than the free space is turned down with "No room for it" before the computer is told yes. If the file cannot be opened, or cannot be shown to other apps at the end, its hidden entry is deleted and the list says it failed. Hidden, unfinished entries that an earlier run of the app left in `Download/SyncBridge` are deleted when the app starts.

With the app closed, the offer arrives as a notification with "No thanks" and "Take it". Tapping the notification opens a small sheet with bigger buttons (`link/OfferActivity.kt`). Over the home screen that sheet opens by itself, once for each offer, if "Questions over your home screen" and "Usage access" are both allowed on the Permissions page. Over another app it stays a notification. A yes on it doesn't count in its first second. Tapped away, the question waits in the notification. Notifications that an earlier run of the app left behind are taken away when the app starts, because they can no longer be answered.

**Sending from the phone.** On the Files tab, tap "Send files" to open Android's file picker, or flick a paper up. Each picked file is opened and handed to the engine as an open file. The phone cannot send a folder.

**A screenshot that was just taken** (`shots/`). Once someone has chosen their Screenshots folder, on the last line of the phone's Permissions page, a new screenshot is offered in a notification: "Send this screenshot to (name)", with its name, its size, a small picture of it and "Send". A tap sends that one file the way files go, in the small sheet, and the computer asks about it like any file. "Send" needs the phone unlocked, and a tap only counts once the notification has been there for a second. The phone looks only while the computer is here and the background service runs, so it needs "Connect by itself". It offers what is less than 10 seconds old, once, and a newer offer takes the place of the last. Any folder can be chosen, but only screenshots in it are offered: pictures in a folder called Screenshots (the chosen one, or one right inside it), or whose name begins with "Screenshot". The folder is listed again only when Android says something changed, and at most every 4 seconds. No photos permission is asked for.

While nothing has moved yet, the Files tab has a drawing where the list will be: the slot, and the broken outline of a paper that hasn't come out of it. Until a file was sent from here, the front paper lifts once by itself when the tab opens, three times at most.

One line of help can stand under a file that has just moved, once ever each (`files/Hints.kt`): after the first file sent from inside the app, that any app can share to the computer; after the first that had to be answered, that files can be taken without asking, which leads to that switch; and after the first that waited in a notification, that the question can come up with big buttons, which leads to Android's page for it.

A file that arrived opens after a tap on its row, in whatever app shows that kind. The other app may read that one file and nothing else. Files that would install something, like an APK or a certificate, have no "Open". A folder opens Download/SyncBridge.

**Receiving on the computer.** If the big window is in front and showing Files, the question is there. Otherwise, on a Mac, a bubble opens under the menu bar icon with the question (or, when files are taken without asking, with the file arriving), then the progress, then where the file went. Where there is no bubble, the big window opens on Files to ask. Received files go to `Downloads/SyncBridge` in the home folder. Several files can arrive at once. In the list, a saved file's row says "Saved in Downloads/SyncBridge" and has a "Show" button. If the file was moved since, "Show" opens the nearest folder that's still there.

**Switches.**

| Switch | Where | Default | What it does |
|---|---|---|---|
| Take files without asking | Settings, on each device | On | Answers yes to everything the paired device offers. Switched off, each file asks first: "Take it" or "No thanks". The choice belongs to the device it was made for, and another device starts with it on. On the phone, with the app closed, one quiet notification says what was saved, and counts the files when there are several |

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

## Clipboard

Text and pictures are synced. A picture goes as a PNG or JPEG file of at most 5 MB.

**On the computer.** The Clipboard screen is one list of cards. Lighter cards came from the phone and have a copy button. Darker ones were copied on the computer and have a button that sends them again. While "Sync the clipboard" is on:

- What is copied on the computer goes to the phone. The app looks for a new copy every half second. On macOS it asks how often the clipboard has changed, which does not read it, and only reads when that number moved. Anything a password manager marked as concealed or transient is skipped. Windows has a count and marks of its own, which are used the same way. On Linux there is no such number and no such mark, so the text itself is compared.
- What the phone sends lands on the computer's clipboard, ready to paste. It is not sent back.
- Text that is copied while the phone is away is not listed and not sent. When the phone comes back, the last text that was sent is sent once more, in case the phone missed it.

With the switch off, the phone's text is only listed, and its copy button puts it on the clipboard.

A picture that is copied on the computer is a card like a text, led by a small preview, with "Picture, 1.4 MB" and where it's from. The clipboard's text counts first: a picture is taken only when what was copied has no text. It goes to the phone like text, and its card says "Going to (name)" until the phone has it, then a check and "It arrived". No line fills up meanwhile, because the link doesn't say how far a picture is. A picture of more than 5 MB, or one for a phone that doesn't take pictures, says so and has "Send as a file", which sends it the way files go, so the phone is asked about it. A picture from the phone is on the computer's clipboard already while sync is on, and its button copies it again. Only a Mac takes pictures from the phone: a Linux or Windows computer says that it takes none, and still sends its own. Many Mac apps copy a TIFF, which is turned into a PNG first. Other kinds, like GIF, are left alone. A picture that can't be opened is not listed, not sent and not put on the clipboard, and nothing on the screen says so. More in [desktop.md](desktop.md#pictures).

A card with a web address that was copied on the computer has "Open on my phone". See [A web address on the other device](#a-web-address-on-the-other-device).

**On the phone.** The Clipboard tab is the same list. Darker cards are from the computer. Empty, it shows the two devices with "Copy on one, paste on the other", and says that Android only lets the app in front read what is copied. With sync on:

- What the computer copies is put on the phone's clipboard by itself, also while the app is not on screen, because writing the clipboard is allowed in the background.
- What the phone copies goes up only while the app is in front. Android 10 and later lets nobody read the clipboard otherwise. Only what is new goes by itself: not text that came from the computer, and not text copied before the last one that went up, the last one that came down, or the pairing (`copiedUpTo`). What the phone holds and has not sent is the top card, with a send button.
- Text that a password manager marked as sensitive is shown as "Something private" and is not sent by itself. It is sent if the person taps send.

A picture on the phone's clipboard works the same way (`clipboard/PhonePicture.kt`). While the app is in front, a picture that the phone's clipboard holds is the top card, with a small preview and its size. With sync on, one that was just copied goes up by itself if the computer takes pictures. A kind other than PNG or JPEG is turned into a PNG first. Its card says "Sending" until the computer has it, and ends with a reason when the computer leaves, says no, or says nothing for two minutes. More than 5 MB, or a computer that doesn't take pictures, says so and has "Send as a file". A picture marked as sensitive shows as "Something private" without a preview, and only goes after a tap on send.

A picture from the computer is a card with its preview and a copy button. With sync on it is put on the phone's clipboard by itself. Android's clipboard holds an address and not the picture, so the app writes the picture into one folder of its cache and lends that one address through a provider that other apps can't ask by themselves (`clipboard/PictureShelf.kt`). An app that pastes may read that one picture until something else is copied.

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
- A picture can be at most 5 MiB (`MAX_PICTURE`), and only a PNG or a JPEG travels. The length and the first bytes are checked before room is made for it. A device takes at most 2 at once and 8 in 10 seconds.
- Neither app opens a picture before it has read how large it says it is. The computer opens at most 40 million pixels. The phone opens at most 25 million, and none with a side longer than 30,000.
- Each device lists at most 50 clips, and forgets a clip three hours after it was copied. The phone keeps only the newest picture, from either device. The computer keeps pictures up to 64 MB together, and the newest always stays.
- The lists live in memory only, and are gone when the app quits. Two things are written to storage. On the phone, the newest picture from the computer is a file in the app's cache while it is on the clipboard: it is deleted when a newer one arrives, when the list is cleared, on disconnect and when another computer is paired. On the computer, a picture that goes as a file is written to `clipboard` in the app's data folder, readable by this person only, and is removed the next time SyncBridge starts.
- There is no question before a clip arrives, text or picture.
- "Send what I copied" on the phone's notification sends text only.
- While the phone controls the computer, a picture from the phone is only listed, like text.

**Not built.** The line that fills up while a picture goes, a card for a picture that couldn't be opened on the computer, and a Quick Settings tile on the phone for sending what is copied without opening the app.

## Notifications from the phone

A notification that arrives on the phone is shown on the computer as one of the computer's own.

**On the phone.** "Show this phone's alerts on (name)" on the Alerts tab is on for a computer that was just paired, and the first start has a step for it, "This phone's alerts on your computer", with "Reading notifications" and its button. Nothing leaves the phone before Android allows reading notifications. Switched off, it stays off for that computer. While it's off, the tab shows what alerts do: the phone, the computer, and a notification that goes across once. Switching it on opens Android's page for notification access, because the phone has to allow that too. Until it does, the tab says "Not allowed on this phone yet" with "Allow", which opens that page again. The switch shows as on only when both are true. Then a line under it says when the last notification went and from which app, like "The last one went at 14:02, from Messages", or "Nothing has gone yet". `link/AlertListener.kt` then hears every notification and skips:

- SyncBridge's own notifications.
- Ongoing ones, such as music, a download, or a call in progress.
- The header of a group.
- Anything the posting app marked as secret.
- A notification that says the same as last time.
- Anything from an app that was switched off. One row on the Alerts tab, "Apps", says how many are off and opens a page of its own (`alerts/AppsScreen.kt`) with a search that filters while typing and a switch for each app with an icon on the home screen. Other apps always pass.
- Everything while the phone is in use (screen on and unlocked), if "Only while this phone is locked" is on.

What is sent: a key, the app's name, the title and the text. While the computer is away, a notification is dropped, not kept for later. The app's name is taken from the notification itself, so apps without an icon on the home screen have one too. If the notification does not say, the name is left empty. A package name is never sent in its place.

**On the computer.** `alerts.rs` shows it through the system: the notification centre on a Mac, the desktop's notification service on Linux, a toast on Windows. The headline is the app and the title, like "Messages: Zoë". A newer notification with the same key replaces the older one. The Alerts screen lists what arrived, newest first, at most 100, until SyncBridge quits. A number beside "Alerts" in the sidebar counts what came since someone last looked.

**The computer can ask for them.** The phone tells the computer whether its switch is on. While it's off, the computer's Alerts screen says "(name) isn't showing its alerts here yet" and has "Ask (name)". That puts "Show this phone's alerts on (name)?" on the phone, with "No thanks" and "Allow": over the app while it's open, and otherwise as a notification, where "Allow" needs the phone unlocked. "Allow" switches alerts on and opens Android's page for notification access if that's still missing. The computer hears yes only once both are true, and waits 2 minutes. After a no, the phone goes on saying no by itself for 30 seconds, and the computer's button is back when that time is over. Nothing is asked when alerts are on already. The rules are in [protocol.md](protocol.md#remote-ask-and-alerts-ask).

On a Mac, a line above the computer's list says how macOS stands to notifications, with the button for it: "Show me one" before macOS has asked, and "Open settings" when they're refused or banners are off.

**Closing one from the computer.** Each row of the computer's Alerts list ends in a cross, "Close here and on (name)", if the phone said that it closes them. Pressing it closes the notification on the phone, and the row leaves the list and the system only if the phone was told. While the phone is away the crosses are dimmed. "Clear" only empties the computer's list. The phone closes a notification only if it had passed that one on to this computer and it is still there, and only while its alerts are on (`close` in `link/AlertListener.kt`). Closing a notification in the Mac's Notification Centre does not reach the phone: GPUI 0.3.0 has no way to hear of it.

**Switches.**

| Switch | Where | Default | What it does |
|---|---|---|---|
| Show this phone's alerts on (name) | Alerts tab on the phone | On for a computer that was just paired | Nothing leaves the phone while it is off, or before Android allows reading notifications |
| Only while this phone is locked | Alerts tab on the phone, while alerts are on | On | Nothing is sent while the phone is in use |
| One for each app | The page behind "Apps" on the Alerts tab | On | Off, that app's notifications stay on the phone |
| Show alerts on this computer | Alerts screen and Settings on the computer | On | Off, nothing from the phone is shown or listed |

**Limits.** A notification is cut to 4096 bytes. The computer can close at most 200 notifications in 10 seconds, and the rest is dropped. macOS asks once whether SyncBridge may show notifications, in a prompt that leaves after a few seconds. Until someone allows it, notifications don't show as banners, and the line above the list says so. On a Mac, nothing is shown when the app runs outside an app bundle, as with `cargo run`.

A notification that leaves the phone, because it was read or swiped away, leaves the computer about 2 seconds later: from its notification centre and from the list. The wait is there because many apps take one away and post it anew for every update (`link/PassedAlerts.kt`).

**Not built.** Answering from the computer.

## Details each device tells about itself

**The computer tells the phone** its system, model, chip, memory, disk, battery, uptime and the version of SyncBridge. It does so when the phone arrives and every minute after (`tell_about_this_computer` in `rust/crates/desktop/src/app.rs`). The phone's Home tab shows these as lines, with thin bars for memory, disk and battery. Home also shows how fast the last file went, which the phone measures itself.

`about.rs` finds the details out by running the system's own tools and reading its files: `sw_vers`, `system_profiler`, `sysctl`, `vm_stat`, `pmset` and `df` on a Mac; `/etc/os-release`, `/proc`, `/sys` and `df` on Linux; Windows' own functions on Windows, where the model and the chip are not said.

**The phone tells the computer** which Android version it runs and its battery, when the computer arrives and every minute after (`tellAboutThisPhone` in `link/EngineBridge.kt`). The computer shows only the battery, under the phone's name in the sidebar, like "82%, charging". The line is empty while the phone is away.

With these details each device also says how one thing stands: the phone, whether its alerts are shown on the computer, and the computer, whether the phone may control it right now. Each is sent again right away when it changes, so a screen can say how things stand without asking.

Each device also says what it can do, so nothing is offered that the other one wouldn't know. The phone says that it opens web addresses, takes pictures on its clipboard, closes notifications (while its alerts are on) and rings (while "Let (name) ring this phone" is on). The computer says that it opens web addresses. A Mac also says that it takes pictures, presses media keys and draws the pointer spot, and a Windows computer that it presses media keys. A Mac says how loud it plays and whether its sound is off, again whenever that changes, at most four times a second. A control whose other side can't do it isn't shown, or is dimmed.

**The phone's low battery.** At 15% or less without charging, the line under the phone's name in the sidebar turns red, and one notification of the computer's own says "(name) is at 15%" and "It isn't charging." It comes once each time the battery gets that low, and not again before it was above 15%.

There is no switch for this. Nothing else about either device is sent.

## A web address on the other device

One device offers a web address, the other asks its person, and it opens there only after a yes. Nothing opens by itself, also not with "Take files without asking" on.

**From the computer to the phone.** A card on the computer's Clipboard screen with a web address that was copied there has "Open on my phone". On a Mac, the menu of the menu bar icon has "Open (site) on my phone" for the address that's on the clipboard, which is looked at when the menu opens. The card or the bubble says "Asked. Look at (name)", and then what came of it: "It opened on (name)", "(name) said no thanks", "Nobody answered on (name)" or "(name) is away".

The phone asks "Open (site) from (name)?", with the whole address under it and "No thanks" and "Open" (`link/OpenQuestion.kt`). It asks like for a file: over the app while it's open, otherwise as a notification, or in its sheet over the home screen if that was allowed. A line says so when the address is plain http ("This page isn't encrypted"), leads to a device on the phone's own network, or leads to the phone itself. "Open" stands on the notification only for an ordinary address with a site name of at most 20 letters, on a screen of the usual width with text no larger than usual, because Android cuts long titles off. Otherwise a tap opens the sheet, which shows all of it. "Open" on the notification needs the phone unlocked. A yes counts only after the question was in sight for a second, and only for the question it was given for. The address opens in the phone's browser. If nothing on the phone opens web addresses, the phone says so and the computer hears no.

**From the phone to the computer.** "Open on my computer" is a second entry in any app's share menu, for text that holds one web address. It is only there while the paired computer says that it opens them. A small sheet says "Asked. Look at (name)", then "It opened on (name)", or what happened instead, with "Try again" when the computer was away (`share/OpenSheet.kt`). Closing the sheet doesn't take the question back.

The computer asks "Open (site) from (name)?", with the whole address under it, "No thanks" and "Open": in the bubble under the menu bar icon, under the slot when the big window shows Files, or in the big window where there's no bubble. A yes counts only half a second after the question appeared. The system's own browser opens it. While the phone controls the computer the question waits, because the phone's own pointer could say yes.

**Limits.**

- Only `http` and `https` addresses travel, at most 2,048 bytes, with a plain host of at most 60 letters and nothing in front of it. Letters that can't be seen, that turn text around or that only look like another are refused on both ends, before anyone is asked (`WebAddress` in `core`).
- The site is shown in small letters, as a browser reads it. The computer cuts an address after 200 letters with "…", never at its start. The phone shows all of it.
- One question is open at a time in each direction, and a newer one takes the place of the one before.
- The one who offered waits 2 minutes for an answer. After a no, every offer gets a no for 30 seconds without anyone being asked, and so do more than 6 in a minute.
- While the other device is away, nothing is asked and nothing is kept for later.

## Ring my phone

The computer makes the phone ring, to find it.

**On the computer.** "Ring my phone" has a line of its own under the phone in the sidebar, above "Disconnect", and a line in the menu of the menu bar or tray icon. While it rings, the sidebar says "Ringing" and the button is "Stop ringing". If the phone can't, it says "Couldn't ring it", with why where there's room: "It didn't answer", "It can't ring right now" or "It rang too often. Try again in (so many) minutes". Away, the button is dimmed. For a phone that doesn't ring at all, there is no button under the phone.

**On the phone** (`link/Ringing.kt`, `ring/RingScreen.kt`). It rings like a call: the phone's own ringtone, as loud as calls are set. On vibrate it only vibrates. On silent and in Do Not Disturb it makes no sound. No volume or setting is changed. The screen says "(name) is ringing this phone", why there's nothing to hear if that's so, "It stops by itself after a minute", and has one button, "Stop". With the app open that screen lies over everything. With the app closed it comes up by the same rule as a question: over the home screen if that was allowed, and otherwise as a notification with "Stop", which also works on a locked phone. Swiping that notification away stops it too. If nobody stopped it, one quiet notification says "(name) rang this phone" and when.

**Switches.**

| Switch | Where | Default | What it does |
|---|---|---|---|
| Let (name) ring this phone | Settings on the phone, under "Take files without asking" | On | Off, the computer isn't offered ringing, and "Ring my phone" there does nothing here. It is remembered for that computer |

**Limits.**

- A ring lasts a minute at most. The clock is on the phone, so it stops also when the computer sleeps or has gone wrong. It stops when the connection is lost.
- The phone rings at most 4 times in 5 minutes. After that it says no, and for how long.
- With the app closed, ringing needs "Connect by itself", like everything else that reaches a closed app.

## Sending from outside the apps

**On the phone.** These lead to a small sheet over the other app (`share/SendActivity.kt`). The main app does not open, and the sheet closes by itself.

| Entry | What it sends |
|---|---|
| "Send to my computer" in any app's share menu | Files. Text that is not a file, like a link from the browser, goes as copied text |
| "Send to Mac" or "Send to computer" in the menu over selected text | The selected text, as copied text. It never touches the phone's clipboard |
| "Open on my computer" in any app's share menu, while the computer opens links | A web address, which the computer asks about before it opens. See [A web address on the other device](#a-web-address-on-the-other-device) |

Only `content://` addresses are taken from other apps, and none that leads into SyncBridge's own files or through the folder chosen for screenshots (`share/Lent.kt`). Without a paired computer, the sheet says so and nothing is kept.

**On the computer.** Files handed in from outside go to a small window, 340 points wide, that shows them on their way and closes 1.5 seconds after everything has arrived (`small/sending.rs`). The big window does not open, also when the app is started this way. If the phone has not connected yet, the window waits ("Looking for it") until the phone is here or has clearly been away for 2 seconds.

| Entry | Platform | How it reaches the app |
|---|---|---|
| "Open With" in the Finder, or dropping on the Dock icon | macOS | `CFBundleDocumentTypes` in the bundle's `Info.plist` |
| "Send to phone" in the right-click menu | macOS | A macOS Service, `outside/service.rs` |
| "SyncBridge" in the Share menu | macOS | A share extension that opens a `syncbridge-send:` address |
| "Open With" in a file manager | Linux | `assets/linux/com.nascent.syncbridge.desktop` passes the files as arguments |
| Files named on the command line, which is also how "Open with" hands them over on Windows | Every system | `outside::from_arguments` |

The macOS entries exist only for the bundled app, not for `cargo run`. The Share menu entry has to be switched on once in System Settings. More in [desktop.md](desktop.md#files-from-outside).

On Linux and Windows, "Open With" starts a second SyncBridge if one is already running, and that one cannot reach the phone.

## Two themes

Both apps hold two themes: **Classic**, the look the apps started with, and **Material**, which follows Material Design 3. Classic is switched off for now: every phone and computer is drawn in Material, and Settings has no "Theme" to choose. One constant in each app decides that (`CLASSIC_IS_OFFERED` in `ui/theme/Theme.kt` on the phone and in `src/theme.rs` on the computer). A choice of Classic that was saved before stays saved, and counts again when Classic is offered again. Under Material, "Colour" offers four sets of colours: Violet (the classic violet at full strength), Soft violet, Indigo and Plum. In the last three the surfaces are close to grey. A choice shows at once in the whole app and is remembered. Each device has its own choice.

A device where nothing was ever chosen starts in Material with Soft violet.

Light and dark hold for both themes. On the phone that is "Look" in Settings (System, Light, Dark); the computer follows the system. Material's dark surfaces are lighter than Material's own, so dark is never near-black. The colours come from the classic violet by Material's tonal palettes (`ui/theme/MaterialColours.kt` on the phone, `src/material.rs` on the computer, the same numbers), and tests work out the contrast of every pair that carries words, in all four sets, light and dark.

What a screen holds, and its words, are the same in both themes. What differs in Material:

- **Shapes that say how things stand.** The computer on the phone, and the phone on the computer, sit in a shape: scalloped while the other device is here, turning while the phone looks for a computer, a plain rounded square while it's away. The words say it too.
- **The phone's Home** is one card with the computer, its name, its state and "Disconnect", then what isn't allowed yet, then what the computer says about itself. There is no slanted header and no row of colour squares.
- **The phone's Files** shows an empty shelf when nothing has moved. The send button is a floating button with "Send files", and a file on its way has a wavy line.
- **The phone's trackpad** has a strip along its right edge where one finger scrolls, as two fingers do on the pad. It follows "Natural scrolling".
- **A sheet on the phone** that can be put away has a handle. Dragging it down means the same as a tap beside the sheet.
- **The computer's window** has the phone, "Ring my phone" and "Disconnect" in a drawer on the side, and the screen as a rounded pane. Files is two rounded cards, "Send to your phone" and "From your phone", with no slanted edge between them.
- **Buttons, switches and lists** are Material's: a filled button for the one thing to do, a switch with a tick when it's on, rows that belong together in one container.

The icons are Phosphor's in both themes.

## Look and keyboard on the computer

The desktop app is light or dark like the computer, and changes along with it. There's no setting for that. Its theme and colours are chosen in Settings (see [Two themes](#two-themes)). Every control can be reached with Tab and pressed with Enter or Space, and a ring shows where the keyboard is. Cmd (Ctrl on Linux and Windows) with 1, 2, 3 and 4 opens Files, Clipboard, Alerts and Remote, which need a phone, and with a comma Settings, which don't. Settings has "What you can do", a page that lists every feature with where it is. A question about a file or a pairing number never has the focus by itself, so typing can't answer it.

A card from the phone whose whole text is one plain web address has "Open", by the same rule as on the phone (`screens/clipboard/address.rs`).

The small sending window can be hidden while the files go on. It comes back if one of them fails, and "Try again" sends only those.

The window asks for at least 760 by 640, but a tiling window manager can make it any size. Words then wrap inside their place or end in an ellipsis, and are never drawn over what's beside them. When there's no room side by side, a switch and "Clear" go under a screen's title, a card's buttons go under its words, and the colours go under "Colour". The Connect page and the panel in a window of its own scroll when they're lower than what they hold. A window narrower than about 600 still isn't usable, because the drawer on the side keeps its width.

## The remote

The phone is the computer's trackpad and keyboard, turns its slides, and presses its media keys.

**On the phone.** The Remote tab has three modes, the third only with a computer that has media keys. Trackpad: one finger moves the pointer, a tap clicks, two fingers scroll, a tap with two fingers is a right click, and "Click" held while moving drags. Slides: "Next" and "Back", and the phone's volume keys do the same. Media: see below. The remote is only open while that screen is in front: leaving the tab or the app, the screen going off and the phone locking all end it.

**Slides** (`remote/SlidesScreen.kt`). The time on top begins with the first slide that's turned, and "Start over" goes back to waiting for one. "Hold to point" is a round control beside "Back": while it's held, turning the phone moves the computer's pointer, and a bright spot is around it there. It uses the phone's gyroscope, only while it's held, which needs no permission. It is only there on a phone with a gyroscope and with a computer that draws the spot. A screen reader can't hold, so for it one tap begins and another ends. On Trackpad the switch "Pointer spot" turns the same spot on for a finger.

**Media** (`remote/MediaScreen.kt`). Tiles for "Play or pause", "Previous", "Next" and "Mute", and the computer's volume as a bar that stands where the volume stands. A tap on the bar sets it there, a drag follows the finger, and the phone's volume keys move it in steps of 5. "Play or pause" doesn't know what's playing and doesn't claim to. A computer that doesn't say its volume has no bar. Then "Mute" presses its mute key without showing how it stands, and the phone's volume keys press its louder and quieter keys.

**Two settings for the remote** are in the phone's Settings under "For the remote". "Natural scrolling": on, two fingers up move the page up, as on the phone, and off, the way a mouse wheel does. "Pointer speed": Slow, Medium or Fast. Both belong to the phone, not to one computer, and are applied before anything is sent.

**On a Mac** the media keys are pressed the way the keyboard's own are, and the volume is read and set through the system's audio interface, for whatever the sound comes out of right now. An output without a volume of its own, like a screen over HDMI, says nothing, and then the phone has no bar. The spot is a ring around the pointer in a small window of its own that lets every click through. If macOS doesn't confirm that, the window closes and the phone is told that this computer draws no spot. While the spot is on, the Remote screen says "In use, with the pointer spot". Media keys, the volume and the spot all end with the remote. A Windows computer presses the media keys, and has no volume bar and no spot. More in [desktop.md](desktop.md#media-keys-the-volume-and-the-spot).

**The computer has to say yes.** Until it has, the phone shows "(name) hasn't said yes to this yet" and "Ask (name)". Tapping that makes the computer ask its person, "Let (phone) move the pointer, click and type here?", in the bubble under the menu bar icon or in the big window, with "No thanks" and "Allow". The answer comes back to the phone, and a yes opens the pad. After a no the computer goes on saying no by itself for a while, and says for how many seconds: "Ask again" on the phone is off that long. If the remote is allowed on the computer meanwhile, the pad opens without a question.

**On the computer** the remote has a screen of its own, "Remote", with a row in the sidebar. It holds the switch "Let (phone) control this computer", which is also in Settings, the line that says how macOS stands to it, and a drawing of this computer's screen whose pointer follows the real one while the phone moves it. The switch is on for a phone that was just paired, and what someone chose for a phone is remembered for it.

**Typing.** Under "Click" and "Right click" the trackpad has "Keyboard", which brings up the phone's own keyboard. What's typed appears wherever the computer is typing, as it's typed, corrections included: the phone keeps the line it sent and sends the difference, as Backspaces and new text. Enter and Backspace work, and there's no way to press Cmd, Ctrl or a shortcut. The line shows above the phone's keyboard and is emptied on Enter, on a click and when the keyboard closes. The button is only there when the computer says it can type, which a Mac and a Windows computer do.

**macOS has to allow it too.** Moving the pointer needs the Accessibility permission. The switch shows what the person chose, and the line under it says what macOS allows: "Allowed", or "Not allowed on this Mac yet" with "Continue", which makes macOS show its question. macOS asks only once, so after that the button is "Open settings", which opens that page. When someone says "Allow" to the phone's question and the permission is missing, the big window opens on Remote. The phone hears its yes the moment macOS allows it.

**Stopping it.** On the computer: Esc twice within a second on its own keyboard, "Stop the remote" in the menu bar icon's menu, or the switch. Each of those switches it off, and the phone has to ask again. It also ends, without being switched off, when the screen locks or sleeps, the phone leaves, or the app quits. Everything that was held is let go of.

**What it can and can't do.** The phone can send pointer movement, the two mouse buttons, scrolling, "next" and "back", text with Enter and Backspace, six media keys (play or pause, next, previous, louder, quieter, mute), a volume level, mute, and the spot on or off. There is no way to press Cmd, Ctrl or a shortcut. But a pointer can do whatever a mouse can: press buttons, and paste what's on the clipboard. So while the phone is in control, text or a picture copied on the phone is only listed on the computer and not put on its clipboard, and a file or a web address the phone offers waits until the remote is over.

**Limits.** On Linux the remote is switched on and has never run on a Linux computer. Under its switch a line says who has to allow it: "Nothing to allow on this desktop" on X11, Sway and Hyprland, and "Your desktop asks you the first time" on GNOME and KDE under Wayland. Under Wayland no program can see Esc, so there the remote is stopped with its switch in SyncBridge. On Windows there is nothing to allow, and the remote can't reach a window that runs as administrator or the sign-in screen. The macOS app is signed without a certificate, so macOS remembers the Accessibility permission for one exact build only.

## Running in the background

**On the computer, under its icon.** A click on the icon in the menu bar opens a panel, and once SyncBridge is set up the panel is enough to use the whole app: the window never has to be opened again.

- **Before the first start is done.** Where SyncBridge never ran, the panel shows none of its parts. It says "Set up SyncBridge first" with one sentence and the button "Open SyncBridge", which opens the window on its first start. "Settings" and "Quit" are under it as always. Once "Done" was pressed in the window, the panel shows the code.

- **With a phone.** The phone is on top with "Ring my phone" and "Disconnect". "Disconnect" asks first, in the panel, and "Stay connected" is the main answer. The phone is one line: "Ring my phone" is a round button with a bell, and "Disconnect" a small button with its word. Under it is a row of four icons (Files, Clipboard, Alerts, Remote), whose names show when the pointer rests on them, and the chosen part, with its name once on its first line. The panel is as tall as what the part holds, and under a menu bar never taller than the screen has room for. Each part is its screen's whole list, scrolling inside the part once it's taller than 240, with what a row can do in the window: stopping a file, "Try again", "Show", "Clear", pictures and "Send as a file" on the clipboard, closing a notification, the switches. Files can be dropped onto the panel.
- **While the phone is away.** The row and the part are greyed and take no clicks and no keys, and a cover says "(phone) is away" and "Nothing is kept for later", with "Try again". "Disconnect", "Open SyncBridge", "Settings" and "Quit" still work. The cover lifts by itself when the phone is back. When the link itself can't start, the cover says why.
- **Without a phone.** The panel shows the code, "Copy link", the line that says how a phone connects by itself, and then the number to compare, as the Connect screen does. Neither answer about the number has the keyboard by itself.
- **Settings.** "Settings" at the bottom opens the settings inside the panel, with the theme and its colours, the permission lines, "Check for updates" and "What you can do". For someone who had SyncBridge before there was a first start, what isn't allowed yet comes up in the panel too, once.

A question from the phone sits above the row, and right after what's shown changes nothing in the panel takes a press for a moment, so a click that was on its way can't answer. A right-click on the icon shows the plain menu. Started with the computer, no window opens; a hint from the icon says once that it's there. On Linux a tray icon can only show a plain menu, so there the menu has ticks and a submenu, and "Open the panel" opens the panel as a small window. On Windows the panel opens upwards from the icon beside the clock.

**On the computer.** Closing the window keeps SyncBridge running, as long as there is an icon in the menu bar or the system tray to bring it back. The link stays up without a window, and files keep arriving. On a Mac the app is in the Dock while its big window is open, and only in the menu bar once that is closed. Quitting with the keyboard needs two presses within 2 seconds while the window is open. "Start with this Mac" (or "the computer") starts SyncBridge at login without a window. More in [desktop.md](desktop.md#running-in-the-background).

**On the phone.** With "Connect by itself" on, a foreground service keeps the app alive with one quiet notification that says how things stand. It starts again after the phone restarts or the app is updated. When the network changes, the phone calls the computer again. With "Only while SyncBridge is open", nothing runs once the app is closed. The Permissions page in Settings lists what a phone needs so the service is not stopped. More in [android.md](android.md#the-foreground-service).

Closing the app, also by swiping it away, keeps it connected. Stopping it on purpose, with "Force stop" or from the list of apps running in the background, keeps it stopped until someone opens it. While the computer is out of range the notification changes once, to "Away", and when it was swiped away it isn't shown again until the app was open.

## Permissions

Each app asks for what it needs itself, on a page called Permissions. Every line says in one sentence what it's for, shows whether it's allowed, and has one button that asks or opens the exact settings page. Nothing on either page asks by itself.

**On the phone** (`settings/PermissionsPage.kt`). In Settings, "Permissions" says how many are allowed. The lines, in groups: the local network (Android 17 and later); connecting by itself, running in the background, notifications, the battery exemption and the phone maker's "start by itself" page; reading notifications; the camera; and, as nice to have, "Questions over your home screen" and "Usage access", which together let a question open in its sheet over the home screen. A line is only there on a phone that has the thing. "Start by itself" can't be checked, so it says "Opened on (date)" and never "Allowed". When Android no longer asks, because it was refused twice, the button says "Open settings".

The last line is "Screenshots folder". It isn't one of Android's permissions, and it isn't in the count. "Choose folder" first says where to go ("Pictures", "Screenshots", "Use this folder", and that on some phones it is inside DCIM), and then Android's own file picker opens. The app keeps the right to read that one folder, also after a restart. Chosen, the line says "Chosen: (name)" with "Change folder" and "Remove", which gives the folder back. If the folder was renamed or deleted, it says "The folder isn't there any more" with "Choose again". See [Files and folders](#files-and-folders).

Ringing needs no line: `VIBRATE` is granted at install, and the switch for it is in Settings.

On a phone that never had SyncBridge, everything is asked for before the phone looks for a computer, in the first start (`first/`): a welcome, then up to five steps named for what they're for, each with its lines, a drawing that shows once what the step is for, and "Not now" as a way on that asks nothing. A step whose things are all allowed is left out. Then "All set" shows what is on from the start, each with its switch. After pairing no page comes. Someone who had SyncBridge and a computer before the first start existed sees one page once after updating, with only what the phone doesn't allow yet, and "Done". While something that is switched on isn't allowed, Home has a card that names the most important one with its button, and "And 2 more" leads to the page. More in [android.md](android.md#the-permissions-page).

**On the computer**, on a Mac. In Settings, "Permissions" says how many of four are allowed: the local network, notifications, controlling this computer (Accessibility), and the Share menu. Where SyncBridge never ran, the same lines come first, before the code to scan, on one page with "Start with this Mac" as a switch that's on and "Done", in the window. The panel under the icon doesn't show that page: until it's done, it says so and opens the window. The computer doesn't use the network before "Continue" on its Local network line or "Done". The page stays until "Done", also when a phone is paired meanwhile. Where SyncBridge ran before, only what is known not to be allowed comes up, once, and nothing when all is well. "Start with this Mac" is also a switch of its own in Settings. On Windows the page has two lines, the local network and notifications, because Windows asks about less. On Linux it has one, "Local network", which there is about the firewall: a firewall on Linux asks nobody, so SyncBridge looks whether firewalld or ufw is on, and "Continue" asks it to let SyncBridge through, with the desktop's own password window. The line says "Allowed" where no firewall is on or SyncBridge is let through, "Not allowed yet. Your phone can't reach this computer" with "Try again" after the window was closed without a yes, and where the desktop has no password window it shows the one command to run, with "Copy". While a firewall is known to keep the phone out, the page with the code says so and its button opens Permissions. More in [desktop.md](desktop.md#permissions).

## Checking for updates

Settings in each app has "Check for updates", beside the version. It asks GitHub which release of SyncBridge is the newest, only when it is pressed and never by itself: not when the app starts, not on a timer, not when Settings opens. It is the one place where SyncBridge reaches beyond the local network. Nothing is downloaded and nothing is installed. When a newer release is out, a button opens its page on GitHub in the browser.

**On the phone** (`settings/Updates.kt`). The request says which version of SyncBridge asks and nothing else about the phone. Nothing is kept and nothing is downloaded. The line then says "This is the newest version", or "Version (number) is out" with "Open", which opens that release's page on GitHub in the browser. Without an answer it says why, "There's no internet" or "GitHub didn't answer", with "Try again". It waits 10 seconds at most, follows no redirect, and reads at most 300 KB of answer.

**On the computer** (`updates.rs`). The system's own `curl` asks, with a fixed list of arguments: HTTPS only, no redirect, 10 seconds at most, and at most 1 MB of answer. The request says which version of SyncBridge asks and nothing about the computer or the person. The page that "Open" leads to is put together from the version GitHub named, not taken from the answer. What was found stays until Settings is left.

## Not built

- Sending a folder from the phone.
- The Quick Settings tile on the phone.
- Answering notifications from the computer.
- Closing a notification in the Mac's Notification Centre so that it closes on the phone.
- A line that fills up while a picture goes across the clipboard.
- On the computer, "What you can do" doesn't list pictures, web addresses, ringing, closing a notification or the media keys.
- The volume and the pointer spot on Windows.
- iPhone, transfers over the internet, linking without Wi-Fi, screen mirroring, calls and SMS. These are not planned.
