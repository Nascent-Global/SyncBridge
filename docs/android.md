# The Android app

The Android app is in `android/`, written in Kotlin with Jetpack Compose. Its application ID is `com.nascent.syncbridge`. The minimum SDK is 31 and the target SDK is 37 (`android/app/build.gradle.kts`).

The app does the screens and everything specific to Android. Pairing, trust and the network are in the shared Rust `core`, which the app loads as a library. See [engine.md](engine.md).

To build and install it, see the [README at the top of the repository](../README.md).

## Layout of the code

All paths are under `android/app/src/main/java/com/nascent/syncbridge/` unless they say otherwise.

| Path | What it holds |
|---|---|
| `SyncBridgeApp.kt` | The `Application`. Holds the one `EngineBridge`, counts the screens that are showing, and starts or stops the foreground service |
| `MainActivity.kt` | The main screen. Asks for the local network before looking, picks between connecting, the Permissions page after pairing and the tabs, takes pairing links that opened the app, and shows the computer's question about alerts over whatever is open |
| `Stage.kt` | Everything before there is a computer: looking, choosing, scanning, comparing the number. |
| `Shell.kt` | The app once there is a computer: one screen per tab, and a bar at the bottom |
| `link/` | The bridge to the engine, the foreground service, start-up, notifications. `Questions.kt` decides what the computer hears about this phone's alerts, and when the remote can be asked for again |
| `connect/` | The screens for connecting, the camera and the QR code reader |
| `home/` | `HomeTab.kt`, the Home tab |
| `files/` | `FilesList.kt`, the Files tab. `FileParts.kt`, what every place that shows a file uses. `Open.kt` opens a received file after a tap, and never one that would install something. `NothingYet.kt` is the drawing on an empty Files, `Nudge.kt` lifts a paper once to show what it's for, and `Hints.kt` is the one line of help under a file |
| `clipboard/` | `ClipboardScreen.kt`, the Clipboard tab, and `SendWhatWasCopied` |
| `alerts/` | `AlertsScreen.kt`, the Alerts tab: whether the phone's notifications go to the computer. `AppsScreen.kt`, the page with the apps and its search. `PhoneApps.kt` reads the list of apps. `AlertsQuestion.kt` is the sheet for the computer's question about alerts |
| `remote/` | `RemoteScreen.kt`, trackpad and slides, and `Pad.kt`, which turns touches into what the computer is told and knows what's held |
| `settings/` | `SettingsPage.kt`. `PermissionsPage.kt`, the Permissions page and the same page after pairing. `Needs.kt` decides what each of its lines says, without Android. `Permissions.kt` looks at the phone and does what the buttons say |
| `share/` | Sending from outside the app: `SendActivity.kt`, `SendSheet.kt`, `Shared.kt`. `SendCopiedActivity.kt` is the button "Send what I copied" on the quiet notification: not exported, and the only one of them that reads the clipboard |
| `ui/` | Shared pieces: icons, the laptop drawing, motion and vibration, rows, buttons, and the theme |
| `engine/` | The Kotlin half of the bridge to Rust. It is generated and ignored by Git |
| `android/app/src/debug/java/com/nascent/syncbridge/` | `TryOut.kt`, the pretend computer |
| `android/app/src/release/java/com/nascent/syncbridge/` | The release version of that file, which switches it off |

## The Bridge interface

Source: `link/Bridge.kt`.

The screens only know `Bridge`. It has everything they can show and everything they can ask for. Its values are Compose state, so a screen that reads one redraws when it changes.

