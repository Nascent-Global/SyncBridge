# Building the SyncBridge desktop app

Target: the screens in `images/`. Tested with GPUI 0.3.0 on macOS.

## Order of work

The interface comes first. Networking comes after, using QUIC.

1. **Window and sidebar** (done)
2. **Files screen** (done)
3. **Connect screen**, the first screen (done)
4. **Clipboard screen**, **Settings** and **Alerts** (done), **Remote** (done), which is the phone's trackpad and slides in one
5. **Finding, pairing and sending over QUIC**, desktop and Android together
6. **Menu bar, dark mode** (done), **packaging**

## How to split the code

- `crates/core`: devices, transfers, pairing, networking. No GPUI in here, so the CLI can use it too.
- `crates/desktop`: only draws state and sends commands.
- They talk through two channels: the UI sends commands ("send this file"), core sends events back ("64% done"). The UI never waits on the network.

## Step 1: window and sidebar (done)

The code is in `rust/crates/desktop/src/`:

```text
main.rs          starts the app
app.rs           app state and window layout
background.rs    the window, shortcuts, and running without a window
tray/            the menu bar icon
small/           the two small windows: the bubble under the icon, and sending from the Finder
outside/         files handed in from outside the app
settings.rs      the choices remembered between runs
startup.rs       opening when the computer starts
assets.rs        builds the icons and artwork into the app
theme.rs         every colour, light and dark
screens/
  mod.rs         the list of screens, the pane and its header
  connect/       the first screen: looking for a phone
  files/         the Files screen
  clipboard/     the Clipboard screen
  notifications/ the Alerts screen
  settings/      the Settings screen
  problem.rs     what went wrong, in words
sidebar/
  mod.rs         the column
  header.rs      room for the window buttons, and a place to drag from
  device.rs      the phone
  nav.rs         the rows: features, settings
ui/              shared pieces: buttons, segmented control, progress bar, icon...
```

- **State lives in the `SyncBridge` struct.** Change a field, call `cx.notify()`, and GPUI calls `render` again.
- **The sidebar is one flowing column.** Nothing has a fixed position.
- **To add an icon:** put the `.svg` in `assets/icons/` and add its path to the list in `assets.rs`.

## Step 2: Files screen (done, and connected)

- **One living picture:** Send and Receive share the screen, with a slanted edge between them. Whichever side something happens on grows. `screens/files/mod.rs` decides where the edge goes, `send.rs` and `receive.rs` draw the sides, and `item.rs` draws a file.
- `transfers.rs` holds the `Link` to the phone (see step 5), also without a window. It sends one file at a time, and several can arrive at once. A file that's offered is asked about in a bubble under the menu bar icon: see "The small windows".
- **When the phone is away** for more than 2 seconds, the sidebar dims it and both sides say so. Files dropped anyway fail right away with the reason, and can be tried again. Nothing is kept for later.
- **While nobody knows if the phone is here**, files wait for the answer, which takes seconds. After starting and waking up it says "Looking for (name)". Shorter gaps aren't mentioned (`presence.rs`).
- **What went wrong** is put into words in one place, `screens/problem.rs`: what happened, then what to do, with the phone's name.
- `surroundings.rs` notices when the computer changed networks or woke up, and tells the link.
- **To try it without a phone:** in debug builds, connect the pretend phone (`pretend.rs`). It takes everything you send, and "Debug: send me something" makes it send. The test CLI can play the phone too.
- Movement that can change its mind halfway uses `Spring`, `Motion` or `Glide` in `ui/motion.rs`.
- **Nothing moves at rest.** The arrowheads and the light in the slot stand still. Only the signal on the Connect screen moves, while it looks for a phone.
- **A folder goes as one thing.** Drop it or pick it like a file. The row shows at once, and how many files are in it and their size together once that's known. What was added after it waits its turn. The phone is asked once.

## Step 3: one phone at a time (done)

- **Without a phone there's only one screen**, besides Settings, in `screens/connect/`: `mod.rs` (searching and pairing), `code.rs` (the QR code), `nearby.rs` (phones on the Wi-Fi) and `radar.rs` (the signal).
- **A damaged list of paired phones** is put aside as `paired.damaged-1` when the app starts or saves, and a new one begins. If the phone can't be saved or forgotten, a few words float over the bottom of the window, in the same shape as "Press again to quit".
- While it's open, phones can find this computer too. When one asks to pair, its number appears just like when you click a phone.
- With a phone, everything else appears. "Disconnect" in the sidebar forgets it, and only then can another one be added.
- The mockups are `images/pair-*.png`. The `connect-*` ones are older.
- The signal stands still while nothing is being looked for: without a network, when the network can't be searched, and while a number is showing.
- The question before disconnecting has "Disconnect" and "Stay connected". It says that the phone is told if it's here now, and to disconnect there too if it's away. It never promises that the phone was told, because nobody confirms that.
- **When the phone disconnects**, this computer forgets it too and says so on the Connect screen, or in the tray with no window open. Nothing pops up.

