# Status

This page says how far SyncBridge is: what is done and was tried, what is built but untested, what is not built, and the known gaps and risks. The sources are the code and the notes in `design/desktop/BUILD.md` and `design/android/BUILD.md`. "Tried" always means the notes say so.

For how each feature behaves, see [features.md](features.md).

**Round thirteen, in one paragraph.** Pictures on the clipboard, a web address opened on the other device after a yes, "Ring my phone", closing a notification from the computer, a screenshot offered right after it was taken, and in the remote media keys, the volume, the pointer spot, "Hold to point" and a timer for slides. All of it is built, and its unit tests pass: 175 in the engine, 26 in the phone's bridge, 206 on the phone and 189 on the desktop, all run on 2026-12-27. **Nothing of it has been tried on a phone, on an emulator or on a Mac's screen.**

## Platforms

| Platform | State |
|---|---|
| Android | Supported. Minimum SDK 31. Tried on an emulator, and partly with a real phone |
| macOS | Supported. The notes say the desktop app was tested with GPUI 0.3.0 on macOS |
| Linux | The desktop app compiles on GitHub's Linux machine (Ubuntu 22.04): the build of `main` on 2026-12-26, with round twelve in it, went through. Release v0.1.0 has a Linux download. It has never been started on a Linux desktop, and the Linux half of `about.rs` was never run. The desktop's round thirteen has not been built for Linux |
| Windows | Built, never started. `design/GOAL.md` names Windows. On GitHub's Windows machine the engine, the command line tool and the desktop app build, and a download with `SyncBridge.exe` is packed (2026-12-27, run 52074596079). The desktop app has a tray icon with the panel opening upwards from it, starting with the computer through the person's own Run key, the remote through `SendInput`, a Permissions page and its own title bar. Left out there for now: pictures on the clipboard, the volume, the pointer's ring, the bubble, Explorer's "Send to", a single running copy and the program's own icon. All of it was written without a Windows compiler and has never run on a Windows computer |
| iPhone | Not supported. `design/GOAL.md` leaves it out |

## The stages

From `design/GOAL.md`:

1. **Connected**: pairing, files, share menu, reconnecting in the background. The goal marks this stage as "being built".
2. **Shared**: clipboard and alerts, on both apps.
3. **In control**: trackpad and slides, on both apps.
4. **Public**: licence, Play Store and F-Droid, setup help for phone brands that stop background apps.

Where the code is:

| Stage | State |
|---|---|
| 1. Connected | Built on both apps. Still open: trying it on real phones with battery savers, on the phone's hotspot and on Linux, and the items under "Known gaps" |
| 2. Shared | Clipboard text is built on both apps. The phone's notifications are built on both apps, with a switch for each app, and reach a Mac from a real phone. The computer can ask the phone to show them: the phone's side was tried on an emulator, the desktop's "Ask (phone)" is built, not tried. Round thirteen added pictures on the clipboard and closing a notification from the computer, on both apps: built, not tried. Closing one in the Mac's Notification Centre is not built |
| 3. In control | The remote is built on both apps and in the engine. Tried from a phone on an emulator to a stand-in computer. The desktop has a Remote screen with a row in the sidebar: built, not tried. Round thirteen added media keys, the volume and the pointer spot (a Mac only), and on the phone Media, "Hold to point", the slides timer, "Natural scrolling" and the pointer speed: built, not tried. Still open: a real Mac moving its pointer, and Linux |
| 4. Public | The licence is MIT, in `LICENSE` at the top of the repository. Release v0.1.0 is on GitHub as a pre-release, published on 2026-12-26, with downloads for Android (`SyncBridge-android.apk`), Mac (`SyncBridge-mac-arm64.zip`) and Linux (`SyncBridge-linux-x86_64.tar.gz`). It is from before round thirteen. Play Store, F-Droid and setup help for phone brands are not started |

Round thirteen also added things the stages don't name: a web address opened on the other device, "Ring my phone", a screenshot offered from the phone, and the phone's low battery said on the computer. All built, none tried.

The goal also makes promises: one phone with one computer, pair once, works while closed, nothing arrives without your yes, no account, no server, nothing leaves the network. [privacy-and-security.md](privacy-and-security.md) says how the code stands against them.

## Done and tried

