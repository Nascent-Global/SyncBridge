# The desktop app

The desktop app is `rust/crates/desktop`, written in Rust with GPUI 0.3.0. It runs on macOS and Linux. It does not run on Windows: `core` is Unix-only, and the tray module exists only for macOS and Linux.

The notes say the app was tested on macOS. They list trying it on Linux as still to do, and say of the Linux half of `about.rs` that it was never run. Treat every Linux code path on this page as untested.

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
| `alerts.rs` | Shows a notification from the phone as a system notification |
| `settings.rs` | The choices remembered between runs, in a small text file |
| `startup.rs` | Opening SyncBridge when the computer starts |
| `outside/` | Files handed in from outside the app. `mod.rs` turns every way in into paths on one channel. `service.rs` is the macOS Service |
| `tray/` | The icon in the menu bar or system tray. `mac.rs` and `linux.rs` |
| `small/` | The two small windows. `bubble.rs` hangs under the menu bar icon. `sending.rs` shows files handed in from outside |
| `screens/` | One screen per feature. See below |
| `sidebar/` | The column on the left. See below |
| `ui/` | Shared pieces: buttons, switch, progress line, icon, QR code, the phone and laptop drawings, motion helpers and "Reduce motion", the area a window is dragged by |
| `assets.rs` | Builds the icons and artwork into the program, so nothing ships beside it |
| `theme.rs` | Colours and sizes. There is one theme, `light()` |
| `pretend.rs` | A phone that lives inside the app, for trying transfers without a real one. Debug builds only |

Beside `src/`:

| Path | What it is for |
|---|---|
| `assets/icons/`, `assets/art/` | SVG icons and drawings from Phosphor Icons. To add an icon, put the `.svg` in `assets/icons/` and add its path to the list in `assets.rs`. A few aren't in that list, because only the mockup scripts in `design/` draw them |
| `assets/tray.png`, `assets/tray-linux.argb` | The tray icon for each system |
| `assets/syncbridge.icns`, `assets/linux/` | App icons, and the Linux desktop entry. `branding/export.sh` regenerates the icons |
| `share-extension/` | The macOS Share menu extension: `Share.swift`, `Info.plist`, `sandbox.entitlements` |
| `bundle-mac.sh` | Puts the program, the `Info.plist` and the share extension together as `SyncBridge.app` |

## Screens

`screens/mod.rs` has the list of screens (`Screen`), the pane beside the sidebar, and the header every screen shares.

| Screen | Folder | Shown when | What it does |
|---|---|---|---|
| Connect | `screens/connect/` | No phone is paired | Shows the QR code (`code.rs`), lists phones on the network (`nearby.rs`), draws the signal (`radar.rs`), and runs the pairing sessions (`mod.rs`) |
| Files | `screens/files/` | A phone is paired | Send and Receive share one picture with a slanted edge between them. `mod.rs` decides where the edge goes, `send.rs` and `receive.rs` draw the sides, `item.rs` draws one file, `presence.rs` knows if the phone is here |
| Clipboard | `screens/clipboard/` | A phone is paired | One list of cards. `watch.rs` notices new copies. `empty.rs` is the empty screen |
| Alerts | `screens/notifications/` | A phone is paired | Lists the notifications that arrived on the phone, newest first. The code still calls it `Notifications` |
| Settings | `screens/settings/` | A phone is paired | The choices, in groups |

Trackpad and Slides are not in the list. `Screen::FEATURES` holds Files, Clipboard and Alerts, and a comment says the other two come back once they do something.

### What lives in the Files screen

`screens/files/transfers.rs` is the part of the Files screen that is not about drawing. It:

- starts and holds the `Link` (`start_link`), and starts over when the phone changes (`set_phone`);
- polls the link every 40 milliseconds while something moves, every 200 milliseconds while the phone is here, and once a second while it is away (`check`, `pause`). For 15 seconds after the computer started, woke up, changed networks or opened its window it stays at 200 milliseconds, because the phone may be back any moment;
- turns `LinkEvent`s into changes on its list of transfers, or into GPUI events for other screens (`handle`);
- sends one file at a time, in the order they were added (`send_next`), answers offers (`answer`), stops and retries transfers;
- marks everything unfinished as failed before it lets go of a link (`give_up`), so nothing asks a question nobody can answer;
- sends clips and details for the other screens (`send_clip`, `send_details`), because everything shares the one link. `ClipReached` says that the phone has a clip, and `ClipNotSent` why it hasn't.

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
| This computer | "Open when the Mac starts", or "Open when the computer starts" on Linux | The system's own entry. See [the login item](#the-login-item) |
| With the phone | "Sync the clipboard" | The Clipboard screen |
| With the phone | "Show alerts on this computer" | The Alerts screen |
| With the phone | "Take files without asking" | The Files screen |
| Files | Where received files are saved, with a "Show" button | Fixed: `Downloads/SyncBridge` |
| About | The version, the name this computer shows as, and "Disconnect" | Nothing to keep |

The computer's name is asked for once, when the screen is made, and the login item each time the screen is opened. Nothing is read or started while drawing.

Most switches belong to another screen, which also keeps them. Settings holds those screens and watches them, so a switch flipped in either place shows in both.

## The sidebar

`sidebar/` is one flowing column.

| File | What it draws |
|---|---|
| `mod.rs` | The column, and the highlight that glides from one row to the next |
| `header.rs` | Room for the window buttons, and a place to drag the window from |
| `device.rs` | The phone: its drawing, its name (or "Looking for (name)", or "(name) is away"), its battery, and "Disconnect" |
| `nav.rs` | The rows: Files, Clipboard and Alerts at the top, Settings at the bottom. The number beside Alerts counts what came since someone last looked |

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

| | macOS (`tray/mac.rs`) | Linux (`tray/linux.rs`) |
|---|---|---|
| Made with | AppKit's status item, through `objc2` | The `ksni` crate |
| Menu | A status line, "Open SyncBridge", "Quit SyncBridge" | The same |
| Says where the icon is | Yes, unless macOS hides it because the menu bar is full | No |
| Can come and go while running | No | Yes, when the panel stops, or starts after SyncBridge. The app is told, and opens the big window if the icon went and none is open |

The status line reads "Connected to (name)", "Looking for (name)", "(name) is away" or "No phone yet" (`update_tray` in `background.rs`).

On Linux, if the desktop has nowhere to show the icon, as on GNOME without an extension, closing the window quits the app, so that it never runs where nobody can find it (`set_can_hide`). If a panel shows up later, the icon does too, and from then on closing the window keeps the app running. When SyncBridge starts before the panel at login, the window opens.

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

The window is a GPUI `PopUp`, 300 points wide, with no title bar and a transparent background. It does not take the keyboard focus. On macOS the system's own shadow for the window is turned off, because it would show as a frame around the empty strip beside the bubble's tail.

### The sending window

Source: `small/sending.rs`.

Files handed in from outside the app are queued with the Files screen and shown in a window 340 points wide: the phone, one line about how it is going, up to four files before it scrolls, and "Stop". It closes 1.5 seconds after everything has arrived.

Right after starting, the phone has not connected yet. The Files screen lets the files wait until it knows more (`presence.rs`), and meanwhile the window says "Looking for (name)". If the phone is away, they fail like any other, and the window says "(name) is away" with "Nothing is kept for later" under it, and offers "Close".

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
- It has to be switched on once in System Settings. `design/desktop/BUILD.md` has the steps and two `pluginkit` commands for checking.

Known rough edges, from the notes: the first time the extension is used after a build, macOS can report that it went wrong and flash an empty sheet, though the files still go. macOS decides whether "Send to phone" is at the bottom of the right-click menu or under "Services". On Linux, "Open With" starts a second SyncBridge if one is already running, and that one cannot reach the phone.

## Settings file

Source: `settings.rs`.

A text file named `settings` in the data folder, beside the identity. One choice per line.

| Line | Default | Meaning |
|---|---|---|
| `sync-clipboard yes` or `no` | `yes` | Whether copied text goes both ways by itself |
| `show-alerts yes` or `no` | `yes` | Whether the phone's notifications are shown and listed |
| `take-without-asking yes` or `no` | `no` | Whether files from the phone are taken without a question. It is switched off again when the phone changes |