### Round eleven: dark mode, controls and the keyboard

The pictures are `round11.html`, made by `round11.py`. Built from them, with these differences:

- **`theme::of(window)`** is the only way to the colours, so a window can't be drawn in the look of another. `theme.rs` has the names of the picture's table. It also has the layers on the violet half and the papers there, which are the same in both looks.
- **The violet half is a little calmer than drawn.** White at .12 and .2 behind a file's name left 3.5:1 where the file was filled up. It's .06 and .11 now, and all words on a file are plain white: 4.5:1 or more.
- The ring is two shadows in one style (`ring` in `ui/control.rs`), because GPUI has no outline. What has no room around it has its ring inside.
- **Focus never comes by itself**, except to the question before disconnecting, which someone just asked for. "Take it" and "Yes, they match" have to be reached with Tab.
- The line about banners keeps the app's own words, because they say what to look for.
- Files slide in when they're added, and not again each time the screen is opened.
- "Ring my phone" isn't built. It's not decided.

### The remote and the permissions (works without a screen of its own)

- `remote/` declares CoreGraphics' functions by hand, as they are in C, so no library is added. What to do is decided in `remote/mod.rs` and tested with a pretend computer. `remote/mac.rs` only passes it on, and its tests make events without posting them.
- **After moving the pointer, its own place counts for a tenth of a second.** The system can still name the place before, and quick small steps would be lost.
- The switch is in Settings, and `screens/files/remote.rs` is where the link, the switch and the permission come together. The proper Remote screen waits for its picture.
- **Esc is looked at, not listened to.** An event tap would see every key that's typed. `CGEventSourceKeyState` only says whether this one key is down. A hot key would take Esc away from every other app.
- **A stop by a person switches it off.** Otherwise the phone was back in control 8 milliseconds after Esc. A locked screen isn't a no, so it leaves the switch alone.
- **When the phone ended it, the link isn't told to end anything:** the phone may have started again by now.
- **The lock on the hand is the only gate.** Whether it's stopped is looked at behind it, so nothing can slip in after letting go.
- **The first question stays, and a yes needs half a second.** A question that takes another one's place, or shows up under a double click, would get an answer that was meant for something else.
- `CGSSessionScreenIsLocked` is in no header of Apple's, but there's no other way to know. If macOS stops saying it, the login window still counts.
- `permissions/` has every address of System Settings in one place. macOS changes them, so look them up again with a new macOS.
- The answer about notifications comes through a C block, written out by hand in `permissions/mac.rs` for the same reason.

### Round twelve (built, not looked at yet)

The pictures are `round12.html`, made by `round12.py`, and the words are `DESIGN.md` 4.8 to 4.16. Differences from them, and why:

- **The dark off switch is `#968EBA`, not `#9D95C0`.** The white knob on it was 2.8:1 and needs 3.
- **"Disconnect" in the dark gets darker under the pointer, not lighter,** and is a little darker on the question. On a lighter fill its red words fall under 4.5:1.
- **The remote isn't asked about twice.** Flipping the switch no longer makes macOS ask right away. The line says why first, and "Continue" asks (`DESIGN.md` 2.2).
- **"Copy link" isn't there without a network,** though the picture has it: there's no link that works. What's in the grey code is the sentence that there's no network.
- **The line about the Finder is only there in the app itself,** because only that has a place in the Finder's menu.
- The switch on the Remote screen can't be flipped while the phone is away, as drawn. The one in Settings can, so that it can always be switched off.
- `Clipboard` got the same header as the others, though it was drawn with today's.
- The cross stands in for a "disconnect" icon, as in the picture.

Changed after someone followed every control to its end:

- **The remote's switch shows the choice, not whether macOS allows it.** The picture has it off until macOS says yes. Every click then said yes again, and nobody could take it back. Now it's on, with "Not allowed on this Mac yet" under it. "Open when the Mac starts" does the same.
- **Settings open without a phone,** over the code, with an arrow back. There's no picture of that: it's the same page without what's about the phone.
- **A saved file has a "Show" button,** and the row itself can't be pressed any more, because nothing said that it could. In a narrow window the button goes under the words.
- **"Ask (name)" has words for every answer.** The picture only has "Asked. Look at (name)".
- **What a phone is allowed is written down with its fingerprint,** and every pairing starts without it. With a plain "yes", the next phone got what the one before was allowed, when the list of phones was lost in between.
- What closing the window does is said as it is: on in the menu bar or the Dock, beside the clock on Linux, or it quits where there's no tray.

