# Working on SyncBridge

Everyone who works in this repository reads this first: the lead, every subagent, every new session. It holds what must not drift. The details live in the files it points to, so read those instead of guessing.

## What it is

Your Android phone and your Mac, Linux or Windows computer feel like one device. One phone with one computer, on the same Wi-Fi, with no account and no server. `design/GOAL.md` is the whole goal in 16 lines, and it is the judge of every idea: what it leaves out (internet transfers, screen mirroring, calls and SMS, iPhone) stays out. Windows was left out until the owner asked for it on 2026-12-27; it is being built and has not run anywhere yet.

## Where things are

| Read | For |
|---|---|
| `design/GOAL.md` | The goal, the promises, the stages |
| `docs/status.md` | What is done, what was tried, the known gaps and risks |
| `docs/features.md` | How every feature behaves today, with its switches and limits |
| `docs/architecture.md`, `docs/protocol.md` | The pieces, the threads, what goes over the network |
| `design/android/BUILD.md`, `design/desktop/BUILD.md` | Why each app is built the way it is, and its look, motion and words |
| `PRODUCT.md` | Who it is for and how it should feel |
| `DESIGN.md` | The design specification: every ruling with its source (section 0), the flows and every permission, where each feature is found, each screen with its states, the colours, type, spacing and motion, and the open questions for the owner. Pictures and builds are held to it |

Code: `rust/crates/core` (the shared engine, no interface code), `rust/crates/desktop` (GPUI 0.3.0, macOS and Linux, with Windows being added), `rust/crates/mobile` (the UniFFI bridge), `rust/crates/cli` (a test terminal app), `android/` (Kotlin, Jetpack Compose, minimum SDK 31).

## Rules that come from the owner

These were said in so many words. They outrank your own taste.

1. **No made-up data in the app.** A screen with nothing real to show gets a personal, interactive empty screen. Mockups under `design/` may use made-up content.
2. **A picture before the look changes.** A change to how a phone or desktop screen looks or is laid out is drawn first (the scripts in `design/android/` and `design/desktop/` write HTML pages of screens) and waits for the owner's yes. Fixing something that is broken doesn't need a picture.
3. **Nothing that looks machine-made.** Phosphor icons, regular weight, for every small icon in both apps. No status pill with a glowing dot, no small capital labels above sections, no rows of identical cards, no gradient text, no glass for decoration, no coloured stripe down one side of a card.
4. **SyncBridge's own motifs carry the look:** the slanted edge where things pass between the devices, papers, the slot, the lit laptop, violet for "live, or yours to press". The slanted edge is not decoration for every screen.
5. **The owner installs tools and adds libraries.** Don't run installers and don't add a dependency to a build file. If a change needs one, stop and say which, with the exact line and command.
6. **Commit finished, tested pieces as you go**, one piece per commit, a short lowercase first line and a plain body. `main` is the latest, not the stable one: work goes straight onto it, or onto a local branch that is merged into `main` fast-forward and then removed. No other branches are kept on GitHub. `stable` holds the last state the owner calls working, and only he says when it moves. Never push unasked.
7. **Networking is taught, not dumped.** New work in `core/src/net` is written into the project and then explained to the owner one idea at a time. Keep such changes small and say what each one is for.
8. **Closing keeps it running, stopping keeps it stopped.** Swiping the phone app away must not end the connection. Stopping it on purpose must not be undone by anything but opening it. And while the computer is out of range, no repeated notifications.
9. **Plain words everywhere:** in the app, in comments, in notes. Short, and about the person's things ("Take it", "Send up to your Mac"). An error says what happened and what to do next. Use the computer's real name where it fits.

10. **Nothing is implicit.** Every permission either app needs is asked for by the app itself, up front, with one sentence of why, a button that asks or opens the exact settings page, and a line that shows whether it's allowed. Nobody is ever told to go and find a setting. The app guides people through what it can do, with motion that explains, not with text they have to read first.
11. **A feature that shows has to work.** Nothing visible may be a drawing that does nothing, also not in the debug app that goes on the owner's phone.
12. **Improve, don't only restore, and argue from the profession.** A design choice names the published guidance it follows (Material Design 3, Apple's Human Interface Guidelines, Android's and Apple's permission guidance, Nielsen Norman Group, WCAG 2.2). "It looks better" is no argument.

## What the owner has ruled on