| What | Tried on |
|---|---|
| Pairing with a code | An emulator, against a stand-in computer |
| A file each way | An emulator against a stand-in computer, and a real phone over Wi-Fi |
| Finding the phone again after its address changed | A real phone that moved between the two bands of one router |
| A folder from the computer to the phone, and a second one becoming "Trip (2)" | A real phone running Android 16, over Wi-Fi |
| Sharing into the phone app from a cold start | An emulator |
| "Take it" on the phone's notification | An emulator |
| Coming back after the phone restarted | An emulator |
| The computer going away | An emulator |
| Reading the desktop's stylised QR code, also tilted and noisy | Unit tests of the code reader |
| Pairing a real phone with a real Mac | Done by the owner. Whether by code or by number isn't recorded |
| Copied text from the computer to the phone | A real phone and a Mac |
| The bubble under the menu bar icon asking about a file from the phone | A real phone and a Mac. A faint frame around it was fixed afterwards, and the fix has not been seen |
| The phone's notifications reaching the computer, the Alerts tab's main switch, and "Only while this phone is locked" holding them back while the phone is in use | A real phone and a Mac, with notifications posted over adb. The Mac's log showed each one delivered, without a banner |
| "SyncBridge" in the Mac's Share menu | Reported working on a Mac, once switched on in System Settings |
| The remote, from the phone to a stand-in computer: asking and both answers, moving, tapping, a click held for five seconds, slides and the volume keys, a stop from the computer, the screen going off | The same emulator, on 2026-12-26. Not tried: a real Mac, where the pointer has to move and macOS has to allow it |
| Staying connected after the app was swiped away; staying stopped after a force stop, "Stop" in the list of active apps, and a killed process; opening it again; and the notification staying away and unchanged while the computer comes and goes | The same emulator, on 2026-12-26. Not tried on a phone maker's own list of background apps, which may leave other words behind |
| "Send what I copied" on the phone's quiet notification, also for text that came from the computer; starting it from outside, which Android refused; and a code that fails while a computer is paired | The same emulator and stand-in, on 2026-12-26. Not tried: the locked phone, a picture, a password |
| Pairing through a link with the new question, a file to the phone and opening it, copied text to the phone, a notification arriving, being updated and leaving again, and disconnecting from either side with the phone app open and closed | An emulator (Android 16) against a stand-in computer, on 2026-12-26 |
| Round twelve on the phone: dark set B on every tab, Home with the "Disconnect" button, the drawing on an empty Files, "Send files", the Alerts tab, the page with the apps and its search (matches, and "No app called …"), and Clipboard's empty screen | An emulator (Android 16) on 2026-12-26, with the debug app's pretend computer or a stand-in computer built on the engine. Not tried: a real phone, larger text, TalkBack |
| The phone's Permissions page, after pairing and from Settings, and Home's card while something isn't allowed | The same emulator, on 2026-12-26. Not tried: a real phone |
| The computer asking for the phone's alerts. With the app open: "No thanks" gives a 30 second wait, and asking again too soon shows nothing. With the app swiped away: the question is in a notification, "Allow" there switches alerts on, and the computer hears yes | The same emulator, on 2026-12-26. Not tried: "Allow" leading to Android's page for notification access, because the emulator already had access. Not tried: a real phone |
| The remote's pad opening when the computer allows it, and the line of help after a first file | The same emulator, on 2026-12-26. Not tried: a real phone |

## Built, and not tried or not recorded as tried