### Round thirteen (built, not looked at yet)

The pictures are `round13.html`, made by `round13.py`, sections 1 to 6. Section 7, Windows, is for later. None of it was seen on a screen when it was written: the app wasn't started. Differences from the pictures, and why:

- **No line fills up while a picture goes to the phone.** The link says when the phone has a picture, and nothing in between. The card says "Going to (name)" until then.
- **Closing a notification in Notification Centre doesn't reach the phone.** GPUI 0.3.0 posts notifications without asking macOS to say when one is closed, and has no way to ask. It would take posting the phone's alerts ourselves, with a thread of our own to keep them in order with GPUI's.
- **A picture that can't be opened is dropped without a word.** There's no picture of a card for it.
- **While the phone is being asked to ring, the button is dimmed.** The picture has no state for that moment, which is a second at most.
- **"Couldn't ring it" lasts 10 seconds**, or as long as the phone said, and then the button is back. The link doesn't say when the phone can again.
- **An old phone app that never rings has no button under the phone**, because nothing there could say why it's dimmed. The menu's line is dimmed in its place, as drawn.
- **The words for why the phone couldn't ring** are "It didn't answer", "It can't ring right now" and "It rang too often. Try again in (so many) minutes". The picture's own reason was made up.
- **The words after an address was offered and nobody said yes or no** are the ones Alerts already has: "Nobody answered on (name)", "(name) is away".
- The note on the empty Clipboard screen still shows text and a link in turn, and no picture: only its sentence was drawn anew.

How it's built:

- `screens/files/also.rs` has everything new that goes over the link, and what this computer says it can do (`this_computer_can`). A control whose other side can't do it isn't there, except in the icon's menu, which keeps its lines.
- **A picture's size is read before it's opened** (`screens/clipboard/picture.rs`): at most 40 million pixels. GPUI's decoders open it, one picture at a time, away from the screen. The preview is kept as 96 pixels square, and the picture itself as the file it came as.
- **Only the plainest JPEG and PNG have a size at all.** A second reader made a JPEG that read as 1 by 1 here and opened at 30,000 square: the decoder skips filling and parts without a length in its own way. Two readers can't be made to agree case by case, and the decoder's own header reading can't be reached through GPUI without adding the `image` crate. So whatever isn't one plain part after another, with one size, is no picture.
- **Linux takes no pictures from the phone.** GPUI's clipboard only writes text there, and the phone is told so.
- **A picture that goes as a file waits in `clipboard` in the app's data folder**, not in the temporary folder, which several people share on Linux. Nothing is written over, nothing through a shortcut, and only what has the app's own names is taken away.
- **Many Mac apps copy a TIFF**, which the phone doesn't take. AppKit turns it into a PNG. No library is added.
- **The question about a web address shows the host in small letters and the whole address under it**, as the link checked it. Only ordinary letters get that far, so nothing can be hidden or turned around. `cx.open_url` opens it after a yes.
- **The icon's menu looks at the clipboard when it opens**, and only then (`menuNeedsUpdate:`), and only while the clipboard is synced, and never at what a password manager marked. Opening it also takes away what the bubble only kept for its cross, which is the way there without the pointer.
- **Media keys** are events of the kind the keyboard sends, made by `NSEvent`. **The volume** goes through CoreAudio, declared by hand like CoreGraphics. It's asked four times a second while the phone may use the remote, and not at all otherwise: a listener would have to follow which output is the current one.
- **The spot is a GPUI pop-up that AppKit is told four more things about**: let clicks through, never have the keyboard, stay above everything, and where to be. GPUI answers yes for every window when AppKit asks whether it may have the keyboard, so the spot's window is given a kind of its own that says no. If that or the setting for clicks didn't take, the window closes and the phone is told that there's no spot here. Whether a click really lands under the ring can only be seen by trying.
- **The low battery is said once each time it gets low**: at 15% or less without charging, and not again before it was above 15%.
- The row of Alerts just leaves when its cross was pressed, once the phone was told. With the keyboard, the next row's cross has it then.

To look at: all of it. First the spot over a slide show in full screen, on two screens, and whether a click under it lands. Then media keys in Music and in a browser, the volume with headphones and with a screen's speakers, a picture copied in Preview and in a browser, and the menu's line about a copied link.