These were decided, some of them twice. A picture or a change that goes against one is rejected without discussion. When the owner rules on something new, it's added here in the same piece of work.

| Ruling | Said |
|---|---|
| The phone's Home has no "Send files" and no "Send what's copied" rows. Home is about the computer | Before round 6, and again on 2026-12-26 after round 11 brought them back |
| The phone's Files screen has no labels at the slot or at the papers. Nothing may look cut off there | `BUILD.md`: "one screen with no halves and no labels". Again on 2026-12-26 |
| "Disconnect" is a control that can't be missed, never quiet words | `BUILD.md`: "always visible". Again on 2026-12-26: "feels hidden" |
| Dark mode is not near-black | 2026-12-26: "dark mode is too dark" |
| A list is there at once. No lag while it fills | 2026-12-26, the apps on the Alerts tab |
| The Alerts tab's look is not good enough | 2026-12-26 |
| The remote (trackpad and slides) works | 2026-12-26 |
| No Quick Settings tile | Set aside after round 8 |
| On the phone's empty Files screen there's a drawing of nothing-here-yet, in the app's own motifs. No sentence like "Nothing has moved yet" | 2026-12-26, on round 12 |
| The send button on Files carries its words, "Send files", at the normal size drawn in round 12 | 2026-12-26, on round 12 (question 10) |
| The phone's Alerts tab doesn't list the apps. One row leads to a screen of its own with the apps and a search that filters while typing | 2026-12-26, on round 12 |
| The phone asks the computer for the remote with a button ("Ask (name)") | 2026-12-26, on round 12: "great" |
| Dark is set B of `DESIGN.md` 5.2 in both apps | 2026-12-26, on round 12 (question 1) |
| The desktop is built as round 12 proposes. Nothing on it may be there and not work | 2026-12-26, on round 12 |
| What was allowed for a device is remembered for that device. Reconnecting or pairing the same phone and computer again brings the choices back. A different device starts with nothing allowed | 2026-12-26, after trying round 12 |
| The remote can type: a keyboard button under the click buttons brings up the phone's keyboard, and what's typed appears on the computer | 2026-12-26, after trying round 12 |
| A tap on "Yes, they match" shows at once that it was taken and what it's waiting for | 2026-12-26, after trying round 12 |
| A permission line says "Allowed" when it is. "macOS doesn't tell" is only for what the app truly can't find out | 2026-12-26, after trying round 12 |
| Alerts and the remote are on from the start. Right after pairing the app itself asks for what each needs (reading notifications on the phone, Accessibility on the Mac), so nobody has to find a switch first. Both can be switched off, and that is remembered for the device. "Take files without asking" still starts off | 2026-12-26, after trying round 12: "enabled by default" |
| The licence is MIT | 2026-12-26 |
| `main` is the latest and gets every change; `stable` is the working state; no other branches stay on GitHub. A local branch is merged fast-forward into `main` and removed | 2026-12-27: "main branch isn't going to be the stable. It's the latest ... from next on we push latest changes straight to main" |
| Builds on GitHub start by hand only, once per system for a finished batch of changes | 2026-12-26: "for stuff like this do on main"; 2026-12-27: "how many builds do you want??" and "no need to run the actions" |
| SyncBridge is to work on Windows too | 2026-12-27: "add windows networking and such it works on windows too" |
| These are to be built: opening a link on the other device, media keys in the remote, pictures on the clipboard (5 MB at most), dismissing a notification on either device, sending a screenshot right after it's taken, a timer and a pointer spot for slides, "Ring my phone", and the phone's low battery shown on the computer | 2026-12-27: "lets do others" |
| Not for now: working over the phone's hotspot or a USB cable | 2026-12-27 |
| The phone's Settings has a switch called "Natural scrolling" for which way two-finger scrolling goes in the remote, and pointer speed in three steps | 2026-12-27, on round 13 |
| Media on the phone's Remote tab is drawn as tiles in the manner of quick settings, with volume as a slider | 2026-12-27, on round 13: "sliders for volume and such in stylized quick tile manner" |
| In Slides, a round control is held, and while it's held turning the phone moves the computer's pointer and shows the spot | 2026-12-27, on round 13: "a pointer circle we hold then gyro control the pointer" |
| A question that reaches the phone while SyncBridge is closed opens its short sheet by itself when the home screen is in front. With another app in front it stays a notification. On the computer the bubble under the tray or menu bar icon stays as it is | 2026-12-27: "if no app is open and we are in homescreen ... directly pop up the short menu" |
| Round 13 is built as drawn in `design/android/round13.html` and `design/desktop/round13.html`. On the desktop: previews 48 square, "Send as a file" for a picture that's too big, the bubble says what happened after a menu choice, "Ring my phone" sits under the phone in the sidebar, the phone's battery line turns red at 15%, the pointer spot is a ring, a closed notification's row just leaves, closing in the system's notification centre counts when a person did it, "Clear" stays on the computer, and on Windows the app keeps its own title bar and bubble. No brightness slider | 2026-12-27: "Yes, build it" |
| The computer's app can live in the background without its window: started with the computer it shows no window, and what people need day to day is done from a panel under the menu bar or tray icon, with a row of icons for its parts and Settings and Quit at the bottom | 2026-12-27: "run headless on start ... any features we need to interact happen in system menu", with a picture of another app's panel as the manner |
| The panel under the icon is built as drawn in `design/desktop/round14.html`: the row of icons carries each part's name, "Disconnect" stays in the big window only, the switch is called "Start with this Mac" ("this computer" elsewhere), and on Linux the app starts with the session through an autostart entry, with a user service described in the notes | 2026-12-27, on round 14 |
| "Ring my phone" respects silent: it rings at the ringer's volume, so a silenced phone stays silent. The phone's Settings has a switch, "Let (name) ring this phone", on from the start | 2026-12-27 |
| The phone has three notification channels for what comes from the computer: files, questions (links to open, the alerts question), and ringing | 2026-12-27 |
| Offering a new screenshot works by the person choosing their Screenshots folder once in Android's folder picker. No photos permission | 2026-12-27 |
| The screenshots folder is built as drawn in `design/android/round13.html` sections 6 and 9: a wrong folder is taken and only screenshots in it are offered, and it's switched off with "Remove" on its line, not from the notification | 2026-12-27: "Yes, build it" |
| Each app has "Check for updates". It asks GitHub for the newest release only when someone presses it, never by itself, and that is the one place either app reaches beyond the local network | 2026-12-27: "Yes, add it" |
| SyncBridge is installed and updated from GitHub's releases: `install.sh` fetches the release's own build on a Mac or on Linux. Every app has the version of the `VERSION` file, which is what a release is named after | 2026-12-27 |
| No status pill with a glowing dot, and Phosphor icons only | See rule 3 |