| What | What the notes say |
|---|---|
| Pairing by comparing a number | No test recorded |
| Copied text from the phone landing on the computer's clipboard | It didn't at first. That was fixed, and no test is recorded since |
| One app switched off on the page behind "Apps" holding its notifications back, and notifications passing while the phone is locked | No test recorded |
| Details each device tells about itself | No test recorded. The Linux half was never run |
| The phone's battery in the computer's sidebar | No test recorded |
| The small sending window, "Send to phone" and "Open With" on a Mac | "Built, not looked at yet" |
| The desktop's Clipboard cards, Notifications list, grouped Settings and shorter sidebar | Built from an approved picture. Nobody has seen them on a screen |
| The computer finding the phone and asking to pair | Unit tests go the whole way on one computer. Not tried with a phone: an emulator can't be found over multicast |
| The desktop's side of disconnecting and of notifications that are gone | Tried with the pretend phone only |
| Round eleven on the desktop: dark mode, the looks of controls, the keyboard, "Open" on web addresses, the line about banners, and hiding the sending window | Driven by simulated keys with the pretend phone, and the contrast of listed colour pairs is tested. Nobody has seen it on a screen. Not tried on Linux |
| On the desktop: the bubble for files taken without asking, "Looking for" the phone, the words for errors, the limits on `syncbridge-send:` addresses, putting a damaged list of phones aside, the login item following the app, and "Reduce motion" | Unit tests cover the decisions. Nobody has seen them on a screen |
| The Dock icon coming and going with the window | Not seen |
| On the phone: the computer's details on Home, telling the computer its battery | Built and compiled. The phone app with them had not been installed on a phone when this was written |
| Building on Linux with `build.sh`, and its `install.sh` | The installer was tried in a pretend home folder on a Mac, never on Linux. `build.sh` was never run on Linux. GitHub's Linux machine builds the app with `cargo build` and puts the same folder together |
| Starting at login on a Mac | "Not tried yet: logging in with the LaunchAgent in place" |
| Everything on Linux: tray, autostart, notifications, clipboard watching, "Open With" | It compiles on GitHub's Linux machine. It has never been started on a Linux desktop |
| The phone's own hotspot as the network | Meant to work, not tried |
| Real phones with battery savers | Not tried |
| A question opening in its sheet by itself over the home screen, and staying a notification over another app, with "Usage access" | Built on 2026-12-27. Unit tests cover the decision. Not tried on a phone |
| On the phone's Permissions page: Android no longer asking after two refusals, "Run in the background", and "Start by itself" on a phone maker's own page | Built, not tried. Unit tests cover what each line says. The line for the maker's page is only there on phones whose maker is known to have one |
| On the phone: "Allow" on the computer's question about alerts opening Android's page for notification access | Built, not tried: the emulator already had access |
| Round twelve on the phone with larger text and with TalkBack, and all of it on a real phone | Not tried |
| Round twelve on the desktop: dark set B, the Remote screen and its row in the sidebar, the Permissions page and "What you can do", "Disconnect" as a button, "Send files…" in the menu bar icon's menu, Settings without a phone, file rows with "Show", and "Ask (phone)" on Alerts | Built, not tried. Its unit tests pass (137). Nobody has seen any of it on a real screen. It compiled on GitHub's Linux machine on 2026-12-26, and was never started there |
| Either device asking the other, and each telling the other whether alerts are on and whether the remote is allowed | Unit tests in the engine go the whole way on one computer. The phone's side was tried on an emulator. The desktop's side: built, not tried |
| Typing through the remote, alerts and the remote on from the start, choices remembered per device, the screen after "Yes, they match", and the Share menu line that says "Allowed" | Built on 2026-12-26 and put on the owner's phone and Mac for him to try. Unit tests that stay inside one process pass (149 on the desktop, 140 on the phone, three for typing in the engine). The tests that use the network were not run for this, and no second reader for security saw the typing on the Mac |
| The engine's round thirteen: a web address offered and answered, pictures, closing a notification, ringing, what each device can do, and media keys, the volume and the spot in the remote | 175 unit tests in the engine and 26 in the phone's bridge passed on 2026-12-27. The ones that use the network go the whole way on one computer. Not tried between a phone and a computer |
| The phone's round thirteen: pictures on the clipboard both ways through the provider, the computer's question about a link and "Open on my computer", ringing that respects silent with its switch, a notification closed from the computer, the three channels, the screenshot offered from a chosen folder, Media, "Hold to point", the slides timer, "Natural scrolling" and the pointer speed | 206 unit tests passed on 2026-12-27. Nothing of it has been seen on a phone or an emulator. Not tried at all: Android's file picker and the folder's grant, the provider with a real app that pastes, the ringtone and Do Not Disturb, the gyroscope, the channels on a phone that had the old ones |
| The desktop's round thirteen: pictures on the Clipboard screen, the question about a web address and "Open on my phone", "Ring my phone", the phone's low battery, media keys and the volume, the ring around the pointer, the cross on rows of Alerts | 189 unit tests passed on 2026-12-27. The app wasn't started, so nobody has seen any of it on a screen. `design/desktop/BUILD.md` lists what to look at first: the spot over a slide show in full screen and on two screens, and whether a click under it lands. Not built for Linux |
| The engine on Windows: its own folders and name, file names from the phone made safe for Windows, and the one network Windows would use by itself | The rules for names have unit tests that run on any computer. The engine passes `cargo check` on GitHub's Windows machine. Nothing has run on Windows |
| Release v0.1.0 on GitHub: the downloads for Android, Mac and Linux | Published on 2026-12-26 as a pre-release. No test of the downloads is recorded. The Linux one was never started |
| Release builds: the phone app signed with a key in `android/signing/`, which is not in git, and the Mac app | Built on 2026-12-26. The phone's signature verifies. The first release APK stopped at startup on the owner's phone: the shrinker had moved a library class out of its package. With the shrinker off (44 MB instead of 21) it starts there. Nothing past the first screen was tried in a release build |
| "Send to Mac" over selected text | No test recorded |
| On the phone: the question before a `syncbridge://` link is used, and refusing a code that points outside the local network | Built and compiled. The address check has unit tests. On an emulator (Android 16), a tap right after the link opened did nothing, a second link started the wait again, and a public address was refused. Not tried on a real phone |
| On the phone: emptying the list of files when pairing replaces the computer | Built and compiled. Not tried on a phone |
| On the phone: the offer sheet opening once for each offer, taking away an earlier run's notifications at start, and the quiet channels for copied text and saved files with one notice that counts them | Built and compiled. Not tried on a phone |
| On the phone: opening files beside the engine's thread, "No room for it", deleting the hidden entry when saving fails, and clearing an earlier run's unfinished entries at start | Built and compiled. Not tried on a phone |
| On the phone: the phone's own sentences for failures, and "Share it again from the app it came from" | Built and compiled. Not tried on a phone |
| On the phone: the app's name on a notification taken from the notification itself | Built and compiled. Not tried on a phone |
| Round eleven on the phone: Home with something to do, the question about a file with its whole name, opening received files and web addresses, why sending is off, "SyncBridge couldn't start", larger text, screen readers and "Remove animations" | Built and compiled. Unit tests for addresses, files that install something, and phones that start apps by themselves. Looked at on an emulator (Android 16) with the pretend computer, light and dark. Not tried: opening a real file, larger text, a screen reader, a narrow phone, a real phone |
| On the phone: both preference files left out of backups | Built and compiled. No restore was tried |