### Round fourteen (built, not looked at yet)

The pictures are `round14.html`, made by `round14.py`, sections 1 to 4 and 6. Section 5, Windows, is someone else's. The app wasn't started, and nothing of the Linux half was compiled. Of the ways drawn side by side, these were built: names under the icons, a question above the row, the hint as a bubble, the plain menu on a right-click, no key of its own.

- `small/panel.rs` is the panel. It reads the screens and calls their own methods, so there's one truth. `background::open_panel(place, cx)` opens it, for any system's tray.
- **It's a GPUI pop-up that takes the keyboard without bringing SyncBridge to the front**, so the keyboard is back where it was when it closes. GPUI has no word for "close on a click outside". Losing the keyboard is how a click outside shows, and whether a mouse button is still down then tells a click from another app coming forward.
- **It waits for the mouse button to be let go before it closes.** Otherwise nobody could pick files up in the Finder and drop them on it: picking them up is a click somewhere else. Let go over the panel, it stays.
- **The icon doesn't have the menu any more.** With a menu, macOS opens it on every click. The icon tells its target that it was clicked, and the target gives the icon the menu for one click when that was a right-click.
- **The whole panel waits half a second whenever what's asked changes**, not only the answers: a question that arrives pushes the row and the part down under the pointer, and one that leaves lets the part's switch come up to where "No thanks" was. A double click on "No thanks" would otherwise switch the remote on. It doesn't dim for that: half a second is too short to explain, and a panel that greys out looks broken. It follows Nielsen Norman Group's fifth heuristic, error prevention.
- **Nobody is sent from the panel to the big window**: when macOS doesn't allow the remote yet, the panel goes to its Remote part.
- **Closed by Esc or its cross, the keyboard is back in the window of SyncBridge that had it** (WCAG 2.2, 2.4.3 Focus Order). That's as far as GPUI goes.
- **A window of its own is a window**: asking for it brings it forward and never closes it, a question brings it forward and opens it on Files, and once someone closes it, it stays closed.
- **The hint looks for a click elsewhere 30 times a second**, because the bubble never has the keyboard and so never hears of one.
- The switch is "Start with this Mac", with "Without a window. It waits under its icon in the menu bar" under it. On Linux: "Start with this computer", and "Without a window. It waits as an icon beside the clock", which nobody drew.
- On Linux the tray's menu has ticks and a submenu, and the panel is a small window. The entry that the switch writes was there already, with `--in-background` and the program's path quoted by the desktop entry rules. A user service is described in `docs/desktop.md` and not installed.

Not as drawn, or not drawn:

- **After closing, the keyboard is in the app that was in front, not on the menu bar icon.** Nothing lets an app put the keyboard on its icon.
- **A screen reader isn't told by itself that a question arrived.** GPUI 0.3.0 has no way to say something that isn't on a control.
- **An empty part has no words**, and a failed file has its reason and nothing to press. Neither was drawn.
- **"(so many) more are waiting for their answers"** for more than one. Only "1 more is waiting for its answer" was drawn.
- **While the phone is being asked to ring, and for a phone that never rings**, the head is as round thirteen's sidebar: dimmed, and no button.
- On Linux nothing says once that SyncBridge is still running: there's no bubble there.

To look at: whether the panel really gets the keyboard while another app is in front, and loses it on a click outside; a click on the icon while it's open; files dragged from the Finder onto it; a right-click; Control with F8, then Space; a question arriving while it's open.

### Keeping motion smooth

- For something that never stops, use `with_timed_transformation` on an SVG, like the signal. The window moves it by itself, in steps smaller than a pixel. Resizing a `div` jumps from pixel to pixel instead.
- For going between two states, use `Motion` in `ui/motion.rs`. It can turn around halfway without jumping.
- **"Reduce motion"** is read from the Mac when the app starts and when a window opens or comes to the front (`follow_reduce_motion` in `ui/motion.rs`). `Motion`, `Spring` and GPUI's own animations then go straight to the end, and an SVG that never stops is drawn as it starts. If it looks wrong like that, draw it without the movement. What follows the pointer has to ask `cx.reduce_motion()` itself. Linux isn't asked yet.
- Libraries are optimised in debug builds too (see `rust/Cargo.toml`), because slow drawing makes animations stutter.

## Running in the background (done)