## Rules of the craft

- **Nothing arrives without a yes, nothing leaves the network, nothing is queued for later.** A change that bends one of the promises in `design/GOAL.md` is not a fix.
- **Every state has a screen:** looking, connected, reconnecting, away, offered, moving, failed, empty. A feature isn't done until each one was looked at.
- **Every gesture also has a button.** Touch targets at least 48 dp, text contrast at least 4.5:1, text at twice the size still fits, "Remove animations" turns movement into short fades, and a screen reader can read every state.
- **Motion says what changed and nothing else.** Springs that can turn around halfway, 150 to 250 ms for ordinary changes, nothing moving at rest.
- **One vocabulary.** The same thing looks and is worded the same on the phone and on the computer. Reuse `ui/` in each app before drawing something new.
- **Notes follow the code.** When behaviour changes, the matching lines in `docs/` and the `BUILD.md` change in the same piece of work, and `docs/status.md` only says "tried" when someone tried it.

## One word for each thing

Both apps use these, exactly. If a screen needs a word that isn't here, look at how the other app says it first.

| Thing | Words |
|---|---|
| The feature that shows the phone's notifications on the computer | **Alerts** (tab, sidebar row, screen title). The things themselves are "notifications" |
| A file is offered | **Take it** and **No thanks** |
| Comparing the pairing number | "Does (name) show (number)?" with **Yes, they match** and **No** |
| A file waiting its turn | **Up next** |
| A file reached the other device | **It arrived** |
| A file was saved here | **Saved in Downloads/SyncBridge** on the computer, **Saved in Download/SyncBridge** on the phone |
| The other device isn't reachable | **(name) is away**, and where there's room: "Nothing is kept for later" |
| Still trying to reach it | **Looking for (name)** |
| Forgetting the other device | "Disconnect (name)?" with **Disconnect** and **Stay connected** |
| Emptying a list | The word **Clear** |
| Showing where a file went | **Show** |
| Sending again | **Try again** |

## Building and trying