## Not built

- Sending a folder from the phone.
- The Quick Settings tile on the phone, for sending what is copied without opening the app. Its picture exists and it is set aside.
- Answering a notification from the computer.
- Closing a notification in the Mac's Notification Centre so that it closes on the phone. GPUI 0.3.0 has no way to hear of it.
- A line that fills up while a picture goes across the clipboard. The link doesn't say how far it is.
- On the computer: a card for a picture that couldn't be opened, and round thirteen in "What you can do".
- The remote on Linux, and with it media keys, the volume and the pointer spot.
- A title bar of SyncBridge's own for GNOME on Wayland, which the notes expect to be needed.
- Trying the desktop app on a Windows computer. It builds there and has never been started. What only a real machine can settle: whether the lock check can read what it needs (if not, the remote never starts), whether Windows drops injected input behind its lock and its administrator prompts, and whether notifications show for a program that isn't installed from the Store.
- iPhone, transfers over the internet, linking without any Wi-Fi, screen mirroring, calls and SMS. The goal leaves these out.

## Known gaps

From the notes:

- **Linux "Open With" starts a second SyncBridge** if one is already running, and that one cannot reach the phone. The first one should be handed the files instead.
- **The Share menu extension can report a failure the first time** it is used after a build, and flash an empty sheet. The files still go.
- **The macOS app is signed without a certificate.** It works on the computer it was built on. Giving it to someone else needs a real certificate.
- **The login item names the program where it was** when the switch was flipped. If the app is moved, it puts that right the next time it is opened, and until then nothing starts at login.
- **Without a tray icon on Linux**, as on GNOME without an extension, closing the window quits the app.
- **macOS can hold back a new program's network questions** for the first 10 seconds or so after building, without an error.
- **Play Store restricts asking for the battery exemption**, so that needs a second look before publishing there.

From reading the code, not stated in the notes:

- **A phone's own cleaner can stop SyncBridge for good.** When a phone maker's battery saver kills it without saying why, that looks the same as a person stopping it, so it stays stopped until it's opened.
- **"Connect" on the question about a link can take up to 7 seconds to count** when the app was opened only just before, as seen twice right after installing it. It's the guard against taps that were meant for something else, and it waits that long when Android doesn't say that the screen has opened.
- **A picture from the computer can stay in the phone's cache after the app was killed.** It is deleted when a newer one arrives, on "Clear", on disconnect and with another computer. Nothing deletes it when the app starts.
- **The Mac's menu bar icon reads the clipboard's text whenever its menu opens,** also with clipboard sync off, and without looking for the mark a password manager sets. It keeps only one web address and sends nothing before "Open (site) on my phone" is chosen.
- **On the phone, the screenshot offer and ringing while the app is closed need "Connect by itself".** Both live in the background service.
- **A Mac shows the phone's notifications without a banner until someone allows banners.** macOS asks whether SyncBridge may show notifications when the first one arrives, in a small prompt that leaves after a few seconds. Unanswered, notifications still land in the notification centre and in SyncBridge's list, silently. The fix is in System Settings, under Notifications, SyncBridge. A line above the list on the Alerts screen says how macOS stands, with "Show me one" or "Open settings". That line is built, not tried.

## Risks

From the notes:

- **Some phone brands stop background apps** whatever an app does. The phone's Permissions page has a line for the battery exemption and, on phones whose maker is known to have one, for the maker's own "start by itself" page.
- **Battery.** The connection checks in every 5 seconds. It needs to be slower when idle, tuned by measuring on a phone.
- **Some Wi-Fi networks stop devices from finding each other.** Scanning the code can still work, unless the network blocks all traffic between devices.
- **Speed depends on the Wi-Fi band.** A transfer that took under a second with both devices on 5 GHz took about 20 seconds towards a phone on 2.4 GHz. The notes conclude this was the network, and suggest trying a crowded 2.4 GHz network to see if anything can be done.
- **Other networks are left out on purpose.** Both bands of one router are one network. A guest network, another router or mobile data are different networks, and the goal leaves those out.
- **Round thirteen was built without being looked at.** `design/desktop/BUILD.md` and `design/android/BUILD.md` list where it differs from its pictures. Until someone tries it, every sentence about it in these notes is read from the code and its tests.
- **The remote needs the Accessibility permission on macOS**, which the app asks for. The app is signed without a certificate, so macOS is expected to forget it with every new build. On Linux the remote isn't built: X11 and Wayland each need their own way.

## To decide before stage 4

From `design/android/BUILD.md`: whether `com.nascent.syncbridge` is the final application ID, since it cannot change after publishing. The licence is decided: MIT.

## Automated tests

Tests live next to the code they test.

| Where | What they cover |
|---|---|
| `rust/crates/core/src/net/` | Identity, the paired list, pairing with a code and by number, finding devices, listing networks, the link (connecting, both calling, reconnecting, files both ways), sending and receiving files and folders, clips, details, alerts, the remote, the questions either device can ask the other, the text encoding. Since round thirteen also web addresses, pictures, closing a notification, ringing, what each device can do, media keys with the volume and the spot, and file names made safe for Windows. 175 tests |
| `rust/crates/core/src/` | `format`, `clip`, `transfer`, `user` |
| `rust/crates/mobile/src/tests.rs`, `keys.rs` | The whole way through the engine, on one computer, and which notifications the computer may close. 26 tests |
| `rust/crates/desktop/src/` | The settings file, the login item, files from outside, the macOS Service, the wording of notifications, reading the system's details, the clipboard watch, and parts of the small windows and the tray. Since round thirteen also a picture's size and preview, the words about a web address and about ringing, and the phone's low battery. 189 tests |
| `rust/crates/cli/src/job.rs` | Reading a path that was dragged into the terminal |
| `android/app/src/test/` | The QR code reader, and which pairing codes may be used: only ones that point at a local address. Also the lines of the Permissions page and Home's card, what the computer hears about alerts and the wait after a no to the remote, the states of the Alerts tab and the search for apps, the help under a file, and the contrast of the colours. Since round thirteen also pictures, the question about a web address, ringing, the channels, what counts as a screenshot, which addresses from other apps are taken, the modes of the remote and pointing by turning the phone. 206 tests. The full list is in [android.md](android.md#tests) |

The link and engine tests use real network ports on the local computer. The engine test cannot run while SyncBridge itself is open on the same computer.

The counts are from 2026-12-27, when all four were run. GitHub runs no tests: its Linux machine builds the desktop app for `main`, and its Windows build is started by hand.