- Closing the window (Cmd+W) keeps the app running. The menu bar icon and the Dock bring it back, with everything as it was, because the app's state lives in `background.rs` and not in the window.
- Cmd+Q has to be pressed twice, or held, while the big window is open or a file is on its way. The window in front asks for the second press, also a small one.
- On Linux the icon uses `ksni` (`tray/linux.rs`). If the desktop has nowhere to show it, as on GNOME without an extension, closing the window quits the app. A panel that starts later still gets the icon.
- Files keep arriving in the background.
- **The app has more than one window now**, so nothing asks "is any window open?" any more. `SyncBridge::window` is the big one, and each small window knows its own. `background.rs` tells all three when a window closed, and Cmd+W closes only the one in front.

## Settings screen (done)

- `screens/settings/mod.rs` draws the choices in groups: this computer ("Start with this Mac"), with the phone ("Sync the clipboard", "Show alerts on this computer", "Take files without asking"), where files are saved with a "Show" button, and the version with "Disconnect". The switches belong to the Clipboard, Alerts and Files screens, which keep them; Settings holds those screens and watches them, so a switch flipped in either place shows in both. `ui/switch.rs` has `switch_in`, which makes a switch of a row with words of its own.
- **"Take files without asking"** answers yes to what the phone offers (`transfers.rs`). It belongs to the phone it was switched on for: after disconnecting, or with another phone, it's off again. The bubble still shows the file arriving.
- **The Dock follows the window** (Mac only), and isn't a choice. SyncBridge is in the Dock while its big window is open, and only in the menu bar once that's closed: `background::show_in_dock` switches with GPUI's `set_activation_policy`, from `open_window` and when the window closes. `main.rs` starts the app out of the Dock, with `with_windowing(Headless)`, so the icon doesn't flash when the app starts without a window. The small windows don't count. While macOS isn't showing the menu bar icon it stays in the Dock, or there'd be no way back.
- `settings.rs` remembers choices in a text file called `settings` beside the identity, one per line, like `sync-clipboard no`. Lines it doesn't know are skipped, which is also what happens to `show-in-dock` from when that was a switch.
- **"Start with this Mac"** isn't remembered anywhere. The system's own file is what counts, and the switch shows whether that file is there (`startup.rs`). On a Mac it's a LaunchAgent, `~/Library/LaunchAgents/com.nascent.syncbridge.plist`. On Linux it's `~/.config/autostart/syncbridge.desktop`.
- Both start the program with `--in-background`, and then no window opens. Without a tray icon the window opens anyway, or nobody could reach the app.
- The file names the program where it is right now. If the app is moved, it puts that right the next time it starts. Debug builds don't. A path with a line break or another control character in it is refused, because in the entry it would be a line of its own.
- Not tried yet: logging in with the LaunchAgent in place.

## The small windows (built, not looked at yet)

Both are in `small/`. Like the app, they live outside their windows: `background.rs` keeps a `Bubble` and a `Sending`, and each opens and closes its own window. They show files that the Files screen keeps. `screens/files/small.rs` is what they may ask of it.

### A bubble under the menu bar icon
- When the phone offers a file, `background::file_offered` decides where to ask. If the big window is in front and showing Files, the question is already there. Otherwise `small/bubble.rs` opens a bubble under the icon, and the big window stays as it is.
- `Tray::icon_place` (`tray/mac.rs`) says where the icon is. Linux panels don't say, and macOS hides the icon when the menu bar is full. Then the question opens the big window, as it used to.
- It's 320 wide, so that "Saved in Downloads/SyncBridge" fits beside "Show". What went wrong gets up to three lines, and a file's name up to two.
- The bubble follows one file: the question, then "2.4 MB of 3.8 MB" with a line that fills up, then "Saved in Downloads/SyncBridge" with "Show". A new question goes first, because the phone is waiting.
- It closes 4 seconds after a file was saved, but not under the pointer, and at once after "No thanks". What went wrong stays until someone clicks its cross, or something new comes.
- With "Take files without asking" on there's no question, and the bubble starts with the file arriving. The big window never opens when there's nothing to ask.
- The window is a GPUI `PopUp` with no title bar and a see-through background, so it doesn't take the keyboard away from what you're doing. It's resized to fit what it says, and macOS keeps its top where it is.

