# SyncBridge for Android

What SyncBridge is for: [GOAL.md](../GOAL.md). The pictures are in `images/`, drawn by `build.py` and `states.py`. `motion.py` makes the clip.

## The default layout (being tweaked)

On 2026-12-25 the connected part of the app was rebuilt plainer, as a default to tweak from. `default.py` draws it as pictures in `default.html`. What's written further down about Home, the pill and the two halves of Files describes the layout before this one, which is no longer in the code.

- **One bar at the bottom,** always there and always the same: Home, Files, Clipboard, Alerts and Remote. `Shell.kt` holds it. `Stage.kt` is now only for connecting
- **Home** (`home/HomeTab.kt`) is a page about the computer, in the manner of fastfetch, and nothing else: no rows for sending. The header is the one big shape, with the slanted edge: violet while the computer is there, grey when it's away. It's as tall as what's in it, so a long name or large text can't run out of the colour, and the page slides away under its edge. A header taller than 60% of the page scrolls away with it
- **"Disconnect" is an outlined button in the header, in both states,** with an icon and its word, 48 dp high, on a line of its own under the state. Nothing else that can be touched is near it. One tap only asks, and an answer in the first 0.6 seconds doesn't count
- **Below the header** are the facts in two columns, with thin bars for memory, disk and battery, and the app's colours in a row at the end. The names of the facts are quiet, not violet: they can't be pressed. While the computer is away "Try again" and "Nothing is kept for later" stand above them, and the facts are what was known when it was last here
- **What the computer says about itself is `Bridge.facts`.** The computer sends its system, model, chip, memory, disk, battery and uptime over the link when the phone arrives and every minute after (`EngineEvent.Details`), and `EngineBridge` turns that into the lines, with a bar for memory, disk and battery. How fast the last file went is measured on the phone. The Wi‑Fi and address lines only exist for the pretend computer in the debug app.
- **Files** (`files/FilesList.kt`) is one screen with no halves and no labels. On top the slot, where a file from the computer comes out like paper from a printer as it arrives. In the middle everything that moved, newest first, with an arrow for the direction. At the bottom three papers tucked behind "Send files": flick one up, or tap the button. They lie over the list and are never clipped. The list runs on under them and has room at its end, so its last row comes fully clear. There are no labels at the slot or at the papers. What the computer sends is in a speech bubble under the slot, in the darker shade that belongs to the computer: the name on up to three lines, with "No thanks" and "Take it" below it, and then the progress with a cross to stop it. A very long name loses its middle, never its ending, because that says what kind of file it is. Once the file is here the bubble goes and the file joins the list. The app goes to Files when something is offered
- **A file from the computer opens with a tap on its row** (`files/Open.kt`), in whatever app shows its kind. That app may read this one file and nothing else. Nothing ever opens by itself, and a file that installs something, an app or a certificate, has no "Open": its name is checked for the row, and its name and kind again after the tap. A folder opens Download/SyncBridge in the phone's own app for files. When it doesn't work the row says why: nothing opens this kind, it isn't on the phone any more, or nothing shows folders
- **An empty Files has a drawing and no sentence** (`files/NothingYet.kt`): the slot, and the broken outline of a paper that hasn't come out of it, as the laptop has a broken outline before it's found
- **Until a file was sent from here,** the front paper lifts once by itself, 0.4 seconds after Files opens, three times at most, and the first time a paper peeks out of the slot after it (`files/Nudge.kt`). With "Remove animations" on, nothing does
- **"Take files without asking"** in Settings skips the question for files from this computer. It's off at first, and for every new computer, because the yes was given to one computer. A file can still be stopped with the cross. With the app closed, a notification says what was saved
- **Clipboard** is one list of cards for both devices. Darker cards are from the computer and have a copy icon. Lighter ones are from this phone and have a send icon. When a computer's text is one web address and nothing else, "Open" stands beside copy. `clipboard/WebAddress.kt` decides, and says no to anything that could mislead: other schemes, a name before the host, hidden marks, letters outside plain ASCII, very long hosts. What this phone holds and hasn't sent is the top card. Sync and Clear are two icons in the top row. Empty, it shows the two devices with a note between them, "Copy on one, paste on the other", and why the phone only sends by itself while it's in front
- **Clipboard sync** is on by default. With it on, what the computer copies lands on this phone's clipboard by itself, and what this phone copies goes up whenever the app is in front, because Android lets nobody read the clipboard otherwise (`SendWhatWasCopied`). What a password manager marked as private isn't sent by itself, and neither is old text, which would take the place of something newer on the computer: the phone remembers up to when everything copied is dealt with (`copiedUpTo`). With sync on there's no notification about copied text
- **Copied text is forgotten after 3 hours,** and all of it when the app closes. It's never written to the phone's storage. The desktop app still keeps its list until it quits
- **Settings** has a "Look" choice: system, light or dark. It's remembered with the other settings
- **Sending from outside the app** has its own small screen, `share/SendActivity.kt`. "Share" in another app, and "Send to Mac" over selected text, lead there: what was handed over goes to the computer, a small sheet over the other app shows it on its way, and it closes by itself. The main app doesn't open
- **"Send to Mac" over selected text** is two entries in the manifest, because Android only takes such names from there. The bridge turns on "Send to Mac" or "Send to computer", whichever fits the paired computer. Selected text goes straight up and never touches this phone's clipboard
- **A question with big buttons** is `link/OfferActivity.kt`, the same kind of small sheet, for a file and for the computer's question about alerts. It opens when the notification is tapped. **While the home screen is showing it opens by itself, instead of the notification.** With another app in front, with the screen off or locked, or when the app can't tell, it's the notification: a sheet over what someone is doing would be in the way. `link/HomeScreen.kt` decides, for every question that has a sheet, and `LinkService` asks it once for each. It takes two things from Android: showing over other apps, to open anything while closed, and Usage access, to see what happened to the home screen last. It's in front only if that's that it came to the front, with nothing pausing it since. So an app in another profile counts too, though Android never names it. It's forgotten right after. A phone where nobody has chosen a home screen gets the notification. If Android keeps the sheet away, the notification comes after 1.5 seconds. Tapped away, the question goes into the notification and stays there
- **While the computer is away,** Files and Clipboard say so with the same grey card, `AwayNote` in `ui/Rows.kt`: "(name) is away", "Nothing is kept for later" and "Try again". In Files it takes the place of the papers. The send icons in Clipboard fade to `OFF`, which still leaves them 3:1, and are marked as disabled for a screen reader
- **"Permissions"** is a page in Settings (`settings/PermissionsPage.kt`) with everything the phone may have to allow, in groups by what it's for. Each line has one sentence of why, how it stands as an icon and a word, and one button that asks or opens the exact page. Nothing asks by itself: every question follows a tap. When something turns to "Allowed", the check comes with one light tick in the hand
- **What each line says is decided in `settings/Needs.kt`,** without Android, so a test can go through it. `settings/Permissions.kt` looks at the phone, again each time the app comes to the front, and does what the buttons say. The page, its count in Settings, the page after pairing and Home's card all read the same one
- **Refused twice, Android never asks again,** and doesn't say so either. The app works it out from whether an explanation is due before and after the question, and the button then says "Open settings". If Android said no without showing anything, the page opens at once, so the tap wasn't for nothing
- **"Start by itself" can't be checked,** so it says "Opened on (date)" after a visit and never "Allowed", and it isn't in the count. It's only there on phones whose maker is known to have such a page, because Android doesn't let an app look for it without a line in the manifest. "Run in the background" is only there while someone has set the phone to stop the app
- **After "Connect by itself?"** the same page comes once, with only what the answer and alerts need, "You'll find this in Settings" and "Done". It's remembered until "Done". A file that's offered meanwhile asks on top of it
- **Home's card** says what stands in the way of something that's switched on, the most important first, with its name, its sentence and its button, and "And 2 more" leads to Permissions. The one about notifications names itself: "Files from (name) can't ask while SyncBridge is closed". It leaves out the camera and the two lines for a question that opens by itself: nothing that's switched on waits for those
- **The computer can ask for this phone's alerts.** "Show this phone's alerts on (name)?" comes in the sheet of a file's question: over the app while it's open, and otherwise as a notification, or by itself over the home screen. It only comes up when they're off here or Android doesn't allow it yet. "No thanks" switches them off. "Allow" switches alerts on and leads straight to Android's page if that's still needed, and the computer only hears yes once both are true. A yes to any question that comes unasked, this one or a file's, only counts after a second in sight (`rememberInSight`), counted anew each time its screen comes back or something of ours lay over it: the ring, another sheet, "Disconnect (name)?". Whatever lies over the rest says so with `CoversTheRest`. On a notification the second counts from when it was posted. The button looks as always meanwhile, like the ones under the pairing number. "Allow" on the notification needs the phone unlocked. A question that was taken away is never answered, whatever is allowed later. `link/Questions.kt` decides both questions, this one and the remote's, and disconnecting, another computer or a stopped connection drops them
- **What was chosen for a computer stays with it** (`link/Choices.kt`): "Connect by itself", "Take files without asking", alerts, "Only while this phone is locked", the apps that keep quiet, and clipboard sync. It's kept under the fingerprint that pairing proved, never a name, and comes back when that computer is paired again, also after "Disconnect". Any other computer starts with alerts on, "Only while this phone is locked", and nothing else allowed. Apps that were told to keep quiet stay quiet for it, and a clipboard that wasn't synced isn't. Five computers are kept, the last ones, and nothing but the choices. They stay out of Android's backups, like all settings
- **"Yes, they match" shows at once that it was taken.** The number and "No" stay, the button gets a check and can't be pressed again, three dots light up in turn, and the words become "Waiting for (name)" and "Tap "Yes, they match" there too". The engine only says when both have answered, so that can also be for a blink
- **No other app can draw over a control that allows something** (`InPlainSight` in `ui/InPlainSight.kt`): the pairing number, a link's question, a file's question, the question about alerts, Alerts with its apps, Settings and Permissions. Put it beside every new control of that kind. The other screens leave such windows alone, because people also use them to dim their screen or to reach buttons
- **One line under a file, once ever each** (`files/Hints.kt`): after the first one sent from the app, after the first that had to be answered, and after the first that waited in a notification. The last two lead to the switch and to Android's page. One at a time: it stays until Files is left, and the next can only come after that
- **The helper is the foreground service from "In the background".** It runs while "Connect by itself" is on, starts again after a restart or an update, and with sync on puts what the computer copies straight onto this phone's clipboard. It can't read this phone's clipboard: Android allows that only to the app in front. Play Store restricts asking for the battery exemption, so that needs a second look before publishing there
- **The pictures these were built from** are `round4.html` (Files and Clipboard), `round6.html` (Home), `round7.html` (the bubble and taking files without asking), `round9.html` (sending from outside, keeping it running) and `round10.html` (the big-button question, and the desktop's bubble, Finder entry and Dock switch). `round11.html` is the round after a review: Home, the offer, opening files, away, the dark cards, the question for a link, and the screen for an engine that can't start. `round8.html` is the quick settings tile, which is set aside, drawn by the `round*.py` scripts next to `default.py`. Each change to the look gets a picture and a yes before the app changes
- **"Send what I copied"** is a button on the quiet notification, there while the computer is. It opens the small send sheet, which reads the clipboard once its window has the focus, because Android allows it only then. That's an activity of its own, `share/SendCopiedActivity.kt`, and not exported: starting it sends the clipboard without asking, and `SendActivity` is open to every app. The phone has to be unlocked first. What was marked private is sent, but shows as "Something private" in the sheet and in the Clipboard list. Nothing copied, something that isn't text, and what came from the computer each have a sentence
- **Pictures on the clipboard** (`clipboard/Pictures.kt`, `PhonePicture.kt`): one that this phone copied is a card like a text, and goes up like one. The decoder asks once it knows how large it is, before it opens it, and one of more than 25 million points, or 30,000 on a side, isn't opened: an interlaced one is unpacked whole, up to 200 MB at that limit. It's decoded beside the main thread, small, for the preview. Only the newest is kept. More than 5 MB, or a computer that doesn't take pictures, gets "Send as a file". How far one is isn't known, so its card says "Sending", and ends with a reason when the computer leaves, says no, or says nothing for two minutes
- **A picture from the computer** gets the same check before it's opened (`clipboard/PictureShelf.kt`). With sync on it lands on this phone's clipboard, else the copy icon puts it there. Android's clipboard holds an address and not the picture, so it's written into one folder of the app's cache that a `FileProvider` can lend from, alone and under a name made here. An app that pastes may read that one address until something else is copied. It's deleted when a newer one arrives, when the list is cleared, and with the computer
- **A web address from the computer** (`link/WebQuestion.kt`, `OpenQuestion.kt`) is asked about like a file: in the app, as a notification, or over the home screen. The host and the address are whole and as they came. Plain http, a device on this network and this phone itself are named in words. "Open" on the notification is only there for an ordinary address with a host of at most 20 letters, on a screen of the usual width with text no larger than usual, because Android cuts long titles off. It opens in the browser, found with an address no other app can claim. A yes names the question it was given for
- **"Open on my computer"** is a second way to share, on only while the computer opens links (`share/OpenSheet.kt`). It says "Close" and not "Stop", because the engine can't take the question back
- **"Ring my phone"** (`link/Ringing.kt`, `ring/RingScreen.kt`) rings like a call: the phone's ringtone, as loud as calls are, only vibrating on vibrate, and nothing on silent or in Do Not Disturb. No volume is changed. The screen or the notification comes all the same, and says why there's nothing to hear. It has a minute of its own, and stops when the connection goes. The whole screen comes up by the same rule as a question, else a notification with "Stop". If nobody stopped it, one quiet notification says why it rang
- **"Let (name) ring this phone"** stands in Settings under "Take files without asking", because both are choices about that computer. It's on from the start and kept in `Choices`. Off, the computer doesn't offer it
- **What comes from the computer has three channels** in Android's settings: files, "Questions from your computer" and "Ringing". All three come up over the screen, because someone waits. Questions sound as files do. "Ringing" has no sound of its own. Both new ones start no louder than the files' channel was set, where they were before
- **A screenshot that was just taken** is offered in a notification (`shots/`), once someone has chosen their Screenshots folder in Android's own picker. That's the last line on the Permissions page, with "Change folder" and "Remove", which gives the folder back. The app keeps the right to read that one folder, across restarts, and needs no photos permission. Any folder is taken, but only screenshots are offered: pictures in a folder called Screenshots, the chosen one or one right inside it, or whose name begins with "Screenshot"
- **How it notices one:** Android's file provider tells while a list of the folder is open, and its collection of pictures tells every app that something changed, not what. Either makes it list the chosen folder again. Nothing is asked over and over, and there are at least 4 seconds between two looks, whatever the phone says meanwhile. It only watches while the computer is there, and offers what's less than 10 seconds old, once. A tap sends it as a file, in the small sheet. The tap counts after a second, as everywhere. Another app can't name a file in that folder and have it sent, by sharing or on the clipboard: an address that leads through a chosen folder is never taken from outside (`share/Lent.kt`)
- **Closing a notification on the computer** closes it here too, only if this phone had sent it to that computer
- **Alerts** (`alerts/AlertsScreen.kt`) asks "Who gets to ring on (name)?". They're on from the start for a new computer, but nothing leaves until Android lets the app read notifications. Until then the switch is on and what's under it says why that's needed, with "Allow". No page of Android's opens before that was on the screen. Off, it teaches: the phone, the computer and a notification that goes across once, and the switch. On, a line under the switch proves that it works, "The last one went at 14:02, from Messages", and "Apps" leads to a page of its own
- **The page with the apps** (`alerts/AppsScreen.kt`) has a search on top that filters with every letter, without minding capitals or accents, and one switch for each app. The list (`alerts/PhoneApps.kt`) is read once, beside the main thread, when the app opens, and kept while it runs. Each icon is drawn once, at the size it's shown at. Until it's in, its place holds the first letter
- **Every feature** has the computer small at the top (`ComputerChip` in `ui/Rows.kt`), with its state in words and the way to Settings (`settings/SettingsPage.kt`)
- **Remote** (`remote/RemoteScreen.kt`) is the phone as the computer's trackpad, or as a clicker for slides. They share one tab, because six tabs don't fit. It's open for exactly as long as the tab shows and the app is in front, and nothing is sent before the computer said yes. What fingers become is decided in `remote/Pad.kt`, without Android, so a test can drive it
- **The trackpad:** one finger moves the pointer, a tap clicks, two fingers scroll, and a tap with two is a right click. "Click" and "Right click" are down for as long as a finger is on them, so holding "Click" while moving drags. Everything that goes down passes `Hand`, which lets go of it on every way out
- **The pointer's speed** follows the finger's: .8 points for each dp below 40 dp a second, so one point can be hit, then evenly more, up to 6 at 1500 dp a second, so that a quick swipe or two cross a laptop's screen
- **The keyboard** is a button under "Click" and "Right click", only there when the computer says it can type (`takesText`). Slides doesn't have it: that's for standing in front of people with one big button. While the phone's keyboard is up, the pad stays above it, and Trackpad and Slides make way
- **What's typed goes as it's typed** (`remote/Typing.kt`). A keyboard corrects and replaces whole words, so there's one field, and after each change the computer gets the difference: Backspaces, then text. One Backspace is one letter as a person counts, also for an emoji. What doesn't go isn't counted, and the field goes back to what did
- **The line being typed shows right above the keyboard** (`remote/Keyboard.kt`), because that's where a wrongly heard word is noticed. It can't be touched, so nothing in it can be selected or copied. It's empty again after Enter, after a click, and when the keyboard closes. After a click the computer may be typing somewhere else, and a correction would erase something there. Backspace in the empty line goes through, for what was on the computer before
- **The keyboard is asked not to learn from it,** nothing is offered to a password manager, and it doesn't begin with a capital, because where it ends up isn't known. Nothing typed is saved, logged or put on the clipboard
- **Slides** (`remote/SlidesScreen.kt`): Next, Back, and the volume keys, up for Next. The keys only do that while Slides is open and in front, and the phone's screen stays on then. The time on top begins with the first slide that's turned, and "Start over" goes back to waiting for one
- **"Hold to point"** is the one round thing there. While it's held, the gyroscope's readings move the computer's pointer (`remote/Pointing.kt`) and the bright spot is around it. Gravity says where up is, so sideways is sideways however the phone is held. The slower it turns, the more a trembling hand is evened out, and what's then slower than 1.7 degrees a second doesn't move it. The sensor runs only while it's held, 50 times a second, which needs no permission. It's only there with a gyroscope and a computer that draws the spot. "Pointer spot" on Trackpad is the other way, for a finger
- **Media** (`remote/MediaScreen.kt`) is a third mode, only there when the computer has media keys. "Play or pause" doesn't know what's playing and doesn't claim to. The volume bar stands where the computer's volume stands: a tap sets it, a drag follows the finger, and the phone's volume keys go in steps of 5. While a finger is on it the computer's own word doesn't move it, and for a second after. A computer that doesn't say its volume has no bar, and then the keys press its keys
- **"Natural scrolling" and "Pointer speed"** in Settings belong to the phone, not to one computer, and are applied before anything is sent
- **Allowing the remote is asked, not looked for.** Until the computer said yes, the tab says "(name) hasn't said yes to this yet" with "Ask (name)". One tap puts one question on the computer, and nothing asks by itself. "Asked. Look at (name)" stays until the answer comes, also when someone leaves the tab and comes back. A yes opens the remote, but only while its screen shows. After a no, no answer, or a stop on the computer, it takes another tap. After a no, and after many questions, the computer says no by itself for a while. The engine says how many seconds, and the button is off that long, with "You can ask again in a moment". If it's allowed on the computer meanwhile, the pad opens without a question. A no is forgotten while the computer is away
- **When there's nothing to control,** the reason stands where the controls were. The computer usually answers within a moment, so words stay until then, the pad only comes once it works, and a wait is only mentioned after a second
- **While something is held,** the screen says so every half second (`Hand.keepHolding`). If the app is stuck, it stops saying so, and the engine lets go on the computer after a second and a half
- **The older screens are gone** from the code: the Home, Settings and feature scenes in `Stage.kt`, `files/FilesScreen.kt`, `files/Papers.kt`, `home/HomeScreen.kt` and `settings/SettingsScreen.kt`. What other screens still used is in `files/FileParts.kt` and `ui/Parts.kt`

## Main decisions
- **One shared engine.** The phone runs the same Rust `core` as the desktop, so pairing and security exist only once. Kotlin does the screens and anything Android-specific. UniFFI generates the bridge between them.
- **One lasting connection.** Today every file opens a new connection, and "connected" only means "paired". A new `Link` stays open, carries files both ways, and knows whether the other device is really there. Clipboard, alerts and trackpad will use it later.
- **Both sides call.** The phone calls when it joins a network. The computer calls when it starts or wakes. If both succeed, the phone's call is kept.
- **Finding a device that moved:** try the last address, then ask the network. The question carries a one-time value that only the paired device recognises, so it gives away no name. The saved fingerprint is always checked.
- **Open source parts only:** CameraX with ZXing for scanning, not Google's ML Kit, so F-Droid stays possible.
- **Features appear when they work.** Version one shows Files only, with no empty tabs.

## UX: how it works
**Your computer is the home of the app.** Everything starts from it and returns to it.

### Moving around
```
Connect ──> Home (large laptop) ──> a feature
                 ^                      │
                 └── tap the pill, or go back
```
- **Home:** the laptop in the middle, its name and state below. The features sit in a row near the thumb, all the same size. The row has to look right with one, three or five of them
- **Opening a feature:** the laptop shrinks into the pill at the top left, and the row settles into the bottom tabs. Going back plays it in reverse
- **Between features:** the bottom tabs switch directly, without going through Home
- **The settings button on Home,** or tapping the laptop: Settings, with auto-connect at the top and Disconnect at the bottom
- **Saving taps:** offers can be answered on Home. Notifications and the share menu skip Home completely

### First time
1. The app opens on Connect and explains local network access in one sentence, then Android asks
2. The nearest computer appears. Tap Connect and compare the number, or scan the code
3. Both devices join on screen, then "Connect by itself from now on?"
4. Permissions, once, with what that answer and alerts need, then Home

There are no welcome pages and no account.

### Every state has a screen
| State | What you see | What you can do |
|---|---|---|
| Looking | Rings spreading, an outlined laptop | Scan the code |
| Nothing found | "Open SyncBridge on your computer" | Scan, or check the Wi-Fi |
| Camera refused | What stopped working, and why | Open Android's settings, or look nearby |
| Nearby devices refused | Nothing can connect without it, not even by scanning | Open Android's settings |
| Connected | Laptop lit in violet | Everything |
| Reconnecting | Laptop dims, one ring moves | Wait. Shown only after 2 seconds, so short drops don't flicker |
| Away | Laptop unlit, "Manish's Mac is away" | Try again, Settings, Disconnect. **Sending is off** |
| File offered | It slides out of the slot, on Home and in Files | Take it, No thanks |
| Transfer broken off | The item stays, with the reason | Try again, once your computer is back |

Nothing is queued while away: the send area turns grey and says why. A file picked just before the computer left fails clearly instead of waiting.

### One computer nearby, or several
- **One** is the usual case, so it gets the whole screen: large, in the middle of the signal, with Connect under it
- **Several** are a plain list under a small signal. Tapping one asks it to connect. A carousel was tried and dropped: it hid the others off screen

### Home
- This phone stands in front of its computer, and dots travel between them while they're connected
- The state is plain words under the name. The lit screen already says "connected", so there's no status dot
- "Disconnect" is always visible, and asks first. Settings has its own button at the top right
- "Latest" lists the last files of this session. It only ever shows real ones

### Icons
All small icons come from the Phosphor family, like the drawings, in both apps. Hand-drawn ones looked generic. To add one, take the "regular" weight from phosphoricons.com.

### Send and Receive must explain themselves
Beginners didn't see where to send from, so both apps show the same four signs:
- A label with an arrow on each half: "Send to your Mac" and "From your Mac"
- A real "Choose files" button. Flicking and dropping are shortcuts, not the only way
- Arrowheads that drift the way files travel
- On the desktop only, a dashed frame for dropping. A phone can't be dropped onto, so it has none

### Words
Short, and about your things: "Take it", "Send up to your Mac". Use the computer's real name wherever it fits, and say "computer" when it isn't a Mac. Errors say what happened and what to do next.

## UI: how it looks and feels
### Look
- **Colours:** the desktop palette in `ui/theme/Color.kt`. Violet means live or yours to press. Wallpaper colours stay off, so SyncBridge always looks like itself
- **Light and dark:** every colour is in `ui/theme/Look.kt`, once for light and once for dark, and no screen names one of its own. Dark is set B of DESIGN.md, 5.2. Connect, Home, Files, Clipboard and Alerts follow the phone. Scanning, Trackpad and Slides are always dark, in that same dark (`AlwaysDark`). `LookTest` works out the contrast of each pair again
- **Shape:** the slanted edge appears where things pass between the two devices. It isn't decoration for every screen
- **Type:** Android's own font in four sizes: title 32, heading 24, body 16, small 14, and 12 for the words in the bar

### Motion
Springs that follow the finger and can be interrupted, never fixed clips that must finish.
- **Connecting:** the rings close in on the laptop and it lights up, about 0.9 s like the desktop
- **Laptop to pill:** one drawing that moves and shrinks, about 0.4 s. It never fades out and in
- **QR button to camera:** the circle grows until it fills the screen
- **Sending:** the paper follows your thumb and leaves at the speed you flicked it. Let go too soon and it springs back
- **Receiving:** the paper slides out of the slot as the bytes arrive
- **At rest:** only the rings move, and only while looking. Nothing animates in the background

### Touch
No sounds. Vibration has four meanings, and follows the phone's own setting:

| Moment | Feels like |
|---|---|
| Connected | Two soft taps, the second stronger |
| Paper past the point of no return | One light tick |
| File landed on either side | One firm tap |
| Failed | Two short, dull taps |

### For everyone
- Every gesture also has a button: flick up or tap to pick, swipe between computers or tap one
- TalkBack reads every state, touch targets are at least 48 dp, and text contrast is at least 4.5:1
- Text at twice the size still fits. Screens scroll rather than cut off
- With large text, things that were beside each other go below each other (`isTextLarge`). The words in the bar at the bottom shrink together once they'd be cut off, and the pairing number is always as large as fits on one line
- A switch is one control with its line, read as on or off (`SwitchLine`). When the computer comes or goes, or offers something, a screen reader says so (`Aloud` in `Shell.kt`)
- With Android's "Remove animations" on, movements become short fades. `ui/Motion.kt` is the one place that knows: what moves gets its movement from there, and gets none then. Compose would skip the fades too, so every screen is shown with `show`, which keeps them running

## Order of work

1. Draw every screen (done)
2. The lasting connection, in `core` and the desktop (done)
3. The bridge to Android (done)
4. Connect and Home (done)
5. Files and sharing (done)
6. In the background (done, except the quick settings tile)

The screens only know `link/Bridge.kt`. `link/EngineBridge.kt` is the real one: it passes requests to the engine and turns its events into what the screens show. The debug app has a pretend computer behind the "Try" button in the corner (`app/src/debug/`); the release app doesn't contain it.

Tried on an emulator against a stand-in computer: pairing by code, a file each way, sharing from a cold start, "Take it" on the notification, coming back after a restart, and the computer going away. Not yet tried on a real phone, where battery savers and real Wi-Fi come in.

Phones stay upright for now, because sideways there's no room for the words under the computer.

## The bridge

Kotlin can't call Rust by itself, so `rust/crates/mobile` stands in between:

- `src/lib.rs` has `Engine`, with everything the app may ask for. `src/events.rs` has what it answers
- `build-android.sh` builds it into `libsyncbridge.so` and lets UniFFI write the Kotlin twin of `Engine`. Both land in the Android app, and Git ignores them
- The app needs the JNA library to load it
- Scanning: `connect/Camera.kt` shows the back camera with CameraX and hands each picture's brightness to `connect/CodeReader.kt`, which finds the code with ZXing. Its tests read the desktop's stylised code, also tilted and noisy
- The computer's pairing code is a link, `syncbridge://...`, and the app opens for it. So the phone's own camera app can scan the QR code too
- Any web page or app can open such a link, so `MainActivity` only holds it and asks: "Connect to a computer?", with the address it points at and, if there is one, the computer it would take the place of. Only "Connect" uses it. The other answer, going back or tapping beside the question drops it. The question (`LinkQuestion` in `connect/ConnectScreens.kt`) is a sheet over whatever the app shows, with "Stay connected" as the big answer, or "No thanks" without a computer. A rebuilt screen keeps a link that's still waiting and never asks again about one that was answered, and neither does opening the app from the list of recent apps
- When a code fails or is refused while a computer is paired, that computer stays, and a sheet says so over whatever is showing: "That didn't connect", the reason, "You're still connected to (name)", and "OK" (`StillPaired` in `connect/ConnectScreens.kt`)
- Nothing leaves the network: every code, from a link or from the scanner, passes `localHostOf` in `link/LocalAddress.kt` before the engine sees it (`EngineBridge.useCode`). It lets through a number address on a local network (10, 172.16 to 172.31, 192.168, 169.254, and fe80 and fc00 to fdff) and nothing else. A name is never looked up. A code that's turned down has a sentence of its own: "That code points outside your network, so SyncBridge won't use it."
- A computer can find the phone too, while the app looks, and ask to pair. The number then comes up by itself, over whatever the app shows for connecting, with the name that computer gave itself: "Does (name) show (number)?". The same screen serves a pairing that the phone started. A yes in its first 0.6 seconds doesn't count, because it can come up under a finger that was on its way to something else
- The phone tells its name to whoever asks while it looks. So it only looks while the main screen can be seen (`MainActivity`), and a computer that was asking is turned away when the app leaves the screen. The multicast lock is held while looking or paired, and let go otherwise
- Pairing with another computer switches the alerts off and asks about connecting by itself again, like "Take files without asking": a yes for one computer isn't a yes for another
- Pairing with another computer empties the list of files, as disconnecting does. The engine counts files from 0 again for each pairing, so the old rows would be mistaken for new ones
- Its test pairs, connects and moves a file each way on one computer. It uses the real ports, so close SyncBridge first

## When pairing fails
- The engine says why with a kind (`Problem` in `events.rs`), and the app has its own words for each: the computer said no, it took too long, the code is spent, or it can't be reached
- It gets a screen of its own, `Failed` in `connect/ConnectScreens.kt`, with "Look again" and the scan button. Starting a new try clears it
- A code that opened the app waits for the engine to start. Before, it was dropped

## When the computer disconnects
- `EngineEvent.Forgotten` does what the button here does, and then says so once on the connect screen: "(name) disconnected. Scan its code to connect again." With the app closed, the service stops, and one quiet notification says the same (`EngineBridge.wasLeft`)
- A computer that was paired in that very moment stays: the engine's events are read once more before it's told to forget
- The other way round, nobody confirms that the computer heard it. So the question only says "(name) is told if it's here now"

## When the engine can't start
- `Bridge.cannotStart` is true when the engine's library didn't load or the engine didn't start. The app then shows "SyncBridge couldn't start" instead of looking for ever
- "Try again" starts it once more. When the library itself didn't load, that can't work in the same run, so the app closes and opens anew
- Until `Bridge.isReady`, nothing is shown, so a paired phone never starts with the connecting screen

## The share menu
- "Share" in any app lists SyncBridge as "Send to my computer". `share/Shared.kt` reads what was shared, and `MainActivity` hands it to the bridge
- It opens straight in Files, and going back leads to the app the sharing started in
- Text that isn't a file, like a link from the browser, goes up as copied text and opens in Clipboard
- The app may have only just opened, so a file waits up to 8 seconds for the computer to answer before it gives up. Until the engine has numbered it, it has a number of its own, below zero
- A file isn't on the list before its name is known, unless that takes longer than a second. "Stop" in the sheet stops it all the same (`EngineBridge.stopSendingSince`)
- Without a computer, what was shared is dropped. Nothing is kept for later
- Only `content://` addresses are taken from other apps. A path could point at this app's own files
- What another app shares is only lent while its share sheet is open. "Try again" later says "Share it again from the app it came from", and the file keeps its name
- Why something failed is the engine's own reason, or one of the phone's sentences in `strings.xml`. Android's own error text never reaches the screen
- Files are asked about and opened beside the engine's one thread, so a slow file in the cloud doesn't hold up events, offers and answers. An open file is closed on every way out

## Clipboard
- `clipboard/ClipboardScreen.kt`, like the picture: above the slanted edge the last text copied on the computer with "Copy here", below it what this phone has copied with "Send up"
- Android only lets an app read the clipboard while it's on screen and in front. So the phone's half is read on this screen only, and never in the background. Android shows its own small note the first time each copy is read
- Text marked as private, as password managers do, shows as "Something private". It's still sent if you tap
- With the app closed and "Connect by itself" on, text from the computer arrives as a notification with "Copy here" (`link/CopyHere.kt`). Writing to the clipboard is allowed in the background. It's a quiet one, without a sound
- Clipboard is the second feature, so the row on Home has two buttons and they turn into tabs
- Not yet: pictures, and the quick settings tile for sending without opening the app

## Folders
- A folder from the computer is offered as one thing: "Trip, 3 files, 2.5 MB". `Transfer.files` says how many
- The engine writes it straight into Download/SyncBridge (`Engine.acceptFolder`), because a folder is many files and Android's MediaStore hands out one open file at a time. Apps may write their own files there by path since Android 11
- Afterwards Android is told to look at the folder, so the gallery finds new pictures
- A file or folder bigger than the room that's left is turned down with "No room for it" before the computer is told yes
- A single file is hidden in Download until it's complete. If it can't be opened, or can't be shown at the end, the hidden entry is deleted and the list says it failed. When the app starts it deletes its own hidden, unfinished entries in Download/SyncBridge that an earlier run left behind, and nothing else
- Tried on a real phone (vivo, Android 16) over Wi-Fi: the folders and files inside arrived unchanged, and a second one became "Trip (2)"
- Not yet: sending a folder from the phone

## In the background
- A foreground service of the "connected device" type, `link/LinkService.kt`, keeps the app alive. The connection itself lives in the bridge. The service only watches it
- `SyncBridgeApp` starts it when there's a computer and "Connect by itself" is on, and stops it otherwise. With "Only while SyncBridge is open", nothing runs once the app is closed
- `link/Starter.kt` starts it after the phone restarted or the app was updated. The network watcher in the bridge calls the computer again when the network changes
- **Closing the app keeps it running, stopping it keeps it stopped** (the owner's rule, 2026-12-26). Swiping it out of the recent apps changes nothing. After a force stop, "Stop" in Android's list of active apps, or a phone maker's own list, it stays stopped until it's opened, also after a restart of the phone. `link/Stopped.kt` tells the two apart by what Android wrote down about the last run
- **Two things start a stopped app again, and both are turned away:** Android's restart of the service, and the notification listener. The listener can only let go once it's attached, and the app may only leave some seconds after that, or Android attaches it again. So the process can show up once more, empty, for about 15 seconds
- **Out of range is quiet** (the owner's rule too): short gaps don't change the notification, and one that was swiped away isn't posted again
- `link/Notices.kt`: one quiet notification that says how things stand, and one for each file that's offered while the app isn't on screen, with "Take it" and "No thanks" (`link/Answer.kt`)
- Only a file's question makes itself heard. Copied text and saved files each have a quiet channel of their own (`copied` and `saved`), and files that were saved share one notification that counts them. A channel can't be made quieter once it exists, so the old `clips` channel is deleted when the app starts
- When the app starts, the bridge takes away the questions, copied text and saved-file notices that an earlier run left, because a tap on them could do nothing any more. The quiet notification of the service is never touched
- Notifications are never asked for by themselves. The page after "Yes, every time" has their line, and so has Home while they're off. Without them files still arrive, they just wait in the app
- Keeps the phone awake only while a file is moving, and never longer than an hour
- The engine is asked what happened once a second while no screen is showing, instead of seven times
- Compose only announces changed state while a screen is showing. `SyncBridgeApp.announceChanges` does it without one, so the service can follow the bridge with `snapshotFlow`
- Not yet: the quick settings tile, for sending what's copied without opening the app

## What the phone says about itself

- The computer's sidebar shows the phone's battery. `EngineBridge.tellAboutThisPhone` sends which Android it runs and the battery, when the computer arrives and every minute after. Nothing else about the phone is sent.

## Notifications on the computer

- "Show this phone's alerts" on the Alerts tab sends what arrives on the phone to the computer, which shows it as one of its own notifications. It's off until someone switches it on, and then the phone asks on its own settings page whether SyncBridge may read notifications. The switch only shows as on once both are true.
- `link/AlertListener.kt` is the phone's notification listener. It skips SyncBridge's own notifications, the ones that just sit there (music, downloads, calls in progress), group headers, anything the app marked as secret, and a notification that says the same as last time.
- The app's name comes from the notification itself: what Android wrote into it about the app, which also works for apps without an icon on the home screen. A stand-in name is only believed from apps that Android lets use one. If neither says, the name is left empty, never a package name. Android's own placeholder for hidden sensitive content is still passed on: nothing on the notification marks it.
- What leaves goes only to the paired computer, over the link, as an ALERT stream (`core/src/net/alert.rs`): a key, the app's name, the title and the text. While the computer is away it's dropped, not kept for later.
- The Alerts tab is the only place for this. Settings had a second switch for a while, and the tab's own did nothing; that was confusing, and the tab's is now the real one. "Only while this phone is locked" and the switch for each app are followed by `AlertListener`, which reads them through `link/AlertChoices.kt`.
- A notification that's gone from the phone is taken away on the computer too, after 2 seconds without being posted again, because many apps take one away and post it anew for every update. `link/PassedAlerts.kt` decides, without Android, so a test can drive it. It says nothing about one that never reached this computer, nor when the listener stopped or the alerts were switched off.
- Not built: answering from the computer.
- Tried on a real phone and a Mac on 2026-12-25, with notifications posted over adb. Not tried: one app switched off, and the phone locked.
- To post one over adb, quote the whole command for the phone's shell, or the title and text are cut at the first space: `adb shell 'cmd notification post -S bigtext -t "A title" tag1 "Some text"'`.

## Android code layout
`android/app/src/main/java/com/nascent/syncbridge/`
- `link/`: the bridge, service, start-up, network changes, notifications
- `connect/`, `home/`, `files/`, `share/`, `settings/`: one folder per screen
- `Stage.kt`: connecting. The computer is drawn once and travels between the screens
- `Shell.kt`: the tabs, once there's a computer
- `ui/`: colours, motion, slanted edge, laptop drawing, buttons

## Risks
- **Some phone brands stop background apps** whatever we do. The app explains the setting to change
- **Battery:** the connection currently checks in every 5 seconds. It needs to be slower when idle, tuned by measuring
- **Some Wi-Fi networks stop devices finding each other.** Scanning the code can still work, unless the network blocks all device-to-device traffic

## Decide before stage 4
The licence, and whether `com.nascent.syncbridge` is the final app ID, since it can't change after publishing.