| Value | Meaning |
|---|---|
| `nearby` | Computers that can be connected with |
| `number` | The number to compare while pairing |
| `problem` | Why the last try to pair failed: `Declined`, `NoAnswer`, `BadCode`, `Outside`, `Unreachable`, `Other` |
| `computer` | The one computer this phone belongs to |
| `reach` | `Here`, `Reconnecting` or `Away` |
| `connectsByItself` | Whether to stay connected while the app is closed. Null until the person has been asked |
| `takesWithoutAsking` | Whether files from this computer are taken without a question |
| `showsAlerts` | Whether notifications go to the computer. True only when the switch is on and Android allows it |
| `canReadAlerts` | Whether Android lets SyncBridge read notifications, switched on here or not |
| `alertsAsked` | The computer asked for this phone's alerts, and nobody here has answered yet |
| `lastAlert` | When the last notification went to the computer, and from which app. Null until the first one went |
| `hereSince`, `lastHere` | Since when the computer has been connected, and when it was last connected |
| `facts` | What the computer says about itself, as lines for Home |
| `syncsClipboard` | Whether copied text goes across by itself |
| `transfers` | Files moving or moved, newest first |
| `clips`, `clip`, `clipProblem` | Copied text from both devices, the last text from the computer, and why the last text could not be sent |
| `remote`, `canAskRemote` | How the remote stands, and whether a question to the computer would get through. After a no the computer says how long it will go on saying no, and `canAskRemote` is false for that long |

| Function | What it asks for |
|---|---|
| `setLooking` | Start or stop looking for computers |
| `connect`, `useCode`, `answerNumber`, `forgetProblem` | Pairing. `number` is a `Comparing`: the number, and the computer that shows it. An answer names the number it's about |
| `problemWith`, `leftBy` | Which computer a failure is about, and which one disconnected this phone |
| `isReady`, `cannotStart`, `startAgain` | Whether it's known yet if there is a computer, and what to do when the engine could not start |
| `alertsNeedAccess` | Alerts are switched on here, and Android doesn't allow them yet |
| `setConnectsByItself`, `disconnect`, `tryAgain` | The connection |
| `send`, `answerOffer`, `cancel`, `resend` | Files |
| `sendClip`, `clearClips`, `syncClipboard` | Copied text |
| `takeWithoutAsking`, `showAlerts` | Switches |
| `answerAlerts` | Answers `alertsAsked`. A yes switches alerts on. The computer hears it only once Android allows reading notifications too |
| `openRemote`, `askRemote`, `closeRemote` | The remote: open it if the computer allows it, ask the person at the computer, and close it |

There are three implementations: `EngineBridge` (the real one), `NoBridge` (nothing around, for previews), and `Pretend` in the debug app.

## EngineBridge

Source: `link/EngineBridge.kt`.

`EngineBridge` joins the screens to the engine. `SyncBridgeApp` creates one, lazily, for the whole app.