### Sending from the Finder
- Files reach the app from outside in five ways: "Open With", dropping them on the Dock icon, "Send to phone" in the right-click menu, "SyncBridge" in the Share menu, and as arguments on the command line (a Linux file manager's "Open With"). `outside/mod.rs` turns them all into paths in one channel.
- `small/sending.rs` queues them with `FilesScreen::add` and shows a window 340 wide: the phone, one line about how it's going, each file, and its buttons: "Stop" and "Hide, keep sending", or "Try again" for what failed, or "Connect a phone". It closes 1.5 seconds after everything has arrived. Hidden, it comes back if a file fails, because a failure must not be silent. It's the same window, so there's no second place to look, and it needs no permission as a notification would. It takes no focus from the Finder. The big window doesn't open, also when the app is started this way.
- **Right after starting, the phone hasn't connected yet.** The files wait in the Files screen until it's here, or has been away for 2 seconds, and the window says "Looking for (name)". Then they go, or fail like any other, and the window says "(name) is away" and "Nothing is kept for later" and offers "Close".
- "Send to phone" is a macOS Service. `Info.plist` names it (`NSServices` in `bundle-mac.sh`), and `outside/service.rs` registers the object that macOS calls with the files on a pasteboard.
- `CFBundleDocumentTypes` in `Info.plist` is what lets files be dropped on the Dock icon and puts SyncBridge under "Open With". "Open With" only lists an app for the kinds of file it names, so common kinds are named. A file of a kind macOS doesn't know can still be sent with "Send to phone".
- `bundle-mac.sh` tells macOS about the app after building it. The menu entries only exist for the bundled app, not for `cargo run`.

### "SyncBridge" in the Share menu
- The Share menu only lists extensions: small programs inside an app, which macOS runs by themselves. Ours is `crates/desktop/share-extension/`: `Share.swift`, its `Info.plist`, and `sandbox.entitlements`. `bundle-mac.sh` builds it with `swiftc` into `SyncBridge.app/Contents/PlugIns/SyncBridgeShare.appex`. There's no Xcode project.
- It's offered when everything that's shared is a file or a folder, and not for links or text.
- **It shows nothing.** macOS wants something with a view, so there is one with no size, and the extension says it's done before that could be shown. It was first written with no view at all. The files still went through, but macOS told the app that shared them that it had gone wrong.
- **It hands the files to the app as one address**, like `syncbridge-send:?file=%2FUsers%2Fme%2FBeach%2Ejpg&file=...`, opened with the app the extension is inside. `Info.plist` says such addresses are for SyncBridge (`CFBundleURLTypes`), and `outside/mod.rs` reads them. They arrive the same way as "Open With", so the app also starts without its big window. The extension never opens the files. It's shut in a sandbox, and needs no permission for that.
- Any app or web page can open such an address, so it can't name just anything: nothing hidden, nothing in `~/Library`, not the home folder or what's above it, and at most 100 files. What's inside iCloud Drive and other cloud folders is fine, though macOS keeps those in `~/Library`.
- **Extensions must be signed.** `bundle-mac.sh` signs the extension and then the app, with no certificate (`codesign --sign -`). That works on the computer it was built on. Giving the app to someone else needs a real certificate.
- **It has to be switched on once**: System Settings, General, Login Items & Extensions, and there under Extensions. "Edit Extensions…" at the end of the Finder's Share menu leads to the same place. `pluginkit -e use -i com.nascent.syncbridge.share` does it from a terminal. `pluginkit -m -v -p com.apple.share-services` lists it with a `+` once it's on.
- The first time it's used after a build, macOS can report that it went wrong and flash an empty sheet. The files still go, and the next time it's fine.
- The script now swaps the program in under its final name instead of writing over it, so a copy of the app that's running isn't disturbed. It still has to be quit and opened again to run the new one.
- On Linux, `assets/linux/com.nascent.syncbridge.desktop` takes files with `%F`.

### Still to do
- Looking at all of it. None of this was seen on a screen when it was written.
- macOS decides where "Send to phone" goes: at the bottom of the right-click menu, or under "Services". It can be switched off in System Settings, under Keyboard, Keyboard Shortcuts, Services.
- On Linux, "Open With" starts a second SyncBridge if one is already running, and that one can't reach the phone. The first one should be handed the files instead.

## Step 4: Clipboard screen (done)

- `screens/clipboard/mod.rs`: one list of cards, as on the phone. Lighter cards came from the phone and have a copy button; darker ones were copied here and have a button that sends them again. The sync switch and a bin for the whole list are in the top row. `empty.rs`: the interactive empty screen.
- **"Open"** is on a card from the phone that is one web address and nothing else. `address.rs` decides, with the same rule as the phone's `WebAddress.kt`. Change both together.
- **Text is synced.** While "Sync the clipboard" is on, what's copied here goes to the phone, and what the phone sends lands on this computer's clipboard. Off, the phone's text is only listed, and its copy button puts it on the clipboard.
- `watch.rs` notices new copies. On macOS it asks how often the clipboard has changed, which doesn't read it, and only reads when that number moved. Anything a password manager marked as secret is skipped. Linux has no such number, so the text is compared.
- What this app puts on the clipboard itself isn't sent back.
- The connection belongs to the Files screen. The Clipboard screen says `ClipCopied`, the Files screen says `ClipArrived`, and `app.rs` passes them on.
- Copied text is forgotten after three hours, as on the phone, and when SyncBridge quits.
- **When the phone comes back**, the last text goes again only if it's the newest in the list, it's from this computer, and the phone never confirmed it (`to_send_again`). Otherwise old text would take the place of what's on the phone's clipboard by now.
- The clipboard is only watched while a phone is paired and the switch is on.
- The switch is on until someone turns it off, and that's remembered (`sync-clipboard` in the settings file). What a password manager copies is skipped either way.
- Text and pictures. The empty screen shows text and a link in turn, and says "Text, links and pictures". It also says that the phone sends only while SyncBridge is open on it, and has words of its own while the phone is away and while syncing is off. For pictures see "Round thirteen".
- **While the phone is away or syncing is off**, a grey card above the others says that copies aren't sent, and away, the button that sends again can't be pressed. Otherwise that button turns into a check once the phone has the text, and otherwise its card says why not.
- `ui/drawings.rs` has the phone and laptop drawings. Reuse them in other empty screens.

## Step 5: networking (the computer's side is done)

Everything is in `core/src/net/`, on top of QUIC. QUIC includes TLS, so each device has its own certificate, and pairing is how they get to know each other's fingerprint. `protocol.rs` describes what is said, step by step.

### The lasting connection
- **`Link` (`link.rs`) stays connected to the paired device** and carries files both ways. Later the clipboard, alerts and trackpad will use it too. It runs in its own thread: start it, read its events, drop it to stop.
- Its events are Here, Away, Offered, Progress, Saved, Sent, Failed and Stopped. Several files can move at once, so events and answers carry an id.
- **Both devices call.** If both calls succeed, the phone's is kept. The computer decides, so they can't disagree, and files that already started on the other one can finish.
- **When nobody answers**, it calls again after 1, 2, 4 seconds and so on, up to a minute. `Link::wake` checks right away. Call it when the network changed or the device woke up.
- A device that vanishes without a goodbye is noticed after 15 seconds, or 4 after `wake`.
- While the other device is away, sending fails right away.
- **On `Here`, save the address** with `Paired::moved`, on the same thread that changes the list otherwise. The link doesn't save it itself, so it can't bring back a device that was just disconnected.
- Files can also be sent from and saved to a file that's already open (`FileToSend::new`, `Save::To`), because Android gives those instead of paths.

### Copied text
- `Link::send_clip` sends text, up to 1 MB, on a stream of its own: its length, then the text. The other side answers YES. `LinkEvent::Clip` is text that arrived, and `ClipSent` or `ClipFailed` says how sending went.
- There's no question first, because a clip is only shown. Someone has to tap to put it on a clipboard.
- While the other device is away, it fails right away, like a file.

### Folders
- A folder is one question and one answer, on one stream: its name, the size of everything and the number of files, then each file with its path inside the folder. `protocol.rs` has the steps.
- `FolderToSend` (`send.rs`) lists the files before anything is sent. Shortcuts to other places, empty folders and `.DS_Store` are left out.
- The receiver writes into a folder with a hidden name, and gives it its real name once every file is there and checked. So there's never half a folder, and "name (2)" is used if the name is taken (`PartialFolder` in `receive.rs`).
- Every part of a path is cleaned like a file name, and a path with ".." is refused (`safe_place`). A sender can't put anything outside the folder.
- `Link::send` takes a file or a folder. `LinkEvent::Offered` says how many files when it's a folder, and a folder can only be saved with `Save::In`.
- Not yet: sending a folder from the phone.

### Finding each other
- **Pairing** works with a one-time code (`pairing.rs`), a link like `syncbridge://address/fingerprint/secret`, or with a number to compare (`number.rs`). Either device can ask.
- **Devices nearby** are found with a question over UDP multicast (`nearby.rs`, `239.255.83.66`). Phones listen on port 48369 and computers on 48368.
- **A paired device that moved** is asked with a random value and a hash, which only that device recognises. It names nobody. Someone who already knows both fingerprints could recognise it too, but can't get in with it.
- Questions go out on every network the device is on, which a phone's own hotspot needs. Rust can't list networks by itself, so `networks.rs` asks the system directly. The crates `if-addrs` and `socket2` could replace it.

### Ports

| Port | For |
|---|---|
| 48371, 48372 | `Link`, on the computer and on the phone |
| 48368, 48369 | Questions, to computers and to phones |
| 48370 | Pairing by code in the test CLI. The app uses any free port |

Phone and computer differ everywhere, so that both can run on one computer.

### Trying it without a phone
- In debug builds, connect the pretend phone. It has a real `Link`.
- The test CLI can be the phone: pair with "Enter pairing code", "Be a phone nearby" or "Find a computer", then choose "Phone: connect" and drag files in. "Computer: connect" plays the other side, if the desktop app isn't running.
- macOS can hold back a new program's questions for the first 10 seconds or so, without an error. If nothing is found right after building, wait a moment.

### Still to do
- Trying it on a real phone, real Wi-Fi, a hotspot and Linux. The Android side is built: see `design/android/BUILD.md`.
- **Speed depends on the Wi-Fi band.** With the phone on 2.4 GHz and the computer on 5 GHz of the same router, 2.5 MB took about 20 seconds to the phone and 1 second back. With both on 5 GHz it took under a second each way. So that was the network, not the app. Still worth trying on a crowded 2.4 GHz network, to see if anything can be done.
- **Other networks.** Both bands of one router are one network, and the app found the phone again when its address changed with the band. A guest network, another router, or mobile data are different networks, and those are left out on purpose: see `design/GOAL.md`. The phone's hotspot is meant to work and hasn't been tried.
- A connection that's quiet still says hello every 5 seconds. That's fine for a computer, but has to be measured on a phone's battery.
- macOS asks before an app may use the local network. If it's refused, the Connect screen says so.

## What the computer says about itself

- The phone's Home screen shows the computer's system, model, chip, memory, disk, battery and how long it's been on. The computer sends that when the phone arrives and every minute after (`app.rs`, `tell_about_this_computer`).
- `about.rs` finds it out by asking the system's own small programs and files, so no library is added: `sw_vers`, `system_profiler`, `sysctl`, `vm_stat`, `pmset` and `df` on a Mac; `/etc/os-release`, `/proc` and `/sys` on Linux. What never changes is asked once. It runs away from the screen, because `system_profiler` takes a moment.
- It travels as a DETAILS stream (`core/src/net/details.rs`): a few lines of text like `os macOS 27.3`. Lines the phone doesn't know are skipped, and an older phone app ignores the whole stream.
- The Linux half is written but was never run.

## The phone's battery in the sidebar

- Under the phone's name, a small battery and a number, like "82%, charging". The phone says so when it connects and every minute after, with the same DETAILS stream the computer uses for the phone's Home, the other way round. While the phone is away the line is empty.
- At 15% or less without charging the line is red, and one notification says "(name) is at 15%" and "It isn't charging." (`alerts.rs`).

## Notifications from the phone

- A notification that arrives on the phone is shown as one of this computer's own (`alerts.rs`): in the notification centre on a Mac, through the desktop's notification service (D-Bus) on Linux. GPUI's `show_system_notification` does both, so nothing is added to what SyncBridge is built from.
- The headline is the app and who it's from, like "Messages: Zoë". A newer notification about the same thing replaces the older one.
- macOS asks once whether SyncBridge may show notifications. Outside an app bundle (`cargo run`) nothing is shown.
- The screen and its row are called Alerts, as on the phone. `screens/notifications/mod.rs` lists them, newest first, until SyncBridge quits: the app's first letter, the headline, the text and when. The switch at the top turns showing and listing off, and is remembered (`show-alerts`). The number beside "Alerts" in the sidebar counts what's listed and not seen yet.
- When the phone isn't showing its alerts here, "Ask (name)" brings the question up on the phone. On a Mac, a line above the list says what macOS holds back, with the button for it.
- One that's gone from the phone is taken away here too, from the list and from the system.
- The cross at the end of a row closes it here and on the phone. "Clear" only empties the list here.
- Not built: choosing which apps may pass.

## Things that affect the design

- **Clipboard from the phone can't be fully automatic.** Android 10 and later stops apps reading the clipboard in the background. Computer to phone can sync by itself; phone to computer needs a tap, such as a Quick Settings tile or the share menu. That's why the switch says "Send what I copy".
- **Notifications** need the user to turn on notification access for the Android app.
- **Trackpad and slides** need Accessibility permission on macOS. On Linux with Wayland, each desktop handles this differently, so test it early.
- **Menu bar or tray:** GPUI 0.3.0 has none, so this needs another crate, such as `tray-icon`.
- **Staying open after the window closes:** that's GPUI's default on macOS. Linux needs `QuitMode::Explicit`, and a tray icon so people can get back to the app.
- **GNOME on Wayland** doesn't draw a title bar, so SyncBridge will need its own there.
