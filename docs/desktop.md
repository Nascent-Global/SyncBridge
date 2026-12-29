# The desktop app

The desktop app is `rust/crates/desktop`, written in Rust with GPUI 0.3.0. It runs on macOS, Linux and Windows. What differs on the last two is in [The Linux half](#the-linux-half) and [The Windows half](#the-windows-half).

| System | State |
|---|---|
| macOS | Works |
| Linux | Untested |
| Windows | Untested |

The state of each part on each system is in [status.md](status.md#the-desktop-app-on-each-system).

To build and install it, see the [README at the top of the repository](../README.md).

## The idea

The desktop crate only draws state and sends commands. All networking is in `core`. The app's state lives outside its windows, so the app keeps working when no window is open:

- `SyncBridge` in `app.rs` is the whole app: which screen is open, the phone, the screens.
- `Running` in `background.rs` is a GPUI global that owns `SyncBridge`, the tray icon, the two small windows and the macOS Service.
- The `Link` to the phone belongs to the Files screen and exists for as long as a phone is paired, with or without a window.

To change what is shown, change a field and call `cx.notify()`. GPUI then calls `render` again.

## Modules

All paths are under `rust/crates/desktop/src/`.

| Module | What it is for |
|---|---|
| `main.rs` | Starts the app. Reads files and `--in-background` from the command line, and hooks up clicks on the Dock icon and addresses the system asks the app to open |
| `app.rs` | `SyncBridge`: app state and window layout. Passes events between screens, tells the phone about this computer, draws the disconnect question and the "press again to quit" hint |
| `background.rs` | Running without a window. Opens the big window, applies the Dock rule, sets shortcuts and menus, decides where a file offer is asked, sends files handed in from outside |
| `about.rs` | What this computer is, for the phone's Home screen. Asks the system's own tools and files |
| `alerts.rs` | Shows a notification from the phone as a system notification, and says once when the phone's battery is low |
| `settings.rs` | The choices remembered between runs, in a small text file |
| `startup.rs` | Opening SyncBridge when the computer starts |
| `updates.rs` | "Check for updates": asks GitHub for the newest release, through the system's own `curl`, only when its button in Settings is pressed |
| `permissions/` | What macOS has to allow: whether it does, and the page of System Settings for each. `firewall.rs` is Linux's part: whether a firewall is on, and asking it to let SyncBridge through. See [Permissions](#permissions) |
| `remote/` | Moving the pointer, clicking, scrolling, turning slides, the keys for what's playing and how loud it is. `mac.rs` tells macOS, `sound.rs` asks CoreAudio, and `windows.rs` tells Windows. See [The remote](#the-remote) |
| `outside/` | Files handed in from outside the app. `mod.rs` turns every way in into paths on one channel. `service.rs` is the macOS Service |
| `tray/` | The icon in the menu bar or system tray. `mac.rs`, `linux.rs` and `windows.rs` |
| `windows/` | What Windows is asked directly: the registry, the line that opens SyncBridge with Windows, and what the computer says about itself. `pretend.rs` stands in for Windows in the tests on other systems |
| `small/` | The small windows. `bubble.rs` hangs under the menu bar icon. `sending.rs` shows files handed in from outside. `spot.rs` is the ring around the pointer while the phone shows slides |
| `screens/` | One screen per feature. See below |
| `sidebar/` | The column on the left. See below |
| `ui/` | Shared pieces: what every control has in common (`control.rs`), buttons, switch, getting around with Tab (`keyboard.rs`), progress line, icon, QR code, the phone and laptop drawings, motion helpers and "Reduce motion", the area a window is dragged by, the bar on top of the window on Windows (`title_bar.rs`) |
| `assets.rs` | Builds the icons and artwork into the program, so nothing ships beside it |
| `theme.rs` | Every colour, once for a light computer and once for a dark one. See [Light and dark](#light-and-dark) |
| `pretend.rs` | A phone that lives inside the app, for trying transfers without a real one. Debug builds only |

Beside `src/`:

| Path | What it is for |
|---|---|
| `assets/icons/`, `assets/art/` | SVG icons and drawings from Phosphor Icons. To add an icon, put the `.svg` in `assets/icons/` and add its path to the list in `assets.rs`. |
| `assets/tray.png`, `assets/tray-linux.argb`, `assets/tray-windows.alpha` | The tray icon for each system. The one for Windows is the shape of `tray.png` without its colour: one byte for each of 36 by 36 pixels |
| `assets/windows/` | The app's mark and the three window buttons, for the bar on top of the window on Windows. They aren't from Phosphor |
| `assets/syncbridge.icns`, `assets/linux/` | App icons, and the Linux desktop entry. `branding/export.sh` regenerates the icons |
| `share-extension/` | The macOS Share menu extension: `Share.swift`, `Info.plist`, `sandbox.entitlements` |
| `bundle-mac.sh` | Puts the program, the `Info.plist` and the share extension together as `SyncBridge.app` |

## Screens

`screens/mod.rs` has the list of screens (`Screen`), the pane beside the sidebar, and the header every screen shares.

| Screen | Folder | Shown when | What it does |
|---|---|---|---|
| Connect | `screens/connect/` | No phone is paired | Shows the QR code (`code.rs`), says under it how a phone connects by itself (`nearby.rs`), draws the signal (`radar.rs`), and runs the pairing sessions (`mod.rs`) |
| Files | `screens/files/` | A phone is paired | Send and Receive share one picture with a slanted edge between them. `mod.rs` decides where the edge goes, `send.rs` and `receive.rs` draw the sides, `item.rs` draws one file, `presence.rs` knows if the phone is here |
| Clipboard | `screens/clipboard/` | A phone is paired | One list of cards, for text and pictures. `watch.rs` notices new copies. `picture.rs` reads how big a picture says it is, makes its preview, and turns it into a file. `address.rs` decides which card gets "Open". `empty.rs` is the empty screen |
| Alerts | `screens/notifications/` | A phone is paired | Lists the notifications that arrived on the phone, newest first, each with a cross that closes it here and on the phone. The code still calls it `Notifications` |
| Remote | `screens/remote.rs` | A phone is paired | The switch that lets the phone control this computer, how macOS stands to that, and a drawing of this computer's screen whose pointer follows the real one while the phone moves it |
| Settings | `screens/settings/` | Always. Without a phone they fill the window, over Connect | The choices, in groups. `abilities.rs` is "What you can do", and `screens/permissions.rs` the lines of Permissions |

The phone's trackpad and its slides are one screen here, Remote. On Linux it only says that the remote doesn't work there yet, without a switch (`remote::WORKS_HERE`).

Changing screens takes 180 ms. The screens move 10 points in the direction of the change and fade, from wherever they are when someone clicks again halfway (`Stage` in `screens/mod.rs`). Under "Reduce motion" they only fade.

### The Connect screen

A phone finds this computer and asks, and this screen answers. It lists no phones and asks none. The waiting runs in a `Session` from `core`, and a search runs beside it only to tell whether the local network may be used. Under the code a line says "Or open SyncBridge on your phone and tap (this computer's name)", with a mark that turns while a phone can ask.

- An answer goes to the number that was on the screen when its button was drawn (`answer_to`). If another one took its place, nothing happens. And it only counts once that number has stood for half a second (`may_answer`), in the window as in the panel, so a click that was on its way when one phone's question gave way to another's doesn't answer the new one.
- A session is let go away from the screen with `finish` (`let_go` in `mod.rs`). If it turns out that the phone said yes just then, the two are paired and that counts. It doesn't when someone here pressed "No", disconnected since, or another phone was quicker. Then the phone is taken off the list again (`late`).
- When too many devices asked to pair, `core` makes the next ones wait, and the screen suggests scanning the code.

### Disconnecting

| Who | What happens |
|---|---|
| Someone presses "Disconnect" here | The phone is forgotten, and `Link::disconnect` tells it if it's connected. Nobody confirms that, so the question only says it's told if it's here now |
| Someone disconnects on the phone (`LinkEvent::Forgotten`) | Unfinished files fail, the phone is forgotten here too, and the Connect screen says "(name) disconnected. Scan the code to connect again." With no window open nothing opens, and the tray says "(name) disconnected" |

Quitting, starting the link again and a phone that replaces another never tell the phone that it's disconnected. Each link has a number (`PhoneForgot`), so what an old link said can't forget a phone that was paired since.

### The Clipboard screen

While nothing is sent, a grey card above the others says why: "(name) is away" or "Sync is off", and what that means. While the phone is away, the button that sends again can't be pressed.

A card from the phone has "Open" when its whole text, without the space around it, is one web address. `web_address` in `address.rs` decides, and the phone goes by the same rule (`WebAddress.kt`):

- only `http` and `https`, at most 2,000 letters, and only the ordinary letters and signs of an address. So no spaces, line breaks, control or direction-changing characters, backslashes, or letters that only look like others;
- nothing in front of the host, like `https://bank.example@evil.example`;
- a host of at most 60 letters, as names with dots between or as four numbers written the usual way, and a port that exists.

Nothing is opened before someone presses it. The system's own browser opens it.

A card with a web address that was copied here has "Open on my phone", if the phone said that it opens them (`Can::open_links`). Pressing it has the phone ask its person (`Link::offer_address`). The card says "Asked. Look at (name)", and then what came of it: "It opened on (name)", "(name) said no thanks", "Nobody answered on (name)" or "(name) is away". While the phone is away the button can't be pressed.

#### Pictures

A picture that's copied goes across like text, as a PNG or JPEG file of at most 5 MB (`Picture` in `core`). Its card has a preview 48 points square, "Picture, 1.4 MB", and where it's from.

| What happens | The card |
|---|---|
| Copied here, and on its way | "Going to (name)", and nothing to press |
| The phone has it | A check, "It arrived". Later the button sends it again |
| It's more than 5 MB | "Too big for the clipboard, which takes pictures up to 5 MB. It can go as a file.", and "Send as a file" |
| The phone doesn't take pictures on its clipboard | "(name) can't take a picture on its clipboard. It can go as a file.", and "Send as a file" |
| After "Send as a file" | "Sent as a file. It's in Files". It went the way files go, and is asked about on the phone |
| From the phone | It's on this computer's clipboard already while syncing is on, and the button copies it again |

- **Nothing opens a picture before its size was read.** The first bytes of a PNG or JPEG file say how wide and high it is (`dimensions` in `picture.rs`). More than 40 million pixels isn't opened: that's 160 MB while it's open, and 5 MB of file can claim far more. A screen 8,000 wide has 33 million.
- **Only the plainest file has a size.** The decoder reads the size for itself, and a file can be made so that two readers find two sizes in it. GPUI isn't built so that its decoder's own header reading can be reached, so `picture.rs` only answers where there's nothing to disagree about. A JPEG: every part follows right after the one before, is a table, a note for other programs or a comment, and lies whole inside the file; exactly one part says the size, of one of the three ordinary kinds, before the picture's own bytes start. Filling, stuffed bytes, parts without a length, a second size and anything unknown make it no picture at all, though `zune-jpeg` would open some of those. A PNG: its first part is a 13-byte header. The `png` crate refuses anything else first, and a second header later.
- **A picture that can't be opened isn't one.** If its size can't be read, it's too big to open, or GPUI's decoder gives up on it, it's not listed, not sent, and not put on the clipboard. That holds for what the phone sends and for what was copied here. Nothing says so on the screen.
- Pictures are opened one at a time, away from the screen. GPUI's own decoders open them (`Image::to_image_data`). The preview is cut from the middle, made 96 pixels square, and kept as that. On white where the picture is see-through.
- Many Mac apps copy a TIFF. AppKit turns that into a PNG (`NSBitmapImageRep`), which is then treated like any other. Other kinds, like GIF, are left alone.
- All pictures in the list together take 64 MB at most. Older ones drop off the end, and the newest always stays.
- "Send as a file" writes the picture once, to `Picture.png` or `Picture.jpg` in a folder of its own with a number for a name, in `clipboard` in the app's data folder, readable by this person only. It never writes over anything and never through a shortcut. The next time SyncBridge starts, what has those names is taken away, and nothing else: shortcuts aren't followed.
- A picture that's copied while it's being opened isn't sent if "Sync the clipboard" was switched off in that moment. One that's copied before the phone has said what it takes waits, with nothing claimed about the phone, and goes once the phone says that it takes pictures.
- On Linux this computer says that it takes no pictures: GPUI's clipboard only writes text there, so a picture from the phone would empty it. Pictures still go from a computer with Linux to the phone.
- The link says nothing about how far a picture is, so no line fills up while one goes.

### The Alerts screen

A notification that's gone from the phone goes from the list and from the system too. An older phone app never says so, and then it stays. If it comes again, it's a new one. The number in the sidebar counts the rows that nobody has seen yet.

Each row ends in a cross, if the phone said that it closes what's closed here (`Can::close_alerts`). It closes the notification on the phone (`Link::close_alert`), and only if the phone was told does the row leave, from the list and from the system. Its name, "Close here and on (name)", shows under the pointer and with the keyboard on it, and the line under the list says the same before anyone presses one. Without a connection at this moment the crosses are dimmed, also in a gap that's too short to mention anywhere else (`ReachChanged`). After a cross was pressed with the keyboard, the keyboard is at the next row's. "Clear" only empties this list.

Closing a notification in macOS's Notification Centre doesn't reach the phone. GPUI 0.3.0 posts every notification without asking macOS to say when someone closes it, and has no way to ask.

On a Mac, one line above the list states what's the case, and has the button for it (`missing` in `screens/notifications/mod.rs`):

| macOS says | The line |
|---|---|
| Nobody was asked yet | "Alerts from (name) show like this Mac's own. macOS will ask once.", and "Show me one". That shows a notification of SyncBridge's own, and macOS asks when it sees it. It comes once more after a yes, because macOS drops what came before the answer |
| Refused, or its question went by unanswered | "Not allowed: alerts only show in this list", and "Open settings" |
| Allowed without banners | "Banners are off: alerts land in Notification Centre without showing", and "Open settings" |
| Allowed, or nothing | No line. Outside an app bundle macOS says nothing |

macOS is only made to ask once in a run of the app, by the first notification of any kind (`alerts::has_asked`). After that "Show me one" would do nothing, so the button is "Open settings".

While the phone is away the list stays, with "(name) is away. Nothing new arrives" above it. Switched off, the screen says so with the switch in the same line.

The phone says in its details whether its own switch is on (`Details::alerts_on`):

| The phone says | The screen |
|---|---|
| Off | "(name) isn't showing its alerts here yet" and "Ask (name)". With notifications in the list, that's a line above them |
| On | "What arrives on (name) will show here and as a notification", until something comes |
| Nothing: it's an older one, or it's away | Nothing is claimed about it. "What (name) passes on shows here and as a notification" |

"Ask (name)" brings the question up on the phone (`Link::ask_alerts`). The screen says "Asked. Look at (name)", and then what came of it: after a yes the alerts are on, and after a no or no answer it can be asked again. After a no the button is back once the time is over that the phone gave with it. The question is forgotten here when the connection is lost.

### A file in the list

A row says what became of the file (`item.rs`): "Up next", how far it is, "It arrived" with its size and when, "Saved in Downloads/SyncBridge" with "Show", or why it failed, on up to three lines. "Try again" is there for what was sent. If a saved file was moved since, "Show" opens the nearest folder that's still there.

### What lives in the Files screen

`screens/files/transfers.rs` is the part of the Files screen that is not about drawing. It:

- starts and holds the `Link` (`start_link`), and starts over when the phone changes (`set_phone`);
- polls the link every 40 milliseconds while something moves, every 200 milliseconds while the phone is here, and once a second while it is away (`check`, `pause`). For 15 seconds after the computer started, woke up, changed networks or opened its window it stays at 200 milliseconds, because the phone may be back any moment;
- turns `LinkEvent`s into changes on its list of transfers, or into GPUI events for other screens (`handle`);
- sends one file at a time, in the order they were added (`send_next`), answers offers (`answer`), stops and retries transfers;
- marks everything unfinished as failed before it lets go of a link (`give_up`), so nothing asks a question nobody can answer;
- sends clips and details for the other screens (`send_clip`, `send_details`), because everything shares the one link. `ClipReached` says that the phone has a clip, and `ClipNotSent` why it hasn't.

`screens/files/also.rs` is what else goes over that link:

- what the phone said it can do (`phone_can`), which is kept while it's away, so that what's for it stays in its place, dimmed;
- what this computer can do (`this_computer_can`), told to every new link with `Link::set_can`: it opens web addresses on every system, presses media keys on a Mac and on Windows, and takes pictures and draws the spot only on a Mac;
- how loud this computer plays, asked four times a second and told to the link when it changed (`listen_to_volume`), but only while the phone may use the remote: it's connected, the switch is on and macOS allows it. Otherwise the system isn't asked and the phone is told nothing;
- pictures (`send_picture`, `PictureArrived`), web addresses in both directions (`offer_address`, `address_event`, `answer_address`), closing a notification (`close_alert`) and the ring (`ring`, `stop_ring`, `ring_state`);
- what the bubble says after a choice from the icon's menu (`note`).

A folder's row is there at once. How much is in it is found out on the background executor (`look_through` in `mod.rs`), and until that is known the folder and what was added after it wait.

`surroundings.rs` notices when the computer changed networks or woke from sleep, by comparing its address and by comparing the clock against a timer that stands still during sleep. It checks every 2 seconds. When something changed, the Files screen calls `Link::wake`.

`small.rs` is what the two small windows may ask of the Files screen.

`presence.rs` turns what the link says into what to say about the phone (`Whereabouts`), for the sidebar, the tray, the Clipboard screen and both sides of the Files screen:

| Says | When |
|---|---|
| Here | It's connected. Also when it's gone for less than 2 seconds, which isn't worth mentioning |
| "Looking for (name)" | After this computer started, woke up or changed networks, until the phone is here or counts as away |
| "(name) is away" | It's gone for 2 seconds. The sidebar dims it |

Files that are added while nobody knows yet, also in a short gap, wait for that answer and then go or fail. After starting that's 2 seconds at most. After waking up it's about 6: a connection from before can look fine for 4 seconds, and the link doesn't say when the phone answered, so the screen waits 4.5 seconds unless it hears something from the phone sooner. Files dropped while the phone is away fail right away with the reason and can be tried again. Nothing is kept for later.

Why something can't be sent at all stays for 6 seconds on the Send side, or until something about the phone changes. Being away goes first.

### When something goes wrong

`screens/problem.rs` is the one place where an `Error` from `core` becomes words. It takes what was being done (`During`) and the phone's name, because a "no" means something else for a file than for pairing. What happened comes first and what to do next after it, since lists only have room for one line. No other screen shows an error's own text.

### The Settings screen

| Group | Choice | Kept by |
|---|---|---|
| This computer | "Start with this Mac", or "Start with this computer" on Linux. Under it: "Without a window. It waits under its icon in the menu bar" | The system's own entry. See [the login item](#the-login-item) |
| With the phone | "Sync the clipboard" | The Clipboard screen |
| With the phone | "Show alerts on this computer" | The Alerts screen |
| With the phone | "Take files without asking" | The Files screen |
| With the phone | "Let (name) control this computer" | The Files screen, because it has the link. The same switch is on the Remote screen |
| This computer | "Permissions". On a Mac with how many of four are allowed, on Windows without a count. Not on Linux | A page of its own |
| Files | Where received files are saved, with a "Show" button | Fixed: `Downloads/SyncBridge` |
| About | The version with "Check for updates", the name this computer shows as, "What you can do", and "Disconnect" | Nothing to keep |

Without a phone, the group about the phone and "Disconnect" aren't there, and the arrow at the top leads back to the code. "What you can do" is only for reading then, and says that the keys for the screens work once a phone is connected. When a phone asks to connect, Settings make room for its number.

When macOS doesn't allow the remote yet, or someone switched SyncBridge off under Login Items, a line under that switch says so, with the button for it.

"Permissions" and "What you can do" are pages with an arrow back. Opening Settings starts at its first page. The computer's name is asked for once, when the screen is made.

Most switches belong to another screen, which also keeps them. Settings holds those screens and watches them, so a switch flipped in either place shows in both.

A switch always shows the choice itself. A click sets the opposite of what's drawn, and `switch_in` works that out, so the two can't come apart. Whether the system goes along with the choice is said beside it, and never by drawing the switch off.

### Check for updates

A line under "About" asks GitHub which release of SyncBridge is the newest (`updates.rs`). It asks when its button is pressed and at no other time: not when the app starts, not on a timer, not when Settings opens. It's the one place where the app reaches beyond the local network. Nothing is downloaded or installed.

| The line says | Under it | Button |
|---|---|---|
| "Check for updates" | "Asks GitHub for the newest version, and only when you press this" | "Check" |
| "Checking…" | "Asking GitHub for the newest version" | None, so it can't be pressed twice |
| "This is the newest version" | | None |
| "Version (number) is out" | On a Mac and on Linux "The install command updates SyncBridge when it's run again", on Windows "The download is on its page" | "Open", which opens the release's page in the browser |
| "Couldn't reach GitHub" | "Check that this computer is online, then try again" | "Try again" |
| "GitHub didn't answer" | "Try again in a moment" | "Try again" |
| "Couldn't find SyncBridge's releases" | "GitHub has none to show. Try again later" | "Try again" |
| "GitHub can't answer right now" | "Too many questions came from this network. Try again in an hour" | "Try again" |
| "Couldn't ask GitHub" | "That's done with curl, which this computer doesn't have. Install curl, then try again" | "Try again" |

What it found stays until Settings is left, and nothing of it is remembered. A check that's still asking when Settings is left goes on, and says "Checking…" when Settings is opened again, so there's never a second `curl` beside the first (`Check::when_opened`, `Check::can_ask`).

- **The system's own `curl` asks.** GPUI has a place for an HTTP client and nothing to put in it: the one it starts with answers every request with an error, and a working one would be another library. `curl` is part of macOS, of Windows 10 and later, and of nearly every Linux. On a Mac it's `/usr/bin/curl`, on Windows `curl.exe` in Windows' own `System32`, and on Linux `/usr/bin/curl` or else `/bin/curl`, so never one that lies beside the app or in a folder of the person's. Only a Linux that has it in neither place is asked for the `curl` on the path. On Windows it's started without a console window. `CURL_CA_BUNDLE`, `SSL_CERT_FILE` and `SSL_CERT_DIR` are taken out of its environment, so only the system's own certificates count. What names a proxy is passed on.
- **Its arguments are a fixed list** (`ARGUMENTS`), and nothing from outside is ever among them: the person's own settings file for curl isn't read, an answer that says no counts as an error, ten seconds at most, https only, no redirect is followed, at most 1 MiB is taken, and the answer comes on standard output, followed by a line with the number GitHub gave it (`--write-out`), like 200 or 403. It's one GET to `https://api.github.com/repos/Nascent-Global/Syncbridge/releases?per_page=1`, which has the newest release first, pre-releases among them. It sends `Accept: application/vnd.github+json` and the user agent `SyncBridge/` with the version, and nothing about the computer or the person.
- **The answer is from outside, so nothing in it is trusted.** It's cut off at 1 MiB before any of it is read. A small reader (`newest`) goes through it as JSON and refuses what isn't whole and well made. It takes two strings of the first entry, `tag_name` and `html_url`, and only where they are names of the entry itself, so the same words inside the release's notes or deeper inside count for nothing. A name that's there twice is refused.
- **The tag has to be "v" and three numbers with dots**, and nothing else. Versions are compared as numbers, part by part, so 0.10.0 is newer than 0.9.0. This app's own version is the one in the `VERSION` file.
- **The page that opens is written by the app**: the release's page for that version under `https://github.com/Nascent-Global/Syncbridge/releases/`. What GitHub calls the page is only compared with it. If the two differ, the page with all releases opens.
- **What `curl` ends with, and the number on the last line, say what went wrong** (`after`, `apart`): it couldn't find or reach GitHub, GitHub said no or sent no release, or anything else, which counts as no answer. While the repository is private GitHub says no with 404, so every check ends with "Couldn't find SyncBridge's releases". With 403 or 429 it says that too many asked from this network in the last hour, and the line says that.
- **The keyboard stays on the line.** The button isn't there while it asks. If the keyboard was on it, it waits on the line and goes to the new button when the answer brings one. A screen reader hears the button's name with what the line says, like "Version 0.4.0 is out. Open". It isn't told by itself when the answer arrives.

## The sidebar

`sidebar/` is one flowing column.

| File | What it draws |
|---|---|
| `mod.rs` | The column, and the highlight that glides from one row to the next |
| `header.rs` | Room for the window buttons, and a place to drag the window from |
| `device.rs` | The phone: its drawing, its name (or "Looking for (name)", or "(name) is away"), its battery, "Ring my phone" for a phone that rings, and "Disconnect" |
| `nav.rs` | The rows: Files, Clipboard, Alerts and Remote at the top, Settings at the bottom. The number beside Alerts counts what's listed and not seen yet |

### Ring my phone

For a phone that said that it rings (`Can::ring`), "Ring my phone" has a line to itself under the phone, above "Disconnect". The phone's part of the sidebar is 36 points taller then.

| How it stands | Under the phone | In the icon's menu |
|---|---|---|
| The phone is here | "Ring my phone" | "Ring my phone" |
| It was just asked | The button is dimmed, for a moment | Dimmed |
| It rings | "Ringing" in place of the battery, and "Stop ringing" | The first line says "(name) is ringing", and "Stop ringing" is under it |
| It said that it can't | "Couldn't ring it", and the button is dimmed for 10 seconds, or for as long as the phone said | Dimmed |
| It's away | Dimmed | Dimmed |
| It doesn't ring at all | No button | Dimmed |

The phone stops by itself after a minute, and stops when the connection is lost. Started from the menu, the bubble says "(name) is ringing" with "Stop ringing", or "(name) couldn't ring" with why, which stays until its cross is clicked.

### The phone's battery

The line under the phone's name turns red when the phone is at 15% or less and isn't charging. The number and the small battery say the same.

One notification of this computer's own says "(name) is at 15%" and "It isn't charging." (`LowBattery` in `alerts.rs`). It comes once each time the battery gets that low without charging, and not again before it was above 15%. Charging alone doesn't count as that. What was said is forgotten when SyncBridge quits, so a phone that's still low gets one more after starting.

## Light and dark

The app follows the computer's look by itself, while it runs and without a setting. `theme::of(window)` gives the theme for the window that's being drawn, and whatever is drawn gets it from there. Each window is drawn once more when the look changes (`follow_window` in `ui/keyboard.rs`).

- `accent` is violet in front of something, `fill` is violet behind something. In the dark they differ.
- The violet half of the Files screen looks the same in both, papers and all.
- No colour is written anywhere else than in `theme.rs`, except those of the QR code (`ui/qr.rs`). That's dark on white in both, because some phones can't read it the other way around.
- The tests in `theme.rs` work out the contrast of everything that's drawn in front of something else, in both looks: 4.5:1 for words, 3:1 for icons and the parts of controls. A new pair of colours belongs in that list.

## Controls and the keyboard

Everything that can be pressed is made by `control` in `ui/control.rs`, or `switch_in` in `ui/switch.rs`. That gives it a name for a screen reader, the hand under the pointer, and a place in the order of Tab. Each kind has a look for hovered, pressed and reached with the keyboard. The round button on a Clipboard card also has one for when it can't be pressed.

| Key | What happens |
|---|---|
| Tab, Shift+Tab | The next control, or the one before, in the order they're drawn: the sidebar first, then the screen. A list scrolls along |
| Enter, Space | Presses the one it's at |
| Cmd+1 to Cmd+4, or Ctrl on Linux and Windows | Files, Clipboard, Alerts, Remote. Also in the View menu. They need a phone |
| Cmd+, or Ctrl+, on Linux and Windows | Settings. Also in the app's menu, and without a phone |
| Enter or Escape while "Disconnect (name)?" is there | Stays connected, because the keyboard starts there. Tab goes between the two |

A line of the menus that can't do anything is grey: the four screens without a phone, all five while a question is over the window, and "Close Window" without one (`can_open` in `background.rs`). GPUI's own way to disable a line does nothing on a Mac, because macOS asks whether anyone listens for its action. So a grey line has an action that nobody listens for, `NotNow`. The menus are drawn again when the app notifies, so whatever `can_open` depends on has to make it do that.

The ring shows only while the keyboard is used, and only the keyboard moves the focus. No answer to a file or to a pairing number has the focus by itself. Those answers belong to one file or number, so Enter pressed twice doesn't say yes to the next one too.

## Permissions

`permissions/` knows each thing that macOS has to allow. `Permission::state` says what macOS tells about it and never makes macOS ask anyone. It can take a moment, so it's asked away from the main thread. `Permission::open_settings` opens the page for it.

| Permission | What macOS tells an app |
|---|---|
| Local network | Nothing. `local_network` works it out: another device was heard, so it's allowed; there's a network and the socket refuses to send, so it isn't, or its question is still open; silence says nothing. Connect and Permissions both read it from `Known`, so they say the same |
| Notifications | Allowed, refused or not asked yet. Only to an app bundle |
| Banners | Whether they're switched on, once notifications are allowed |
| Accessibility | Allowed or not. Not whether anyone was asked |
| Share menu | Nothing. An address from the extension that arrives shows that it's on |
| Opening at login | Whether it's switched off in System Settings, though SyncBridge's own entry is there |

`Known` (`permissions/known.rs`) keeps the answers for every screen that shows them. While the big window is open it asks again every 2 seconds, and at once when the window comes to the front.

The page has a line for each, with what it's for, how it stands and one button. It's in Settings. Nothing on it asks by itself. Where SyncBridge never ran, the first start comes before the code, in the window (`screens/first.rs`; the panel under the icon only says that it's to be done, and opens the window): "Let SyncBridge work on this Mac" ("this computer" elsewhere), a drawing that shows once what the next line is for, every line with its sentence, state and button, "Start with this Mac" as a switch that's on, and "Done". A line that's allowed folds to its name and "Allowed"; a refused one says "Not allowed yet" with "Open settings"; the first line nobody answered has the one filled button, and a line whose button was pressed counts as answered, so "Done" is the filled one once none is left. SyncBridge doesn't use the network before "Continue" on the Local network line or "Done" (`SyncBridge::start_connecting`), so the system's own question never comes with nothing said first. "Done" registers starting with the computer only if the switch is still on, and never in a debug build. The whole page stays the whole page until "Done": it makes way for the number while a phone asks and comes back after pairing. Esc is never "Done" on it: in the panel it closes the panel, in the window it does nothing. The page takes no press for half a second after it appears or comes back. Where SyncBridge ran before, only what is known not to be allowed comes up, once: it's decided when every question to the system has come back, what can't be known is left out, the list stays as it is while the page shows, and when nothing is missing no page comes at all. The settings file remembers that (`saw-first-start`).

`accessibility::ask` makes macOS show its question. `accessibility::watch` looks once a second and tells when it was allowed or taken away, while the app runs.

The addresses of the pages are those of macOS 27.3. One exception: macOS 27.3 has no address that leads to Local Network, so that button may stop at Privacy & Security. The line says where to go from there, on Connect too.

macOS remembers Accessibility for one exact build, because the app is signed without a certificate. After building again, the switch still looks on and doesn't count.

### On Linux

Linux has no such permissions. What keeps the phone out there is a firewall, and a firewall on Linux asks nobody. So the page has one line, "Local network", and the switch for starting with the computer (`firewall_line` in `screens/permissions.rs`, `permissions/firewall.rs`). It's the first line of the first start too, as round 18 drew it.

`firewall::look` finds out how it stands. It needs no password and changes nothing: `firewall-cmd --list-ports` answers only while firewalld runs and lists what its usual zone lets in, and `/etc/ufw/ufw.conf` says whether ufw is switched on. `Known` looks when the window or the panel opens, every ten seconds while one is open, and right after the firewall was asked.

`firewall::ask` is only called by the line's button. It starts `pkexec`, so the desktop asks for the password in its own window and SyncBridge never sees it. For ufw it runs `/usr/sbin/ufw allow 48368,48371,28373,28374/udp`. For firewalld it runs one shell that adds the four ports twice, for now and for after a restart, because firewalld's tool does one of the two at a time and two programs would ask for the password twice. What's run is written in the code and made of SyncBridge's own port numbers only (`computer_ports`).

| What was found | What the line shows | Its button |
|---|---|---|
| No firewall that SyncBridge knows is on | "Allowed" | None |
| firewalld runs and lists the four ports | "Allowed" | None |
| firewalld runs and a port is missing | Why, and that a password is asked for once | "Continue" |
| ufw is on, and never said yes to SyncBridge | The same. ufw only tells an administrator what it lets in | "Continue". After a yes the line says "Allowed", and that's remembered (`firewall-lets-in`). A phone that's connected counts too |
| The password window is open | "Waiting for your password, in the window that opened" | None |
| It was closed without a yes, or the password was wrong | "Not allowed yet. Your phone can't reach this computer", in the colour for what needs someone | "Try again" |
| The desktop has nothing that shows a password window: `pkexec` ends at once, or says so | The command to run once in a terminal | "Copy", which says "Copied" after |
| The firewall lets SyncBridge in, and another program has one of its pairing ports | "Another program is in SyncBridge's way, so your phone can't get through" | "Try again": Connect asks for the usual ports once more (`ConnectScreen::take_ports_again`) |

That a pairing port was taken comes from the engine (`Event::PortTaken`). Connect keeps it for each way of pairing (`OwnPort`) and tells `Known`, and it stays said until a new session got its usual port. Without a firewall nothing is said: the phone is told the other port, and pairing works.

While a firewall is known to keep the phone out (firewalld with a port missing, or a port that's taken behind a firewall), Connect says "Your phone can't reach this computer yet" and its button opens Settings on Permissions (`background::show_permissions`). With ufw before a yes nobody knows, so Connect says nothing. For someone who had SyncBridge before the first start, the line only comes up over the window when the phone is known to be kept out.

### On Windows

Windows asks about less, and tells an app less, so the page has two lines there and the switch for opening with the computer (`there_are` in `screens/permissions.rs`). The line in Settings that leads to it has no count, because one that can never be known would always look missing.

| Line | What Windows does | What the line shows | Its button opens |
|---|---|---|---|
| Local network | Its firewall asks once, when SyncBridge first listens | "Allowed" once a phone was heard. Until then, that Windows doesn't tell, and that the network has to be a private one | `ms-settings:network-status` |
| Notifications | Asks nobody. They show until someone switches them off | That Windows doesn't tell | `ms-settings:notifications` |
| Opening with the computer | Someone can switch SyncBridge's line off under Apps, Startup | "Switched off in Windows' Settings", when Windows noted that (`run_key::is_switched_off`) | `ms-settings:startupapps` |

The remote has no line: Windows lets a program move the pointer without asking. There's no Share menu for a program that isn't packaged for the Store. The addresses are from Microsoft's list of the pages of Settings. Where Windows notes that a start-up line was switched off is described nowhere by Microsoft: it's what Settings and the Task Manager write.

## The remote

The phone can be this Mac's trackpad and slide clicker, once "Let (name) control this computer" is on, on the Remote screen or in Settings. The switch is on for a phone that was just paired, and what someone chose for a phone is kept for it.

The link says yes to the phone only while the switch is on and macOS allows it (`screens/files/remote.rs`). When someone flips the switch and macOS hasn't allowed it, the Remote screen opens. The switch is on there, because that's what was chosen, and can be switched off again. The line under it says that macOS hasn't allowed it yet, with "Continue", which makes macOS ask. macOS only does that once, so after that the button is "Open settings". Once it's allowed, the phone can start. The line is under the switch in Settings too.

While the phone is in control:

| Where | What it says |
|---|---|
| The tray | "(name) is controlling this computer", and "Stop the remote" in its menu |
| The big window, if it's in front | For 6 seconds: "(name) is controlling this computer. Press Esc twice to stop" |
| Otherwise | The same as one of the system's notifications, until it's over |

`Control` in `remote/control.rs` has two threads: one reads what the phone does and does it, and one watches for a reason to stop. There's no queue of its own. What waits, waits in `core`, which never keeps many.

| It ends when | Afterwards |
|---|---|
| Someone presses Esc twice within a second, in any app | The switch is off, and the phone can't start again before someone here says yes |
| Someone picks "Stop the remote", or flips the switch | The same |
| The screen is locked or goes to sleep, or someone else logs in | The switch stays on |
| macOS doesn't allow it any more, noticed within a second or two | The switch stays on, and the line under it is back |
| The phone ends it, the link is lost, or the app quits | The switch stays on. Quitting waits for it, 200 milliseconds at most |

For Esc it only looks whether that one key is down, 100 times a second, and never sees what anyone types. The app in front gets the Esc too.

However it ends, also when one of the threads panics, every button and key that's held is let go of, and nothing the phone said is done after that. Without the permission, or on the lock screen, nothing new is posted. Letting go still is. If macOS takes the permission away while a button is held, it may ignore that too.

Text that the phone copies while it's in control is only listed, as with syncing off. Otherwise it could put something on this computer's clipboard and paste it with a right click. The same goes for a picture.

### Media keys, the volume and the spot

All three only come from an open remote, and end with it.

- **Media keys** are pressed the way the keyboard's own are: play or pause, next, previous, louder, quieter and mute. macOS has no key code for them. The keyboard sends an event of another kind, which AppKit makes (`media_event` in `remote/mac.rs`). One that's held is let go when the remote ends, like a button.
- **The volume and mute** are read and set through CoreAudio, the system's own audio interface (`remote/sound.rs`), for whatever the sound comes out of right now. Its functions are declared by hand, so no library is added. The phone hears the level when it changes, also when someone changes it on the Mac: SyncBridge asks four times a second while the phone may use the remote, which costs less than keeping track of which output is the current one. With the remote switched off the phone hears nothing about it. An output without a volume of its own, like a screen over HDMI, says nothing, and then the phone has no slider.
- **The spot** is a ring around the pointer, 72 across, in a window of its own that's 82 square (`small/spot.rs`). GPUI opens it as a pop-up without the keyboard. AppKit is then told what GPUI has no word for: let every click through (`setIgnoresMouseEvents:`), stay above a slide show, and where to be, which is around the pointer's tip, every 8 milliseconds. The window is moved between two of GPUI's turns, never inside one: when a move takes it to a screen that's sharper or less sharp than the last (a laptop's own screen next to an ordinary one), AppKit tells GPUI in the middle of the move, and GPUI only takes that in while it isn't busy. Moved from inside a turn, the ring was drawn for the old screen, twice as big as its window, and only a quarter of it showed. GPUI's windows all tell AppKit that they may have the keyboard, so AppKit would hand it to the spot when SyncBridge's own window closes in front. The window's kind is left as GPUI made it: changing a living window's kind made AppKit raise an error when the window was let go, which ended the app. So the spot asks, every time it follows the pointer, whether it has the keyboard (`has_keyboard`), and closes if it does, so that AppKit hands the keyboard to a window that can use it. If the window can't be found or doesn't take the setting for clicks, it's closed at once and the phone is told that this computer draws no spot. That a click really lands on what's under the ring can't be checked from here: AppKit only says that the window took the setting. It fades in and out in 150 milliseconds, and is gone when the phone switches it off or the remote ends. The Remote screen says "In use, with the pointer spot" and draws the ring in its small screen.

What the phone may send is said with `Link::set_can`, and the phone only offers what this computer said it does.

### When the phone asks

Someone can ask from the phone. Then this computer asks "Let (name) move the pointer, click and type here?", with "No thanks" and "Allow", in the bubble, or in the big window where there's no bubble. That window comes in front without taking the keyboard.

- "Allow" flips the switch. If macOS allows it already, the phone hears yes at once. If not, the big window opens on Remote, where "Continue" makes macOS ask, and the phone hears yes the moment it's allowed. The phone waits 2 minutes.
- There's one question at a time, about the remote, about a file or about a web address. The one that came first stays until it's answered, so that nothing changes under a click (`question` in `screens/files/remote.rs`).
- A yes counts only half a second after its question appeared, and only for the question the button was drawn for.
- While the phone is in control nothing is asked, because its own pointer could say yes. A file or a web address that's offered then waits, and is asked about once the remote is over. "Take files without asking" still takes them.

The pointer goes 2 points for each point of the finger (`SPEED`). It stays on the screens there are, and a second click soon after the first and in the same place is a double click.

On Linux the line in Settings can't be switched on, and says that the remote doesn't work there yet.

### On Windows

`remote/windows.rs` hands the same events to Windows with `SendInput`: the pointer as a place across all screens together, the two buttons, the wheel, the two arrows, Enter and Backspace, and text as key presses that carry a letter instead of a key. What decides is the same code as on a Mac (`remote/mod.rs`), and the two threads are the same too.

- There's nothing to allow. The line under the switch says "Windows has nothing to allow for this", and that it can't reach a window that runs as administrator, or the sign-in screen.
- Places are counted in points, as on a Mac: pixels divided by how much Windows enlarges its main screen.
- The fingers move a page in a browser as far as they went: Windows counts the wheel in notches of 120, and browsers move 100 points for one.
- The lock, the sign-in screen and Windows' question about an administrator are on a desktop of their own. While that's in front nothing is done, and the remote ends as it does behind a Mac's lock. `is_locked` only says that it's open when it's certain twice over: the desktop that takes what's typed can be opened, and it's called "Default", which is the one people work on. Anything else counts as locked. If that check is wrong on some version of Windows, the phone can't start the remote there. It can't make the remote work behind the lock.
- Waking from sleep ends it, as on a Mac, and is noticed another way. A Mac's clock for measuring stands still in sleep, and `Guard` compares it with the clock on the wall. On Windows Rust's `Instant` is `QueryPerformanceCounter`, which goes on counting in sleep, so there `is_asleep` compares it with `QueryUnbiasedInterruptTime`, which stands still. If the two come more than a second apart between two looks, the computer slept.
- Esc twice is looked for the same way. While a window that runs as administrator is in front, Windows says that no key is down, so there only the tray's "Stop the remote" and the switch stop it.
- Enter and Backspace count together with a key that someone holds on the real keyboard. A Mac's don't.
- The keys for what's playing, louder, softer and mute are keys like any other to Windows, and are pressed the same way (`media_code`).
- Not built: setting the volume, and the spot around the pointer. The phone is told neither (`this_computer_can`, and no `Link::set_volume`), so it offers no slider and no spot.

## Running in the background

Source: `background.rs`, `main.rs`.

`background::start` creates the app, the tray icon, the two small windows and the Service. It opens the big window unless one of two things is true:

- Files came along with starting the app, or macOS started the app to carry out the "Send to phone" Service. Those get the small sending window.
- The system started the app by itself (`--in-background`) and there is a tray icon to reach it by.

Closing the big window does not quit the app, as long as there is a tray icon. The link stays up and files keep arriving. Clicking the tray icon's "Open SyncBridge", or the Dock icon on a Mac, brings the window back with everything as it was.

### The Dock rule

On a Mac, SyncBridge is in the Dock while its big window is open, and only in the menu bar once that is closed. This is not a setting.

- `main.rs` starts the app out of the Dock (`WindowingRequest::Headless`), so the icon does not flash when the app starts without a window.
- `open_window` calls `show_in_dock(true)` before it opens or raises the window.
- When a window closes and the big window is no longer open, `show_in_dock(false)` runs. After starting without a window it runs once, 2 seconds later, when macOS has had time to show the icon.
- `show_in_dock` switches GPUI's activation policy between `Regular` and `Accessory`.
- When macOS isn't showing the icon (`Tray::icon_place` returns `None`), as when the menu bar is full, the app stays in the Dock, or there would be no way back to it. That is only looked at in the moments above, not when the icon goes away later.

The two small windows do not count as "a window is open".

### Quitting and closing

| Key | What happens |
|---|---|
| Cmd+W, or Ctrl+W on Linux | Closes the window in front. If the system cannot say which that is, the big one |
| Cmd+Q, or Ctrl+Q on Linux | While the big window is open or a file is moving, waiting or asked about: says "Press ⌘Q again to quit", and quits on a second press within 2 seconds. Holding the keys counts. Otherwise: quits at once. The words are in the window in front (`where_to_ask`). A small window has them in place of the line about how it's going |
| "Quit SyncBridge" in the menu or the tray | Quits at once |

### The tray

| | macOS (`tray/mac.rs`) | Linux (`tray/linux.rs`) | Windows (`tray/windows.rs`) |
|---|---|---|---|
| Made with | AppKit's status item, through `objc2` | The `ksni` crate | `Shell_NotifyIconW`, declared by hand, with a window that's never shown, on a thread of its own |
| Menu | On a right-click: a status line, "Stop the remote", "Send files…", "Ring my phone", "Open (site) on my phone", "Open SyncBridge", "Settings…", "Quit SyncBridge". A plain click opens the panel | More lines, because a menu is all an icon can show there. See below | The Mac's lines, on a click with the right button: "Send files…", "Ring my phone" or "Stop ringing", "Open SyncBridge", "Settings…", "Quit SyncBridge". No line for a copied web address. A plain click opens the panel |
| Says where the icon is | Yes, unless macOS hides it because the menu bar is full | No | Yes, for the panel that opens upwards from it (`above_place`, which asks `Shell_NotifyIconGetRect`). Not for an icon that Windows doesn't say it of, as it may for one behind the arrow beside the clock |
| Can come and go while running | No | Yes, when the panel stops, or starts after SyncBridge. The app is told, and opens the big window if the icon went and none is open | Yes, when Windows starts its taskbar again, or starts it after SyncBridge. The app is told the same way |

On Windows the icon is the app's mark in one colour: nearly black on a light taskbar and white on a dark one. It follows when someone changes that. A new icon is behind the arrow beside the clock until someone drags it out, which is Windows' doing. When SyncBridge quits it takes its icon away first, or Windows would leave it there until the pointer passes over it.

Nothing from outside takes the icon away on Windows. Any program can ask a window to close, and `taskkill` does: the icon's window answers no (`WM_CLOSE`), and only goes when the app itself says so. However its thread still ends, also when Windows logs the person off, the app hears `IconIsGone`. Then it does what it does on Linux without a panel: the big window opens if it isn't, and from then on closing that window quits SyncBridge, so it never runs where nobody can reach it. The icon doesn't come back before SyncBridge is started again.

The menu also has "Send files…" while there's a phone. It opens the file picker, and what's picked goes like files from the Finder. On a Mac the menu is on a right-click, with "Settings…" under "Open SyncBridge", and a click opens [the panel](#the-panel-under-the-icon).

On Linux the menu is all there is to hang from the icon, so it has more (`tray/linux.rs`): how things stand with the battery, "Ring my phone", "Send files…", "Latest files" as a submenu of what came from the phone, where choosing one shows it, "Sync the clipboard" and "Show alerts on this computer" with ticks, then "Open the panel", "Open SyncBridge", "Settings" and "Quit SyncBridge". "Open the panel", and a click on the icon where the desktop passes that on, opens the panel as a small window, or brings it forward if it's open: it never closes it. A question opens it too when the big window is closed, without the keyboard and on Files. The menu is only told what changed (`TraySays` in `background.rs`).

With a phone it has two more lines, which stay in their place and are dimmed when they can't be used:

- **"Ring my phone"**, or "Stop ringing" while it rings. See [Ring my phone](#ring-my-phone).
- **"Open (site) on my phone"**, on a Mac only, for the web address that's on this computer's clipboard. The clipboard is looked at when the menu opens (`menuNeedsUpdate:` in `tray/mac.rs`), and only text that is one web address is kept. That's by the watcher's own rule: only while "Sync the clipboard" is on and an address could be offered, and never what a password manager marked. Without an address the line says "Open a copied link on my phone" and is dimmed. A panel's menu on Linux can't look at the clipboard when it opens, so there the address is offered from its card on the Clipboard screen.

After either, the bubble under the icon says how it goes, because there may be no window. What then only waits for its cross also goes when the menu is opened again: the bubble hangs where the menu opens, and it never has the keyboard unless someone clicks it, while the menu can be opened without the pointer.

The status line reads "(name) is here", "Looking for (name)", "(name) is away", "(name) disconnected" or "No phone yet" (`update_tray` in `background.rs`).

On Linux, if the desktop has nowhere to show the icon, as on GNOME without an extension, closing the window quits the app, so that it never runs where nobody can find it (`set_can_hide`). If a panel shows up later, the icon does too, and from then on closing the window keeps the app running. When SyncBridge starts before the panel at login, the window opens.

## The panel under the icon

Source: `small/panel.rs`, `background::open_panel`, `tray/`.

A click on the menu bar icon opens the panel, and a second click closes it. A right-click, or a click with Control, opens the plain menu (`wants_menu` in `tray/mac.rs`): the icon doesn't have the menu any more, it tells its target that it was clicked, and the target shows the menu from the icon for that one click. With the keyboard on the icon, Space opens the panel.

The panel is the bubble grown: 330 wide, the same raised card with its tail at the icon, and compact: the phone on one line, one row of icons, one pane that's as tall as what it holds, and two buttons. From top to bottom:

| Part | What it has | What it calls |
|---|---|---|
| The phone | On one line: the small phone in its shape, its name (cut at its end, whole in its tooltip) or "Looking for (name)" or "(name) is away", one line about it (battery, "Nothing is kept for later", "In use", "Ringing", "Couldn't ring it"), a round button for "Ring my phone" or "Stop ringing" for a phone that rings, with its name as a tooltip and for screen readers, and "Disconnect" with its word | `SyncBridge::about_phone`, `FilesScreen::ring` and `stop_ring` |
| A question | On the phone's card colour, above the row: a file, the remote or a web address, with "No thanks" and the yes. If more wait, "1 more is waiting for its answer" | `FilesScreen::question` and `answer` |
| The row of icons | Files, Clipboard, Alerts, Remote, in one container, without their names under them: the name is a tooltip and what a screen reader hears, and the chosen part's name stands once on the pane's first line, with "Clear" and the part's switch. Alerts has the number of new ones beside its bell. One stop for Tab; Left, Right, Home and End move along it and choose as they go | |
| Files | One row to send with (the dashed frame and "Choose files"), and what moved, each on a row 44 high, scrolling once the pane is 240 high; with nothing, a drawing of an empty shelf: how far with a cross, "It arrived", or "Saved in Downloads/SyncBridge" with "Show" | `FilesScreen::add`, `remove`, `background::choose_files`, `show_file` |
| Clipboard | The switch, and the last three texts on one line each, with copy or send again, and "Open" | `ClipboardScreen::sync`, `press`, `button_of`, `opens` |
| Alerts | The switch, "(name) is away. Nothing new arrives", and the last three with their cross | `NotificationsScreen::show`, `press_cross`, `cross_stands` |
| Remote | The switch, "Allowed" or "Not allowed on this Mac yet" with its button, this computer's screen with the pointer, and "Stop the remote" while it's used. On Linux only the sentence that it doesn't work there yet | `FilesScreen::let_phone_control`, `stop_remote`, `screens::remote::macos_says`, `does_button` |
| The bottom | "Settings" and "Quit", two equal buttons. "Open SyncBridge", which opens the big window on the chosen part, is the first line of the panel's Settings, and in the icon's right-click menu | `background::show`, `cx.quit` |

Without a phone the panel shows the code, "Copy link", the line that says how a phone connects by itself, and the number to compare when one asks. The sentence under the title is left out while nothing is wrong, because the line under the code says the same. When the local network is refused, the sentence that says so is the title, the code is faint, and "Open settings" takes the place of "Copy link". After "Yes, they match" the panel says "Waiting for (name)", and "No" stays as the way out.

- **One truth.** The panel keeps no list and decides nothing. It reads the screens, which live outside any window, and every control calls what the big window's same control calls: `ClipboardScreen::press`, `NotificationsScreen::press_cross` (the only place that tells the phone to close a notification), `FilesScreen::ring_button` and `press_ring_button` with `Ring::says` for the line about ringing, and `control_switch`, `control_title` and `macos_stands` in `screens/remote.rs` for the Remote switch and its line about macOS. The small battery and its words are `ui::drawn_battery` and `alerts::battery_says`. There's one `READABLE_AFTER`, in `screens/files/remote.rs`.
- **It takes the keyboard**, which the bubble never does. It's a pop-up that doesn't bring SyncBridge to the front, so when it closes the keyboard is back in whatever app had it. It starts on the row of icons and never on an answer.
- **Closed by hand, it gives the keyboard back.** GPUI can make one of SyncBridge's own windows the one with the keyboard, and nothing else: not another app's window, and not the icon in the menu bar. So the panel remembers which of SyncBridge's windows had the keyboard when it opened, and after Esc or its cross that window has it again, with the keyboard on the control where it was (`keyboard_goes_to`). If another app had it, the system gives it back. After a click somewhere else the keyboard stays where that click put it.
- **It closes on Esc and on a click anywhere else.** A click anywhere else is how it loses the keyboard (`after_losing_keyboard`). If no mouse button is down then, another app came to the front and it closes. If one is down, it waits until it's let go: over the panel, that was files dropped on it, and it takes the keyboard back; anywhere else it closes. That's what lets files be picked up in the Finder and dropped on the panel.
- **A click on the icon that closed it doesn't open it again.** The click takes the keyboard away first, which closes it, and for 300 milliseconds the icon's click opens nothing (`may_open`).
- **Files dropped anywhere on it are sent**, like files dropped on the big window. While files are held over it the frame fills and says "Let go to send".
- **A question pushes the row down, and lets it come back up when it leaves.** So whenever that changes, the whole panel takes no press of a mouse button for half a second (`has_moved` and `takes_presses`): a question came, left by an answer or because the phone took it back, made room for the next one, grew by the line that another waits, or opened the panel. Otherwise the second click of a double click on "No thanks" would flip the switch that came up under it, and "Quit" could land on a cross. The panel hears of a button going down before anything in it does, and stops it there. Nothing looks different in that half second: what's under the pointer still lights up, and nothing is dimmed. An answer from the keyboard has the same wait, and counts only for the question that's there (`may_answer`). A yes also has the Files screen's own guard. While the panel is open the bubble doesn't ask. When the panel closes with a question unanswered, the bubble asks.
- **Nobody is sent from the panel to the big window.** When the Remote switch is flipped on, or "Allow" is answered, and macOS doesn't allow it yet, the panel goes to its Remote part, where the line about macOS and its button are (`background::permission_missing`). With the panel closed the big window opens on Remote.
- **The pane is as tall as what it holds**, up to 240, and then it scrolls. Each page has one place that scrolls; after it's drawn the panel reads how tall its rows are (`Panel::region`, `Panel::wants`) and the window follows over 200 milliseconds, or at once under "Reduce motion". So "Settings" and "Quit" can move, and take no press for half a second after they did. An empty Clipboard or Alerts shows the phone and the computer with a note or a bell between them. On Windows the panel keeps the height it opened with, because it opens upwards and the row of icons must not move from under the pointer.
- `background::open_panel(place, cx)` is the one way to open it, for a tray on any system. `PanelPlace::Under(IconPlace)` hangs it from an icon: the screen's number, the middle of the icon from the left and its lower edge from the top, in points. `PanelPlace::Window` makes it a small window of its own, 348 wide, with a bar that the app draws and a cross, wherever the desktop puts it. That one stays until it's closed.
- **The window of its own is never closed by asking for it** (`when_asked_for`). "Open the panel", or a click on the icon, opens it or brings it forward, because it may be behind other windows. Only under the icon does a second click close it. A question that arrives while it's behind others brings it forward too (`Panel::question_came`). GPUI can only do that by giving it the keyboard.
- **A question opens it on Files** (`part_on_opening`), so what was copied and the phone's notifications never come up unasked.
- **Closed with a question in it, it stays closed** (`after_panel_closed`). Under the icon the bubble takes the question over. Where there's no bubble nothing opens by itself: the question waits in the panel and on the Files screen until someone opens one of them, or the phone asks something new. The half second starts again each time the panel opens.

What isn't there: a screen reader isn't told by itself when a question arrives, and after closing the keyboard doesn't go back to the menu bar icon but to the window that had it before. A part has no words for when it's empty. On a failed file there's the reason and nothing to press: "Try again" is in the big window.

### Living without a window

| When | Window | Icon in the menu bar | Icon in the Dock |
|---|---|---|---|
| Started with the computer | None | There, with the panel behind it | Not there |
| Opened by hand | The big window, on its code without a phone | There | There while the window is open |
| The window is closed | None | There | Leaves with the window |
| A question while there's no window | None: the bubble under the icon | There | Not there |
| macOS has hidden the icon | The big window opens for a question | Hidden | Stays, so there's a way back |

The bubble says once where SyncBridge went (`Hint` in `small/bubble.rs`, `say_once` in `background.rs`): "SyncBridge started with your Mac" the first time the computer started it, and "SyncBridge is still running" the first time its window is closed, each with "Click this icon for files, the clipboard, alerts and the remote. Quit is in there too." and "Got it". A click anywhere else takes it away too: the bubble never has the keyboard, so it looks 30 times a second whether a mouse button went down somewhere else. Each is remembered in the settings file once it was really shown, and never comes again. Where nothing says where the icon is, as on Linux, there's no bubble and nothing is said.

## The small windows

Both are in `small/`. Like the app, they live outside their windows: `Running` keeps a `Bubble` and a `Sending`, and each opens and closes its own window. They show files that the Files screen keeps.

### The bubble

Source: `small/bubble.rs`, `background::file_offered`.

When the phone offers a file, `file_offered` decides where it shows up (`where_it_shows`):

1. If the big window is in front and showing Files, the question is already there. Nothing else happens.
2. Otherwise, if the tray says where its icon is, a bubble opens under the icon. The big window stays as it is. If files are taken without asking, the bubble shows the file arriving.
3. Otherwise, the big window opens on Files to ask. If files are taken without asking, there is no question and nothing opens.

Only macOS says where the icon is, so the bubble is macOS-only in practice.

The bubble follows one file: the question, then how far it is with a line that fills up, then where it was saved or why it failed. A new question goes first, because the phone is waiting. After a file was saved it closes in 4 seconds, but not while the pointer is on it. After a no it closes at once. A failure stays until someone clicks its cross or the phone offers something new.

A failure gets up to three lines, because it also says what to do. A file's name gets up to two, and the bubble grows for the second.

The bubble also asks about a web address that the phone offers: "Open (site) from (name)?", the address under it, "No thanks" and "Open". See [A web address from the phone](#a-web-address-from-the-phone).

After a choice from the icon's menu it says how that goes (`Note` in `screens/files/also.rs`), behind anything from the phone: "Asked. Look at (name)", then "It opened on (name)", which closes after 4 seconds, or what went wrong, which stays until its cross is clicked. While the phone rings it has "Stop ringing".

The window is a GPUI `PopUp`, 320 points wide, with no title bar and a transparent background. It does not take the keyboard focus. On macOS the system's own shadow for the window is turned off, because it would show as a frame around the empty strip beside the bubble's tail.

### The sending window

Source: `small/sending.rs`.

Files handed in from outside the app are queued with the Files screen and shown in a window 340 points wide: the phone, one line about how it is going, up to four files before it scrolls, and its buttons. It closes 1.5 seconds after everything has arrived. It opens in front without taking the keyboard from the Finder: GPUI opens it without the focus, and `orderFrontRegardless` puts it in front. macOS itself may still bring SyncBridge forward, as it does for "Open With". On Linux the desktop decides.

| When | Buttons |
|---|---|
| Something is on its way | "Stop", which stops everything that hasn't arrived, and "Hide, keep sending" |
| No phone is paired | "Close" and "Connect a phone", which opens the big window on its code. The files aren't kept |
| Something failed, and the phone isn't away | "Close" and "Try again", which sends only what failed |
| Otherwise | "Close" |

Hidden or closed, the files go on. If one of them fails after that, the window comes back with the ones that failed and the ones still on their way. It doesn't when the big window is in front and showing Files, where the failure can be seen, or when the phone was disconnected.

Right after starting, the phone has not connected yet. The Files screen lets the files wait until it knows more (`presence.rs`), and meanwhile the window says "Looking for (name)". If the phone is away, they fail like any other, and the window says "(name) is away" with "Nothing is kept for later" under it, and offers "Close".

## A web address from the phone

The phone can offer a web address to open here. This computer asks first, like for a file: in the bubble, or under the slot on Files when the big window is in front there, or in the big window where there's no bubble.

- **Only what the link checked is shown and opened.** `WebAddress` in `core` lets through `http` and `https` addresses made of ordinary letters and signs, with a plain host of at most 60 letters and nothing in front of it. So there's nothing in it that can't be seen, that turns the text around, or that only looks like another letter.
- **The question names the site**: the host with its port, in small letters, as a browser shows it (`host_of`). A capital I can't pass for a small L like that. A host in other letters stays as it was checked, like `xn--mnchen-3ya.example`.
- **The whole address is under it**, letter for letter, on as many lines as it takes. One that's longer than 200 letters ends in "…". Its start is never cut, and the host is always whole.
- A yes only counts half a second after the question appeared, as for a file, and only for the address that was on the screen: the answer carries the link's number for that question.
- After a yes the system's own opener gets the checked address (`cx.open_url`). Nothing goes through a shell.
- While the phone controls this computer the question waits, like a file, because the phone's own pointer could say yes.

## Files from outside

Source: `outside/mod.rs`, `outside/service.rs`, `share-extension/`, `bundle-mac.sh`.

Files reach the app from outside its window in five ways. `outside/mod.rs` turns them all into lists of paths on one channel, which `background.rs` reads.

| Way in | Platform | How it works |
|---|---|---|
| "Open With" in the Finder | macOS | `CFBundleDocumentTypes` in the bundle's `Info.plist` names common kinds of file. The system then asks the app to open `file://` addresses |
| Dropping on the Dock icon | macOS | The same entry in `Info.plist` |
| "Send to phone" in the right-click menu | macOS | A macOS Service. `Info.plist` names it under `NSServices`, and `service.rs` registers the object macOS calls with the files on a pasteboard |
| "SyncBridge" in the Share menu | macOS | A share extension. See below |
| Arguments on the command line | Both | `from_arguments`. On Linux this is how a file manager's "Open With" hands files over, through the desktop entry in `assets/linux/` |

The macOS menu entries exist only for the bundled app, not for a program started with `cargo run`.

### The Share menu extension

The macOS Share menu only lists extensions: small programs inside an app, which macOS runs by themselves. SyncBridge's is built from `share-extension/Share.swift` by `bundle-mac.sh`, with `swiftc` and no Xcode project, into `SyncBridge.app/Contents/PlugIns/SyncBridgeShare.appex`.

- It is offered when everything that is shared is a file or a folder, and not for links or text.
- It shows nothing. macOS wants a view, so there is one with no size.
- It never opens the files. It hands their paths to the app as one address, like `syncbridge-send:?file=%2FUsers%2Fmaya%2FBeach%2Ejpg&file=...`, and opens that address with the app it is inside. `Info.plist` registers the `syncbridge-send` scheme for the app, and `shared_paths` in `outside/mod.rs` reads it.
- Any app can open such an address, and a web page can after the browser asked. So what it may name is limited (`allowed` and `may_offer` in `outside/mod.rs`): files and folders that exist, by their full path, at most 100 in one address. Left out are paths with a hidden part, anything in `~/Library`, and `/`, what is right on it, the home folder and every folder that has the home folder in it. Shortcuts are followed first, and where they end up has to pass too. When nothing is left, the sending window says "That can't be sent".
- What is inside iCloud Drive and other cloud folders may be named, although macOS keeps those in `~/Library` (`is_in_the_cloud`). "Send to phone", "Open With" and dropping aren't limited, because those are only used by hand.
- Extensions must be signed and sandboxed. `bundle-mac.sh` signs the extension and then the app without a certificate. That works on the computer it was built on. Giving the app to someone else needs a real certificate.
- It has to be switched on once in System Settings. The Permissions page has a button that opens the page for it.

Known rough edges: the first time the extension is used after a build, macOS can report that it went wrong and flash an empty sheet, though the files still go. macOS decides whether "Send to phone" is at the bottom of the right-click menu or under "Services". On Linux, "Open With" starts a second SyncBridge if one is already running, and that one cannot reach the phone.

## Settings file

Source: `settings.rs`.

A text file named `settings` in the data folder, beside the identity. One choice per line.

| Line | Default | Meaning |
|---|---|---|
| `sync-clipboard yes` or `no` | `yes` | Whether copied text goes both ways by itself |
| `show-alerts yes` or `no` | `yes` | Whether the phone's notifications are shown and listed |
| `allowed (fingerprint)`, then `take-without-asking` and `phone-control-off` where they apply | No such line | One line for each of the last five phones that differ from what every phone starts with: its files are taken without a question, and the remote is on. The words mean what they always meant: a line with `take-without-asking` is a phone whose files are taken without a question, and a line without it is one whose files ask first, so that's how a phone is written down that someone switched it off for. `phone-control-off` means someone switched the remote off for it. A sixth such phone pushes the oldest out, and that one starts anew, with everything on. Older files' `take-without-asking (fingerprint)` still counts, and a plain `yes` counts for no phone |
| `asked-for-control yes` or `no` | `no` | Whether macOS already showed its question about controlling this computer |
| `saw-permissions yes` or `no` | `no` | Whether Permissions came up after the first pairing, in versions before the first start. Only read now, to tell that SyncBridge ran here before |
| `saw-first-start yes` or `no` | `no` | Whether the first start, or what's left of it for someone who updated, was shown and closed with "Done" |
| `saw-start-hint yes` or `no` | `no` | Whether the bubble, or on Windows the icon, said once that SyncBridge started with the computer |
| `saw-close-hint yes` or `no` | `no` | Whether it said once that SyncBridge is still running after its window was closed |
| `firewall-lets-in yes` or `no` | `no` | On Linux: ufw was asked to let SyncBridge through and said that it did. ufw doesn't tell what it lets in, so this is what its line goes by |

Lines the app does not know are skipped, such as `show-in-dock` from an earlier version. The file is written by making a new file and renaming it over the old one.

The line that names a phone counts for that phone only (`restore_what_is_allowed` in `transfers.rs`). It goes by the fingerprint that pairing proved, so the choices come back when the same phone is paired again, also after "Disconnect", and another phone starts with what every phone starts with. A `yes` without a fingerprint, from an earlier version, counts for nobody.

The other choices are about this computer and stay with a new phone. What was copied stays listed too, for its three hours, and isn't sent to a new phone by itself. The files, the alerts and the battery of the phone before are gone.

The data folder is `~/Library/Application Support/SyncBridge` on macOS, `$XDG_DATA_HOME/syncbridge` or `~/.local/share/syncbridge` on Linux, and `%LOCALAPPDATA%\SyncBridge` on Windows. It also holds `identity` and `paired`, and `clipboard`, where a picture waits that goes as a file.

## The login item

Source: `startup.rs`.

"Start with this Mac" ("Start with this computer" elsewhere) is not remembered in the settings file. The system's own entry is what counts, and the switch shows whether that entry is there.

| System | File |
|---|---|
| macOS | A LaunchAgent, `~/Library/LaunchAgents/com.nascent.syncbridge.plist` |
| Linux | An autostart entry, `syncbridge.desktop` in `$XDG_CONFIG_HOME/autostart` or `~/.config/autostart` |
| Windows | No file: a value named `SyncBridge` under `Software\Microsoft\Windows\CurrentVersion\Run` in the registry, in the part that belongs to the person who's logged in (`windows/run_key.rs`). It holds the program in quotes, and `--in-background` |

All of them start the program with `--in-background`, which is the word for "no window", and then no window opens. Without a tray icon the window opens anyway. The file names the program where it is at the moment the switch is flipped. If that program is gone when SyncBridge starts, the file gets the place where it is now (`catch_up`), and until then the switch shows off. A file that isn't there is never made, and debug builds leave it alone.

### In a terminal, and as a service

Started by hand with `--in-background` in a terminal on Linux, it says where it is (`in_a_terminal` in `background.rs`):

```text
$ syncbridge-desktop --in-background
SyncBridge is running without a window.
Looking for Maya's phone on this network.
Its icon is beside the clock. Quit from there, or with Ctrl+C here.
```

Without a tray: "This desktop has no place for SyncBridge's icon," and "so its window is open instead." With no desktop at all, as over a remote shell, it says "SyncBridge needs a desktop to run on, and found none." and "Start it from your desktop session.", and stops (`has_desktop` in `startup.rs`, asked in `main.rs`).

The switch writes the autostart entry, which every desktop follows and which starts SyncBridge when there's a desktop to put an icon on. A program in a folder with a line break or another control character in its name is never written into an entry, on either system (`can_be_written` in `startup.rs`): there it would be a line of its own. The switch then stays off. A user service isn't installed. Whoever wants one can write it, with the program's own path, and switch it on with `systemctl --user enable --now syncbridge.service`. It has to be tied to the desktop session, or it starts too early:

```ini
# ~/.config/systemd/user/syncbridge.service
[Unit]
Description=SyncBridge
PartOf=graphical-session.target
After=graphical-session.target

[Service]
ExecStart=/usr/bin/syncbridge-desktop --in-background
Restart=on-failure

[Install]
WantedBy=graphical-session.target
```

Use the entry or the service, not both: the second SyncBridge can't reach the phone.

## What the computer says about itself

Source: `about.rs`, `app.rs`.

`about::this_computer` builds a `Details` for the phone. What never changes (system, model, chip) is asked once and kept. The rest is asked each time. It runs on GPUI's background executor, because `system_profiler` takes a moment.

| Detail | macOS | Linux | Windows (`windows/system.rs`) |
|---|---|---|---|
| System | `sw_vers` | `/etc/os-release` | `RtlGetVersion`. "Windows 11" from build 22000 on |
| Model | `system_profiler SPHardwareDataType` | `/sys/devices/virtual/dmi/id/product_name` | Not said |
| Chip | `sysctl machdep.cpu.brand_string` | `/proc/cpuinfo` | Not said |
| Memory | `sysctl hw.memsize` and `vm_stat` | `/proc/meminfo` | `GlobalMemoryStatusEx` |
| Battery | `pmset -g batt` | `/sys/class/power_supply/BAT0` or `BAT1` | `GetSystemPowerStatus` |
| Uptime | `sysctl kern.boottime` | `/proc/uptime` | `GetTickCount64` |
| Disk | `df` | `df` | `GetDiskFreeSpaceExW`, for the disk the home folder is on |
| Version | The crate's version | The same | The same |

Windows keeps the model and the chip in the part of the registry that's for the whole computer, which nothing here opens.

`app.rs` sends it when the phone arrives and every 60 seconds while the phone is here.

## Tests with the app behind them

Most tests are about one decision and need no app. Two follow the real app without a window (`testing.rs`): that a new phone never gets what another was allowed, and that the menus hear about every question. macOS only lets an app live on the main thread, so such a test starts the test program again with a home folder of its own. There its inside runs before `main`, and it has to run after GPUI got itself ready, which also happens before `main`. A Mac goes by the order in which the program's pieces first name each of the two places, so `testing.rs` names GPUI's place first, with something that does nothing.

## Trying it without a phone

In debug builds, the Connect screen has a button "Debug: connect a pretend phone". The pretend phone (`pretend.rs`) has a real `Link` of its own, as the phone, on this computer. The files really go over QUIC but never leave the computer. It says yes to everything, also to "Ask Pretend phone" on Alerts, and the Files screen gets a debug button that makes it send something. Its files live in a folder named `syncbridge-pretend` in the system's temporary folder. Nothing about it is saved, so it is gone after a restart.

A firewall can be pretended too, in debug builds on any system, so that Linux's Local network line can be seen and its buttons pressed without a firewall: start the app with `SYNCBRIDGE_PRETEND_FIREWALL=firewalld` or `ufw`. Its password window is two seconds of waiting and then a yes. With `:no` after the name it's a no, and with `:nowindow` the desktop has no password window. No real firewall is asked or changed, and a pretended yes isn't remembered.

The CLI can play the phone too. See [architecture.md](architecture.md#the-cli).

## What is macOS-only

Windows has its own way for four of these, which is said in each line.

| Thing | Why |
|---|---|
| The Dock rule | Only a Mac has a Dock |
| The bubble under the tray icon | Only macOS says where the icon is |
| "Send to phone", "Open With", dropping on the Dock icon, the Share menu | They come from the app bundle's `Info.plist`, a Service and a share extension |
| Not reading the clipboard to see if it changed | Uses the pasteboard's change count. Windows has a count too. Linux has none |
| Following "Reduce motion" | Asks `NSWorkspace` (`ui/motion.rs`), when the app starts and when a window opens or comes to the front. Then nothing glides or repeats, and nothing follows the pointer. Windows is asked about its "Animation effects". Linux isn't asked |
| The remote, and asking about permissions | Uses CoreGraphics, and macOS's own permissions. Windows has `SendInput` and nothing to ask |
| Media keys, the volume and the spot | Use AppKit, CoreAudio and AppKit's own window. See [The remote](#media-keys-the-volume-and-the-spot). Windows presses the media keys too, and has no volume and no spot |
| "Open (site) on my phone" in the icon's menu | Only AppKit says when a menu is about to open |
| A copied TIFF goes as a picture | AppKit turns it into a PNG |
| Skipping what a password manager copied | Uses the `org.nspasteboard.ConcealedType` and `TransientType` marks. Windows has marks of its own. Linux has none |
| Every "Open settings" | Opens a page of System Settings. On Windows, a page of its Settings |
| A transparent title bar on the big window | On Windows the app draws the whole bar itself. On Linux the desktop draws the title bar |

## The Linux half

What exists for Linux:

- `tray/linux.rs`, the tray icon through `ksni`.
- The autostart entry in `startup.rs`.
- The Linux branches of `about.rs`.
- Clipboard watching by comparing the text every half second, without any way to see a password manager's mark (`screens/clipboard/watch.rs`).
- Notifications through the desktop's notification service, which GPUI's `show_system_notification` handles.
- `assets/linux/`: icons in eight sizes and the desktop entry, which takes files with `%F`.
- The data folder under `XDG_DATA_HOME`.
- Quitting when the last window closes if there is no tray.
- The panel as a small window, the richer menu, and what a terminal is told. See [the tray](#the-tray).
- Pictures that are copied here go to the phone, a web address goes in both directions, the cross on a row of Alerts, "Ring my phone" under the phone and in the tray's menu, and the phone's low battery. None of these needs anything of the system that GPUI doesn't already have.

Not on Linux: pictures from the phone, because GPUI's clipboard only writes text there; media keys, the volume and the spot, which the phone isn't offered there; "Open (site) on my phone" in the tray's menu; and the bubble, so what follows a choice from the menu is only said by the menu's own lines.

Two things are known about GNOME: it needs an extension to show a tray icon at all, and under Wayland it leaves the title bar to the app, which draws its own only on Windows.

## The Windows half

The Windows code is checked on the other systems in two ways:

- Everything written for Windows is also built into the tests on the other systems. There `windows/pretend.rs` has a function for each of Windows' own that's used, under the same name, which does what Microsoft's description says as far as the tests need it. So the Windows code is compiled, and its decisions are tried: what `SendInput` is handed for a letter, a click on the icon, the line in the registry.
- Each of Windows' functions and structures is declared by hand, to match the `windows-sys` crate, which Microsoft generates from its own description of Windows. The tests check that each structure is as big as Windows says. `pretend.rs` reads them by counting bytes itself, so a field in the wrong place fails a test.

What exists for Windows:

- `tray/windows.rs`, the icon beside the clock. See [The tray](#the-tray).
- The panel, upwards from the icon. See [The panel on Windows](#the-panel-on-windows).
- `ui/title_bar.rs`, the app's own bar on top of the big window: its mark and name at the left, the three buttons at the right, in the colour of the sidebar. Each part only says what it is (`window_control_area`), and Windows drags the window, closes it and arranges it. Under the pointer the buttons take the sidebar's own hover, also the one that closes. The small sending window has the bar that Windows draws.
- `windows/run_key.rs`, opening with the computer. See [The login item](#the-login-item).
- `windows/system.rs`, what the computer says about itself.
- `remote/windows.rs`, the remote. See [The remote](#the-remote).
- The two lines of Permissions. See [Permissions](#permissions).
- "Animation effects" in Windows' settings, under Accessibility, is followed like "Reduce motion" on a Mac (`ui/motion.rs`).
- The clipboard is only opened when Windows says that it changed (`GetClipboardSequenceNumber`), and never when what's on it is marked as private (`windows/clipboard.rs`). Windows has three such marks, which its own clipboard history goes by: `ExcludeClipboardContentFromMonitorProcessing`, `CanIncludeInClipboardHistory` and `CanUploadToCloudClipboard`. The last two carry a yes or a no. Reading it would mean opening the clipboard, so a clip that has either isn't sent, whatever it says.
- Notifications are what Windows calls toasts, and opening a folder, a file or a web address goes through the shell with the item as one argument. GPUI does both (`show_system_notification`, `open_url`, `reveal_path`, `open_with_system`), so nothing is written for them here.
- A release build opens no black window for text beside the app (`windows_subsystem` in `main.rs`).

### The panel on Windows

A click on the icon opens the panel upwards from it, as what Windows calls a flyout (`PanelPlace::Above` in `small/panel.rs`): against the taskbar, in line with the icon, 12 from the taskbar and from the edge of the screen, with corners of 8 and no tail. It's on the screen that the icon is on, and never off the part of it that the taskbar leaves free, wherever the taskbar is (`above`). Everything in it is the Mac's panel, and the same rules hold: it has the keyboard, Esc closes it, a click anywhere else closes it, and a click on the icon while it's open closes it too. Files can be dropped on it: while the mouse's button is down somewhere else it waits, and when the button is let go over it, it's back (`windows/flyout.rs` asks Windows for the button and the pointer).

- Windows says where the icon is in pixels, and GPUI counts in points. The two are brought together by how wide the icon's screen is in each.
- GPUI can make a window bigger, and then it grows downwards. A panel above the taskbar has to keep its bottom when a question comes, so its window is moved by Windows itself (`flyout::put`). GPUI hands out no handle for a window, so it's found the way the Mac's are: among the app's windows, it's the one that's 320 wide. If that fails, it grows downwards.
- When Windows doesn't say where the icon is, or says something that makes no sense, the panel is a window of its own, as on Linux.
- On Remote, the line under the switch says "Windows has nothing to allow for this".

The hint that SyncBridge is there without a window (`say_once` in `background.rs`) has no bubble to come from on Windows. The icon says it itself, the way Windows lets an icon speak (`Tray::say`): as one of Windows' notifications, with the same two headlines and the same sentence, once each. Windows may hold that back while someone doesn't want to be disturbed, and doesn't tell, so it counts as said once Windows has it.

What isn't there on Windows, and what the app says instead:

| Thing | What happens |
|---|---|
| The bubble | Not built. A question from the phone opens the panel as a window of its own, as on Linux, and what a choice from the menu led to is only said by the menu's own lines |
| The panel from the keyboard | Enter on the icon opens the menu, not the panel: that's how Windows tells it to an icon that's set up the way this one is. "Open SyncBridge" is in the menu |
| A shadow around the panel | The panel's window is exactly as big as the panel, so there's no room to draw one |
| "Send to", then "SyncBridge", in Explorer's right-click menu | Not built. Nothing in the app mentions it |
| "Open with", and files dropped on the program | The files arrive as arguments and are sent. As on Linux, that starts a second SyncBridge if one is running, which can't reach the phone |
| The Share menu | Windows only lists apps that are packaged for the Store |
| Picking folders with "Choose files" and "Send files…" | Windows' picker offers files or folders, never both, and so does Linux's. There the app asks for files (`can_select_mixed_files_and_dirs`), and a folder is dropped on the window |
| Handing over to a SyncBridge that's already running | Not built. Starting the program a second time makes a second icon, and its link can't listen |
| The volume and the spot in the remote | Not built. The phone isn't told that this computer has them, so it doesn't offer them |
| A picture from the phone onto the clipboard | Not offered (`this_computer_can`), so the phone doesn't send one. GPUI puts a picture on the clipboard in the way browsers and newer programs paste from, and not as the plain bitmap that Paint and many others want. Pictures copied here still go to the phone when they're a PNG or JPEG, and "Send as a file" works |
| "Open (site) on my phone" in the icon's menu | Not there, as on Linux: nothing here reads the clipboard when the menu opens. It's offered from the card on the Clipboard screen |
| The window coming in front without taking the keyboard | It doesn't. `raise_window_called` does nothing, as on Linux |
| An icon for the program, in the taskbar and on notifications | The program has none built in: that needs a resource compiler in the build. Windows shows its plain one |
| The model and the chip on the phone's Home | Not said |
| The tests that start the app (`testing.rs`) | They only know how to run before `main` on a Mac and on Linux |

## Not built

- The remote on Linux.
- The line that fills up while a picture goes to the phone: the link doesn't say how far it is.
- Closing a notification in the system's notification centre doesn't close it on the phone: GPUI doesn't ask the system to say so.
- A card for a picture that couldn't be opened. It's dropped without a word.
- "What you can do" doesn't list pictures, web addresses to the phone, ringing, closing a notification or the media keys.