- Rust: `cd rust && cargo check`, `cargo test -p <crate>`. The link and engine tests use the real ports, so run the core and mobile tests one after the other, with SyncBridge and the emulator closed.
- Desktop: `cargo run -p` the desktop crate. In debug builds a pretend phone can be connected, so screens can be seen without a phone.
- Android: `cd android && ./gradlew :app:assembleDebug --offline`. The debug app has a pretend computer behind "Try". `rust/crates/mobile/build-android.sh` rebuilds the engine for the phone.
- A real phone or the emulator: pair by code link over adb, with a small program on `syncbridge-core` playing the computer. With two devices attached, set `ANDROID_SERIAL` on every `adb` call. On the owner's real phone, look at its state first, because pairing with a stand-in replaces their pairing, and tidy up afterwards.

## Safety: the owner's computer, phone and code

These hold for everyone, with no exceptions for convenience. `.claude/settings.json` blocks the worst commands outright; these rules cover what a list of commands can't.

**The computer**
- Work only inside this repository and the scratch folder you were given. Read nothing in `~/.ssh`, keychains or signing keys, and write nothing in the home folder, `~/Library` or the system.
- No `sudo`, no installers, no downloads, no changes to system settings, login items, permissions or other apps. Stop only programs you started, by their process id.
- **The real SyncBridge data is off limits:** `~/Library/Application Support/SyncBridge` holds the owner's identity and pairing. To run the desktop app or anything on `syncbridge-core`, start it with `HOME` set to a folder in the scratch space, so it makes an identity of its own and saves into its own Downloads. Never press Disconnect, pair, or flip "Start with this Mac" in an app that runs on the real home folder.
- Don't run `build.sh`, `install.sh` or `bundle-mac.sh` unless your task says so: they register the app with macOS.

**The phone**
- Only the lead uses `adb`. Never uninstall the app, clear its data, reboot a real phone, or change its settings. Installing over the top keeps the data and is the only install allowed.
- On the owner's real phone, look first and leave it as it was: the same pairing, no test files left in `Download/SyncBridge`.

**The code**
- Delete nothing with `rm`. A file that should go is removed with `git rm`, so it can come back. No `git reset --hard`, `clean`, `restore`, `rebase`, force anything, or pushing.
- Builders don't commit. The lead reads every change, runs the checks, and commits it as its own piece, so any one piece can be undone alone.
- **Never weaken a check to make something pass:** not a test, not a size limit, not the question before a file is taken, not the path cleaning in `receive.rs`, not a fingerprint or checksum comparison. If a check is in the way, say so and stop.
- Anything that takes input from outside is hostile until checked: bytes from the network, a `syncbridge://` or `syncbridge-send:` address, a file or text shared by another app, a notification's contents. A length is checked before memory is set aside, a path is cleaned before it is opened, and nothing from outside is passed to a shell.
- Nothing new leaves the device: no logging of clipboard text, file names, notification text or keys, and no new network destination. The one destination outside the local network is GitHub, asked for the newest release when someone presses "Check for updates", and never by itself.
- No secrets, keys or personal details in code, comments, tests or commit messages.
- A change to `core/src/net`, to an exported Android component, to the manifest, to an `Info.plist` or to anything that opens files from outside gets a second reader for security before it is committed.

## When several agents work at once

- **One writer per set of files.** Your task names the files you may change. Anything else you want changed goes in your report, not in the code.
- **One agent builds at a time.** Only the agent whose task says so runs `cargo` or `gradlew`; they lock and they use the real ports.
- **Say what you saw, not what you expect.** Every finding names a file and line and quotes what is there. Mark each claim as read in the code, run, or guessed. "Not checked" is a fine answer.
- **Stay inside the task.** No tidying next door, no new abstractions, no files nobody asked for.
- **Report in plain prose,** worst first, and end with what you didn't get to.
- **Read the rulings before you start, and check your result against them before you report.** Your report says, for each ruling your work touches, how it holds.
- **Done means shown.** "Built" with nothing to show for it doesn't count: a test that failed before and passes now, a picture, or the exact steps the owner can follow to see it.
- **Build in the repository's own folders.** No copies of the project elsewhere: they filled the owner's disk. Scratch space is for small scripts and notes only.
- **Don't decide what the owner hasn't.** Where a ruling doesn't cover something that shows, make the picture and say what the choice is. Don't build it on your own taste.