Lines the app does not know are skipped. That is also what happens to `show-in-dock`, from when the Dock was a switch. The file is written by making a new file and renaming it over the old one.

The data folder is `~/Library/Application Support/SyncBridge` on macOS, and `$XDG_DATA_HOME/syncbridge` or `~/.local/share/syncbridge` on Linux. It also holds `identity` and `paired`.

## The login item

Source: `startup.rs`.

"Open when the Mac starts" is not remembered in the settings file. The system's own file is what counts, and the switch shows whether that file is there.

| System | File |
|---|---|
| macOS | A LaunchAgent, `~/Library/LaunchAgents/com.nascent.syncbridge.plist` |
| Linux | An autostart entry, `syncbridge.desktop` in `$XDG_CONFIG_HOME/autostart` or `~/.config/autostart` |

Both start the program with `--in-background`, and then no window opens. Without a tray icon the window opens anyway. The file names the program where it is at the moment the switch is flipped. If that program is gone when SyncBridge starts, the file gets the place where it is now (`catch_up`), and until then the switch shows off. A file that isn't there is never made, and debug builds leave it alone. The notes say logging in with the LaunchAgent in place has not been tried.

## What the computer says about itself

Source: `about.rs`, `app.rs`.

`about::this_computer` builds a `Details` for the phone. What never changes (system, model, chip) is asked once and kept. The rest is asked each time. It runs on GPUI's background executor, because `system_profiler` takes a moment.

| Detail | macOS | Linux |
|---|---|---|
| System | `sw_vers` | `/etc/os-release` |
| Model | `system_profiler SPHardwareDataType` | `/sys/devices/virtual/dmi/id/product_name` |
| Chip | `sysctl machdep.cpu.brand_string` | `/proc/cpuinfo` |
| Memory | `sysctl hw.memsize` and `vm_stat` | `/proc/meminfo` |
| Battery | `pmset -g batt` | `/sys/class/power_supply/BAT0` or `BAT1` |
| Uptime | `sysctl kern.boottime` | `/proc/uptime` |
| Disk | `df` | `df` |
| Version | The crate's version | The same |

`app.rs` sends it when the phone arrives and every 60 seconds while the phone is here.

## Trying it without a phone

In debug builds, the Connect screen has a button "Debug: connect a pretend phone". The pretend phone (`pretend.rs`) has a real `Link` of its own, as the phone, on this computer. The files really go over QUIC but never leave the computer. It says yes to everything, and the Files screen gets a debug button that makes it send something. Its files live in a folder named `syncbridge-pretend` in the system's temporary folder. Nothing about it is saved, so it is gone after a restart.

The CLI can play the phone too. See [architecture.md](architecture.md#the-cli).

## What is macOS-only

| Thing | Why |
|---|---|
| The Dock rule | Only a Mac has a Dock |
| The bubble under the tray icon | Only macOS says where the icon is |
| "Send to phone", "Open With", dropping on the Dock icon, the Share menu | They come from the app bundle's `Info.plist`, a Service and a share extension |
| Not reading the clipboard to see if it changed | Uses the pasteboard's change count |
| Following "Reduce motion" | Asks `NSWorkspace` (`ui/motion.rs`), when the app starts and when a window opens or comes to the front. Then nothing glides or repeats, and nothing follows the pointer |
| Skipping what a password manager copied | Uses the `org.nspasteboard.ConcealedType` and `TransientType` marks |
| "Open settings" when local network access was refused | Opens a macOS settings page |
| A transparent title bar on the big window | Elsewhere the desktop draws the title bar |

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

What the notes say about it: it is still to be tried. They also expect two problems. GNOME needs an extension to show a tray icon at all. GNOME on Wayland does not draw a title bar, so SyncBridge will need its own there.

## Not built

- Dark mode. The notes list it as later work, and `theme.rs` has only a light theme.
- Trackpad and Slides screens. Their icons are in `assets/icons/` for the mockup scripts in `design/`, and aren't built into the program. The notes say they need Accessibility permission on macOS.