**Starting.** It creates the `Engine` on a background thread with three things: a folder (`engine/` in the app's private files), the phone's name (Android's device name, or the model), and its model (maker and model). If the engine does not start, the bridge reports the computer as away.

**Requests.** Every call into the engine runs on one background thread (`Dispatchers.IO.limitedParallelism(1)`), so requests keep their order. Only calls into the engine run there. Asking Android about a file, opening it, and MediaStore run on `Dispatchers.IO`, so a slow file, such as one in the cloud, does not hold up events, offers and answers.

**Events.** A loop calls `Engine.events()` and puts what it returns into Compose state on the main thread (`listen` and `handle`). How often it asks:

| When | Pause between calls |
|---|---|
| A file is moving | 33 milliseconds |
| A screen of the app is showing | 150 milliseconds |
| No screen is showing | 1 second |

**Other things it does.**

- Holds a Wi-Fi multicast lock while a computer is paired. Without it, Android drops the computer's "where are you?" messages.
- Registers a network callback and calls `Engine.wake()` when the phone joins a network.
- Shows `Reconnecting` when the engine says the computer is away, and `Away` after 12 seconds without it.
- Checks every pairing code before the engine sees it (`useCode`, with `localHostOf` in `link/LocalAddress.kt`). The code must point at a number address on a local network: 10, 172.16 to 172.31, 192.168, 169.254, or IPv6 fe80 and fc00 to fdff. A name is never looked up. Anything else is refused, and the phone says that the code points outside the network (`Problem.Outside`).
- Empties the list of files when pairing replaces the computer, as on disconnect. The engine numbers files from 0 again for each pairing.
- Opens files for the engine. To send, it opens the `content://` address and hands over the file descriptor. To receive a single file, it creates an entry in MediaStore under `Download/SyncBridge`, marked as pending so other apps cannot see it until it is complete. To receive a folder, it gives the engine the path of `Download/SyncBridge`, and asks Android to scan the folder afterwards. A file descriptor that the engine did not get is closed on every way out.
- Refuses an offer that is bigger than the free space in shared storage, with "No room for it", before the computer is told yes.
- Deletes what arrived of a file that did not make it. The pending entry is also deleted when the file cannot be opened after the entry was made, and when the entry cannot be shown at the end. In that last case the list says the file failed.
- Deletes, when it starts, the pending entries in `Download/SyncBridge` that an earlier run left behind. Each one is checked first: Android names this app as its owner, it is still pending, and it is in that folder. A new file waits for this to finish before its own entry is made.
- Says why something failed with the engine's own reason, or with one of the phone's sentences from `strings.xml`. Android's error text is not shown. A shared item whose address can no longer be read says "Share it again from the app it came from".
- Cancels, when it starts, the offer, copied-text and saved-file notifications of an earlier run (`Notices.forgetLeftovers`). The service's own notification is left alone.
- Gives a file a number of its own, below zero, until the engine has numbered it. A file shared right after the app opened waits up to 8 seconds for the computer.
- Keeps the clip history: at most 50, each for three hours, in memory only.
- Puts text from the computer on the phone's clipboard while sync is on.
- Tells the computer the Android version and the battery when it arrives, and every minute after.
- Tells the engine whether alerts are on (`setAlertsOn`): when it starts, when the switch or Android's access changes, and after pairing or disconnecting. The engine puts that into the details, so the computer knows without asking.
- Holds the computer's question about alerts (`AlertsTalk` in `link/Questions.kt`). A yes goes only after a tap on "Allow" while the question was still showing, and only once alerts really are on. A no goes at once. A question that was taken away is never answered, whatever is allowed later. Disconnecting, another computer and a stopped connection drop it.
- Keeps the wait after a no to the remote (`RemoteQuestion` in the same file). The engine says how many seconds, and "Ask again" is off that long. The no is forgotten while the computer is away. When the computer's details begin to say that the remote is allowed, a Remote tab that shows tries again without a question.
- Remembers when the last notification went to the computer and from which app, for the line on the Alerts tab. That is forgotten on disconnect and with another computer.
- Turns on "Send to Mac" or "Send to computer" in the manifest, whichever fits the paired computer.
- Remembers switches in `SharedPreferences` named `settings`.

## The foreground service

Source: `link/LinkService.kt`, `SyncBridgeApp.kt`, `link/Starter.kt`, `link/Notices.kt`.

The notes call this "the helper". It is a foreground service of the type "connected device". Android only lets an app stay alive in the background with a notification that says so.

The connection does not live in the service. It lives in the bridge. The service only watches the bridge and:

- keeps one quiet notification up to date ("Connected", "Away. Connects by itself when it's back", or which file is moving). It is only touched when it would say something else, and short gaps don't count (`steady`). Swiped away, it stays away until the app was open again;
- posts a notification for each file the computer offers while the app is not on screen, with "No thanks" and "Take it" (`link/Answer.kt` receives the tap);
- opens the offer sheet by itself, once for each offer, when the home screen is in front and both "Questions over your home screen" and "Usage access" are allowed on the Permissions page. Over another app, with the screen off or locked, or when it can't tell, the question is a notification. Tapped away, the question is in the notification again. A yes on the sheet doesn't count in its first second in sight, so a tap that was already on its way to the home screen can't take a file;
- posts the computer's question about alerts while the app is not on screen, "Show this phone's alerts on (name)?", with "No thanks" and "Allow". "Allow" needs the phone unlocked, and opens Android's page for notification access if that is still missing. A tap on the notification opens the same question in the offer sheet, which also opens by itself for it, once, if that was allowed;
- posts a quiet notification with "Copy here" for text from the computer, when sync is off and the app is not on screen (`link/CopyHere.kt` receives the tap);
- says what was saved, when files are taken without asking and the app is not on screen, in one quiet notification that counts the files for as long as it is there;
- holds a partial wake lock while a file is moving or waiting. The lock lets go after an hour whatever happens.

Compose only tells listeners about changed state while a screen is showing. `SyncBridgeApp.announceChanges` does the same without one, so the service can follow the bridge with `snapshotFlow`.

**What starts and keeps it alive.**

| Mechanism | Where |
|---|---|
| Started when there is a computer and "Connect by itself" is on. Stopped otherwise | `stayConnectedIfChosen` in `SyncBridgeApp.kt` |
| Started again after the phone restarts or the app is updated, if "Connect by itself" is on | `link/Starter.kt` |
| Android starts it again if it had to stop it | `START_STICKY` in `LinkService.kt` |
| It stays stopped when someone stopped it on purpose | `Stopped.kt`. When the app starts, it looks up how its last run ended. After a force stop, "Stop" in the list of active apps, or a kill while it was at work, it connects to nothing, shows nothing, lets go of the notification listener and leaves after 15 seconds. Opening the app ends that. Swiping the app away doesn't count |
| The person exempts the app from battery saving, and allows it to start by itself | The Permissions page, `settings/PermissionsPage.kt` |

With "Only while SyncBridge is open" chosen instead of "Yes, every time", the service does not run, and nothing happens once the app is closed.

What the service needs is the group "While SyncBridge is closed" on the Permissions page: "Connect by itself", "Notifications", "Not stopped to save battery", "Run in the background" while someone has set the phone to stop the app, and "Start by itself" on phones whose maker is known to have such a page. See [The Permissions page](#the-permissions-page).

**Notification channels** (`link/Notices.kt`):

| Channel | Importance | For |
|---|---|---|
| `link` | Low | The quiet notification of the service |
| `offers` | High | Files the computer offers, and its question about alerts |
| `copied` | Low | Text copied on the computer |
| `saved` | Low | Files that were saved without asking |

An app cannot lower a channel's importance once the channel exists. So copied text and saved files got new channels, and the earlier `clips` channel, which was `Default` and made a sound, is deleted when the app starts.

## Permissions

Source: `android/app/src/main/AndroidManifest.xml`.

| Permission | Why | When it is asked |
|---|---|---|
| `ACCESS_LOCAL_NETWORK` | From Android 17 on, nothing on the local network can be reached without it | Before looking for computers, with one sentence of explanation first. Later from its line on the Permissions page |
| `CAMERA` | Scanning the code on the computer. The camera is not required: a phone without one can pair by number | When the scan button is first tapped, or from its line on the Permissions page |
| `INTERNET` | Android requires it for any network socket. The manifest gives no reason of its own | Granted at install |
| `ACCESS_NETWORK_STATE` | To call the computer again when the network changes | Granted at install |
| `CHANGE_WIFI_MULTICAST_STATE` | To hear the computer asking where this phone is | Granted at install |
| `FOREGROUND_SERVICE`, `FOREGROUND_SERVICE_CONNECTED_DEVICE` | Staying connected while the app is closed | Granted at install |
| `RECEIVE_BOOT_COMPLETED` | Starting with the phone | Granted at install |
| `POST_NOTIFICATIONS` | The question about a file, and the other notifications | Only after a tap: "Continue" on its line of the Permissions page, which comes once after "Yes, every time", or "Allow" on Home's card. Without it, files still arrive and wait in the app |
| `REQUEST_IGNORE_BATTERY_OPTIMIZATIONS` | To ask not to be put to sleep with the phone | Only when the person taps "Allow" on the line "Not stopped to save battery", on the Permissions page or on Home's card |
| `SYSTEM_ALERT_WINDOW` | Lets the question about a file, or about alerts, come up by itself over the home screen | Only when the person opens Android's page for it: from the line "Questions over your home screen" on the Permissions page, or from the hint under a file that waited in a notification |
| `PACKAGE_USAGE_STATS` | Tells whether the home screen is showing when a question arrives: the launcher was resumed last and not paused or stopped since. Nothing else is read, and nothing is kept | Only when the person opens Android's page for it, from the line "Usage access" on the Permissions page |
| `WAKE_LOCK` | Keeps the phone awake while a file is moving, and only then | Granted at install |
| `HIDE_OVERLAY_WINDOWS` | Keeps other apps' windows from lying over a control that allows something: the pairing number, a pairing link's question, a file's or the alerts question, the Alerts tab, Settings and Permissions | Granted at install |

Two more things are not permissions the app requests:

- **Notification access.** `link/AlertListener.kt` is a notification listener. Android starts it only after the person allows SyncBridge to read notifications, on a page of Android's own settings. The app opens that page (`openAlertAccess` in `settings/Permissions.kt`): SyncBridge's own entry where the phone has one, and otherwise the list of all apps. It does so from the switch and "Allow" on the Alerts tab, from "Continue" on the line "Reading notifications", and after "Allow" on the computer's question.
- **A package query.** The manifest declares that the app may list apps that have a launcher icon. The page with the apps (`alerts/AppsScreen.kt`) uses it.

The notes add that Play Store restricts asking for the battery exemption, so that needs a second look before publishing there.

### The Permissions page

Source: `settings/PermissionsPage.kt`, `settings/Needs.kt`, `settings/Permissions.kt`.

It is reached from "Permissions" in Settings, which says how many are allowed, like "3 of 5 allowed". Every line has a name, one sentence of why, how it stands ("Allowed" with a check, or "Not allowed yet"), and one button while there is something to do. Nothing on it asks by itself: Android's question or page only follows a tap.

| Group | Line | Its button | Only there when |
|---|---|---|---|
| To reach (name) | Local network | "Continue" asks. Refused twice: "Open settings" | Android 17 and later |
| While SyncBridge is closed | Connect by itself | "Allow" switches it on | Always |
| | Run in the background | "Open settings" | Someone has set the phone to stop the app in the background |
| | Notifications | "Continue" asks. Refused twice, or before Android 13: "Open settings" | Always |
| | Not stopped to save battery | "Allow" shows Android's question | Always |
| | Start by itself | "Open" opens the phone maker's page | The maker is known to have such a page (`autostartPages`) |
| For alerts | Reading notifications | "Continue" opens Android's page for notification access | Always |
| For scanning a code | Camera | "Continue" asks. Refused twice: "Open settings" | The phone has a camera |
| Nice to have | Questions over your home screen | "Open settings" | Always |
| Nice to have | Usage access | "Open settings" | Always |

- **What each line says is decided in `Needs.kt`,** without Android, so a test can go through it. `Permissions.kt` looks at the phone, again each time the app comes to the front. The page, its count in Settings, the page after pairing and Home's card all read the same one.
- **Refused twice, Android does not ask again,** and does not say so. The app works it out from whether an explanation is due before and after the question (`asked` in `Needs.kt`), keeps it as `refused_for_good`, and the button then says "Open settings". If Android said no within 0.4 seconds without having shown anything, the settings page opens at once.
- **"Start by itself" cannot be checked.** It says "Opened on (date)" after a visit and never "Allowed", and it is not in the count. If the maker's page does not open, Android's page for the app does.
- **After "Yes, every time"** the same page comes once, with only the group "While SyncBridge is closed", "You'll find this in Settings" and "Done" (`AfterPairing`). It is remembered until "Done" or going back. A file that is offered meanwhile asks on top of it.
- **Home's card** is there while something that is switched on is not allowed (`missing` in `Needs.kt`): the local network, then, with "Connect by itself" on, running in the background, notifications and the battery, then reading notifications if alerts are switched on. It names the first with its sentence and its button, and "And 2 more" leads to the page. For notifications it says "Files from (name) can't ask while SyncBridge is closed". The camera and the question over other apps are never on it.

## Components

| Component | Kind | What it is |
|---|---|---|
| `MainActivity` | Activity, exported | The launcher entry. Also opens for `syncbridge://` links, which is how the phone's own camera app can hand over a pairing code. Any app or web page can open such a link, so it is held and asked about, never used directly (see below). Portrait only |
| `share.SendActivity` | Activity, exported | Receives "Share" from other apps (`SEND` and `SEND_MULTIPLE`, any type). Shows a small sheet and closes by itself |
| `share.SendToMac` | Activity alias, off at first | The entry over selected text, labelled "Send to Mac" |
| `share.SendToComputer` | Activity alias | The same entry, labelled "Send to computer". The bridge turns on whichever fits |
| `link.OfferActivity` | Activity, not exported | The question about a file, or about showing this phone's alerts on the computer, as a small sheet with big buttons. Other apps' windows are kept away from it |
| `link.AlertListener` | Service, bound by the system | Hears the phone's notifications |
| `link.LinkService` | Service, not exported | The foreground service |
| `link.Starter` | Receiver | Runs after the phone restarts or the app is updated |
| `link.Answer` | Receiver | "Take it" and "No thanks" on a notification about a file, and "No thanks" on the one about alerts |
| `link.CopyHere` | Receiver | "Copy here" on a notification |

There are two aliases because Android only takes the name of the entry over selected text from the manifest.

**A link that opens the app.** `MainActivity` reads a `syncbridge://` link from the intent only when the screen is new (`savedInstanceState == null`, and not when opened from the list of recent apps) and in `onNewIntent`. A link that points at a local address is held, and the app asks "Connect to a computer?" over whatever it is showing, with the address from the link and, when a computer is paired, the name of the one it would replace. The question is `LinkQuestion` in `connect/ConnectScreens.kt`. Only "Connect" calls `Bridge.useCode`. "No thanks", going back, or tapping beside the question drops the link. A yes only counts once that question has been in plain sight for a second, and not while the screen is still opening (`onEnterAnimationComplete`, or 7 seconds if Android never says so), because the app that opened the link can hide the opening and catch a tap. Other apps' windows are kept away while it asks (`setHideOverlayWindows`). Links longer than 200 letters are refused. A held link is kept in the saved instance state, so it survives a rebuilt screen, and an answered one is not asked about again. A link that does not point at a local address, or is not a code, gets no question, and the phone says that the code points outside the network.

## The screens

**Before there is a computer** (`Stage.kt`, `connect/`). The states: asking for local network access, access refused, looking, nothing found, one computer found, several to choose from, the number to compare, pairing failed, and "Connect by itself from now on?". After "Yes, every time" the Permissions page comes once, with what that answer needs. The round button opens the camera (`connect/ScanScreen.kt`). `connect/Camera.kt` shows the back camera with CameraX and hands each picture's brightness to `connect/CodeReader.kt`, which finds the code with ZXing. The notes say these two were chosen over Google's ML Kit so that F-Droid stays possible.

**Once there is a computer** (`Shell.kt`). One bar at the bottom, always there.

| Tab | File | What it shows |
|---|---|---|
| Home | `home/HomeTab.kt` | The computer: its drawing, name and how things stand, "Disconnect" as an outlined button on a line of its own, a card while something that is switched on isn't allowed yet, and what the computer says about itself |
| Files | `files/FilesList.kt` | A slot where files from the computer come out, the list of everything that moved, and "Send files". Empty, it has a drawing and no sentence: the slot, and the broken outline of a paper that hasn't come out of it |
| Clipboard | `clipboard/ClipboardScreen.kt` | One list of cards for both devices, with sync and clear in the top row. Empty, it shows the two devices, "Copy on one, paste on the other", and why the phone only sends by itself while it's in front |
| Alerts | `alerts/AlertsScreen.kt` | The switch "Show this phone's alerts on (name)". Off, a drawing of what it does. Switched on but not allowed by the phone, "Not allowed on this phone yet" with "Allow". On, when the last notification went and from which app, "Only while this phone is locked", and one row, "Apps" |
| Remote | `remote/RemoteScreen.kt` | A trackpad, and Next and Back for slides. Open only while the screen is in front, after the computer said yes. Until then, "Ask (name)" |

All five tabs are in the debug app and in the release app.

**The apps** (`alerts/AppsScreen.kt`) is a page of its own, behind "Apps" on the Alerts tab, which says how many are off. It has a search on top that filters with every letter, without minding capitals or accents, and one switch for each app. When nothing fits it says "No app called (what was typed)". The list is read once, beside the main thread, when the app opens (`alerts/PhoneApps.kt`), so it is there when the page opens.

**Dark** is set B of `DESIGN.md` 5.2. Every colour is in `ui/theme/Look.kt`, once for light and once for dark. Scanning and the Remote tab are always in that dark.

**Help under a file** (`files/Hints.kt`). One line, once ever each: after the first file sent from inside the app ("From any app: Share, then Send to my computer"), after the first that had to be answered (it leads to "Take files without asking" in Settings), and after the first that waited in a notification (it leads to Android's page for showing over other apps). Nothing is said about what is switched on already. Until a file was sent from here, the front paper also lifts once by itself when Files opens, three times at most (`files/Nudge.kt`), and not with "Remove animations" on.

**Settings** (`settings/SettingsPage.kt`), reached from the settings icon on any tab: "Connect by itself" (every time, or only while SyncBridge is open), "Look" (system, light, dark), "Take files without asking", "Permissions" with how many are allowed, where received files go, this phone's name, and the version.

**Small sheets over other apps**: the send sheet (`share/SendSheet.kt`) and the offer sheet (`link/OfferActivity.kt`), which asks about a file or about alerts.

**The computer's question about alerts** (`alerts/AlertsQuestion.kt`): "Show this phone's alerts on (name)?", with "No thanks" and "Allow". With the app open it comes over whatever the app shows, and tapping beside it or going back means no. Otherwise it is a notification, and the offer sheet. An answer in the first 0.6 seconds doesn't count. After "Allow", Android's page for notification access opens if that is still missing.

The app goes to the Files tab when something is offered. It vibrates when a file lands or fails (`Touch` in `ui/Motion.kt`), following the phone's own vibration setting.

## Settings kept on the phone

`SharedPreferences` named `settings`:

| Key | Default | Meaning |
|---|---|---|
| `connects_by_itself` | Not set until asked | Stay connected while the app is closed. Removed on disconnect |
| `syncs_clipboard` | On | Copied text goes across by itself |
| `takes_without_asking` | Off | Switched off again on disconnect and on pairing with a new computer |
| `shows_alerts` | Off | Send notifications to the computer |
| `last_alert`, `last_alert_app` | Not set | When the last notification went to the computer, and from which app. Removed on disconnect and on pairing with a new computer |
| `permissions_due` | Off | The Permissions page after "Yes, every time" is still to be shown |
| `refused_for_good` | Empty | Which of local network, notifications and camera Android no longer asks about |
| `autostart_opened` | Not set | When the phone maker's "start by itself" page was last opened from the app |
| `hints_seen` | Empty | Which lines of help under a file were shown |
| `files_nudges`, `files_has_sent` | 0, off | How often the front paper lifted by itself, and whether a file was ever sent from Files |
| `theme` | System | The "Look" choice |

A second file named `alerts` holds two choices of the Alerts tab: "Only while this phone is locked" and the apps told to keep quiet. `link/AlertChoices.kt` reads and writes it. The tab's main switch is `shows_alerts` in the first file.

The identity and the paired computer are in `engine/` in the app's private files. The backup rules (`res/xml/backup_rules.xml`, `res/xml/data_extraction_rules.xml`) leave that folder out of cloud backups and device transfers, because a copy could pretend to be this phone. They leave out both preference files too. A restored phone has no computer, so it is asked "Connect by itself from now on?" again, sees the Permissions page after a yes, and starts with the alert switches as they are on a new phone. The "Look" choice is in the same file and is not restored either.

## The pretend computer

Source: `android/app/src/debug/java/com/nascent/syncbridge/TryOut.kt`.

The debug app has a "Try" chip at the side of the screen. It swaps the real bridge for `Pretend`, a `Bridge` with no network behind it, to see the screens and movements before there is a real computer. Nothing leaves the phone. Its chips: no, one or three computers nearby, a computer that asks, disconnecting there, fail to connect, offers of several kinds (also one that waited while the app was closed), copy on the computer, alerts (not allowed, the computer's question, a notification that went), reconnecting, away, here, the remote's answers, an engine that can't start, and stop pretending.

The release app does not contain it. Its `TryOut` passes the real bridge straight through.

This is different from a "stand-in computer", which is a real program on a computer that speaks the protocol. See [glossary.md](glossary.md).

## What Android stops

| Rule | What the app does about it |
|---|---|
| Android 10 and later lets no app read the clipboard in the background | The phone's copies go up only while the app is in front (`SendWhatWasCopied`). Writing the clipboard is allowed in the background, so text from the computer still lands |
| A closed app may not open a screen by itself | The offer sheet opens by itself only with "A file's question over other apps". Otherwise the notification is tapped |
| Android can refuse to start a foreground service from the background | The app tries, logs the refusal, and starts the service with the next visit |
| Notifications need permission on Android 13 and later | Asked after a tap on the Permissions page or on Home's card, never by itself. Without it, offers wait in the app |
| The local network needs permission from Android 17 on | Asked before looking. Refused, nothing can connect, not even by scanning |
| Apps may not write to shared storage freely | A single file goes through MediaStore. A folder is written by path into `Download/SyncBridge`, which apps may do for their own files since Android 11 |
| Paths from other apps could point at this app's own files | Only `content://` addresses are taken from the share menu |
| Some phone makers stop background apps whatever an app does | The Permissions page has the battery exemption, and "Start by itself" on phones whose maker is known to have a page for it |

## Tests

`android/app/src/test/java/com/nascent/syncbridge/connect/CodeReaderTest.kt` reads pictures of the desktop's stylised QR code, also from the side, small and noisy. `clipboard/WebAddressTest.kt` checks which copied texts may be opened as a web address, `files/OpenTest.kt` which files are never opened, and `settings/AutostartTest.kt` which phones have a page for starting by itself. `link/LocalAddressTest.kt` checks which pairing codes may be used: local addresses pass, and a public address, a host name, an empty host and a malformed link are refused. `settings/NeedsTest.kt` goes through the lines of the Permissions page, their buttons, the count, Home's card, and when a no is for good. `link/QuestionsTest.kt` checks when the computer hears yes about alerts, and the wait after a no to the remote. `alerts/AlertsTest.kt` checks the three states of the Alerts tab and the search on the page with the apps. `files/HintsTest.kt` and `files/NudgeTest.kt` check the help under a file and the paper that lifts. `ui/LookTest.kt` works out the contrast of the colour pairs in light and dark. The rest: `alerts/PhoneAppsTest.kt` (the list of apps is only asked for what's new), `clipboard/OnClipboardTest.kt` (what "Send what I copied" finds), `connect/ProblemTest.kt` (the words for a failed pairing), `link/PassedAlertsTest.kt` (notifications that are taken away or posted anew), `link/StoppedTest.kt` (staying stopped) and `remote/PadTest.kt` (what fingers become on the trackpad).
