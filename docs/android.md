# The Android app

The Android app is in `android/`, written in Kotlin with Jetpack Compose. Its application ID is `com.nascent.syncbridge`. The minimum SDK is 31 and the target SDK is 37 (`android/app/build.gradle.kts`).

The app does the screens and everything specific to Android. Pairing, trust and the network are in the shared Rust `core`, which the app loads as a library. See [engine.md](engine.md).

To build and install it, see the [README at the top of the repository](../README.md).

## Layout of the code

All paths are under `android/app/src/main/java/com/nascent/syncbridge/` unless they say otherwise.

| Path | What it holds |
|---|---|
| `SyncBridgeApp.kt` | The `Application`. Holds the one `EngineBridge`, counts the screens that are showing, and starts or stops the foreground service |
| `MainActivity.kt` | The main screen. Picks between the first start, connecting and the tabs: a phone without a computer that hasn't been through the first start sees that, and doesn't look for computers until it's over. It takes pairing links that opened the app, and shows the computer's questions about alerts and about a web address, and the screen while it rings, over whatever is open |
| `Stage.kt` | Everything before there is a computer: looking, choosing, scanning, showing the number while the computer's person answers. |
| `Shell.kt` | The app once there is a computer: one screen per tab, and a bar at the bottom |
| `link/` | The bridge to the engine, the foreground service, start-up, notifications. `Questions.kt` decides what the computer hears about this phone's alerts, and when the remote can be asked for again. `HomeScreen.kt` decides whether a question opens in its sheet. `Choices.kt` keeps what was chosen for each computer. `WebQuestion.kt` and `OpenQuestion.kt` are the question about a web address from the computer. `Ringing.kt` rings. `Posted.kt` marks when a notification was posted, so a tap that came too soon doesn't count |
| `connect/` | The screens for connecting, the camera and the QR code reader |
| `first/` | The first start: a welcome, up to five steps that ask for what the app needs, and "All set". `Steps.kt` decides everything without Android: which steps and lines a phone has, how a line stands, the way on's name, which button is filled, and going on by itself. `FirstStart.kt` keeps where someone is and the switches of "All set". `Pages.kt` and `Drawings.kt` draw it |
| `home/` | `HomeTab.kt`, the Home tab |
| `files/` | `FilesList.kt`, the Files tab. `FileParts.kt`, what every place that shows a file uses. `Open.kt` opens a received file after a tap, and never one that would install something. `NothingYet.kt` is the drawing on an empty Files, `Nudge.kt` lifts a paper once to show what it's for, and `Hints.kt` is the one line of help under a file |
| `clipboard/` | `ClipboardScreen.kt`, the Clipboard tab, and `SendWhatWasCopied`. `Pictures.kt` says what a picture's first bytes are and whether one this large may be opened. `PhonePicture.kt` reads the picture on this phone's clipboard. `PictureShelf.kt` is the one folder a picture from the computer is lent from |
| `alerts/` | `AlertsScreen.kt`, the Alerts tab: whether the phone's notifications go to the computer. `AppsScreen.kt`, the page with the apps and its search. `PhoneApps.kt` reads the list of apps. `AlertsQuestion.kt` is the sheet for the computer's question about alerts |
| `remote/` | `RemoteScreen.kt`, the three modes and the trackpad, and `Pad.kt`, which turns touches into what the computer is told and knows what's held. `SlidesScreen.kt` is Slides with its timer and "Hold to point", `Pointing.kt` turns the gyroscope's readings into pointer movement, `MediaScreen.kt` is Media, and `Level.kt` works out the volume bar |
| `ring/` | `RingScreen.kt`, the whole screen while the computer rings this phone |
| `shots/` | A screenshot offered right after it was taken. `ShotsFolder.kt` keeps the one chosen folder, `ShotsWatch.kt` notices a new file in it, `Screenshots.kt` decides what counts and when, and `FolderLine.kt` is its line on the Permissions page |
| `settings/` | `SettingsPage.kt`. `PermissionsPage.kt`, the Permissions page and the same page once after an update (`AfterUpdate`). `Needs.kt` decides what each of its lines says, without Android. `Permissions.kt` looks at the phone and does what the buttons say. `Updates.kt` asks GitHub for the newest release when "Check for updates" is pressed, and `UpdateLine.kt` is its line |
| `share/` | Sending from outside the app: `SendActivity.kt`, `SendSheet.kt`, `Shared.kt`. `SendCopiedActivity.kt` is the button "Send what I copied" on the quiet notification: not exported, and the only one of them that reads the clipboard. A tap on a screenshot's offer leads there too. `OpenSheet.kt` is the sheet of "Open on my computer". `Lent.kt` decides which addresses from other apps are taken |
| `ui/` | Shared pieces: icons, the laptop drawing, motion and vibration, rows, buttons, and the theme. `InPlainSight.kt` keeps other apps' windows off a control that allows something, and knows since when a question has been in sight |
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
| `connectsByItself` | Whether to stay connected while the app is closed. On for a computer that was just paired, and null without a computer |
| `takesWithoutAsking` | Whether files from this computer are taken without a question. On for a computer that was just paired, off without a computer |
| `showsAlerts` | Whether notifications go to the computer. True only when the switch is on and Android allows it |
| `canReadAlerts` | Whether Android lets SyncBridge read notifications, switched on here or not |
| `alertsAsked` | The computer asked for this phone's alerts, and nobody here has answered yet |
| `lastAlert` | When the last notification went to the computer, and from which app. Null until the first one went |
| `hereSince`, `lastHere` | Since when the computer has been connected, and when it was last connected |
| `facts` | What the computer says about itself, as lines for Home |
| `syncsClipboard` | Whether copied text goes across by itself |
| `transfers` | Files moving or moved, newest first |
| `clips`, `clip`, `clipProblem` | Copied text and pictures from both devices, the last text from the computer, and why the last one could not be sent |
| `takesPictures`, `mostPictureBytes`, `saidWhatItCan` | Whether the computer takes a picture on its clipboard, how large one can be, and whether the computer has said yet what it can do |
| `pictureGoing`, `pictureFailed` | The picture that is on its way to the computer, and the last one that didn't make it |
| `linkAsked` | A web address the computer would like opened here, and nobody here has answered yet |
| `isRinging`, `ringsHow`, `mayRing` | Whether the computer rings this phone, what the phone's own setting makes of it (`Sounds`, `Vibrates`, `Silent`, `DoNotDisturb`), and whether the computer may ring it at all |
| `remote`, `canAskRemote` | How the remote stands, and whether a question to the computer would get through. After a no the computer says how long it will go on saying no, and `canAskRemote` is false for that long |
| `takesMedia`, `showsSpot`, `volume`, `isMuted` | Whether the computer has media keys and draws the pointer spot, how loud it plays from 0 to 100, and whether its sound is off. `volume` is null when it can't tell |
| `scrollsNaturally`, `pointerSpeed` | The phone's two settings for the remote |

| Function | What it asks for |
|---|---|
| `setLooking` | Start or stop looking for computers |
| `connect`, `useCode`, `refuseNumber`, `forgetProblem` | Pairing. A tap on a computer is the phone's yes, and the engine says it. `number` is a `Comparing`: the number to show meanwhile, and the computer that shows it too. There is no yes to say here, and a no names the number it's about |
| `problemWith`, `leftBy` | Which computer a failure is about, and which one disconnected this phone |
| `isReady`, `cannotStart`, `startAgain` | Whether it's known yet if there is a computer, and what to do when the engine could not start |
| `alertsNeedAccess` | Alerts are switched on here, and Android doesn't allow them yet |
| `setConnectsByItself`, `disconnect`, `tryAgain` | The connection |
| `send`, `answerOffer`, `cancel`, `resend` | Files |
| `sendClip`, `clearClips`, `syncClipboard` | Copied text |
| `sendPicture`, `copyPicture` | Sends a picture that was copied here, and puts one from the computer on this phone's clipboard |
| `answerLink` | Answers `linkAsked`, for the question with that id only. Opening the address is up to the screen |
| `letRing`, `stopRinging` | The switch "Let (name) ring this phone", and "Stop" while it rings |
| `takeWithoutAsking`, `showAlerts` | Switches |
| `answerAlerts` | Answers `alertsAsked`. A yes switches alerts on. The computer hears it only once Android allows reading notifications too |
| `openRemote`, `askRemote`, `closeRemote` | The remote: open it if the computer allows it, ask the person at the computer, and close it |
| `media`, `setVolume`, `mute`, `showSpot` | In the open remote: press a media key once, set the computer's volume, switch its sound off or on, and the spot around its pointer |
| `scrollNaturally`, `choosePointerSpeed` | The phone's two settings for the remote |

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
- Keeps the clip history: at most 50, each for three hours, in memory only. Of pictures only the newest is kept, from either device.
- Puts text from the computer on the phone's clipboard while sync is on.
- Takes a picture from the computer (`takePicture`). It is checked first: no more than 5 MB, the kind it was called, and a preview could be made, which is only tried once the decoder said how large it is. With sync on it goes onto the clipboard, else the copy icon puts it there (`copyPicture`). Android's clipboard holds an address, so the picture is written to `clipboard-picture/` in the app's cache under a name made here, alone, and its address comes from the `FileProvider`. The file is deleted when a newer picture arrives, when the list is cleared, on disconnect and when another computer is paired, and then a clipboard that still holds that address is emptied if Android lets the app see it.
- Sends a picture that was copied here (`sendPicture`). The engine doesn't say how far it is. The card ends with a reason when the computer leaves, says no, or says nothing for two minutes.
- Tells the engine what this app can do (`setCan`), and again when that changes: it opens web addresses, takes pictures, closes notifications while alerts are on, and rings while "Let (name) ring this phone" is on.
- Holds the computer's question about a web address (`linkAsked`), and offers one to the computer for "Open on my computer" (`offerLink`). An answer only counts for the question with its id.
- Rings when the computer asks (`Ringer` in `link/Ringing.kt`), with a clock of its own that stops it after a minute. It stops when the computer says so, when someone taps "Stop", and when the connection goes. If nobody stopped it, one quiet notification says that it rang.
- Hands a notification that was closed on the computer to `AlertListener`, only while alerts are on.
- Applies "Pointer speed" and "Natural scrolling" to what the trackpad sends.
- Tells the computer the Android version and the battery when it arrives, and every minute after.
- Tells the engine whether alerts are on (`setAlertsOn`): when it starts, when the switch or Android's access changes, and after pairing or disconnecting. The engine puts that into the details, so the computer knows without asking.
- Holds the computer's question about alerts (`AlertsTalk` in `link/Questions.kt`). A yes goes only after a tap on "Allow" while the question was still showing, and only once alerts really are on. A no goes at once. A question that was taken away is never answered, whatever is allowed later. Disconnecting, another computer and a stopped connection drop it.
- Keeps the wait after a no to the remote (`RemoteQuestion` in the same file). The engine says how many seconds, and "Ask again" is off that long. The no is forgotten while the computer is away. When the computer's details begin to say that the remote is allowed, a Remote tab that shows tries again without a question.
- Remembers when the last notification went to the computer and from which app, for the line on the Alerts tab. That is forgotten on disconnect and with another computer.
- Turns on "Send to Mac" or "Send to computer" in the manifest, whichever fits the paired computer, and "Open on my computer" while the computer says that it opens web addresses.
- Remembers switches in `SharedPreferences` named `settings`.

## The foreground service

Source: `link/LinkService.kt`, `SyncBridgeApp.kt`, `link/Starter.kt`, `link/Notices.kt`.

It is a foreground service of the type "connected device". Android only lets an app stay alive in the background with a notification that says so.

The connection does not live in the service. It lives in the bridge. The service only watches the bridge and:

- keeps one quiet notification up to date ("Connected", "Away. Connects by itself when it's back", or which file is moving). It is only touched when it would say something else, and short gaps don't count (`steady`). Swiped away, it stays away until the app was open again;
- posts a notification for each file the computer offers while the app is not on screen, with "No thanks" and "Take it" (`link/Answer.kt` receives the tap);
- opens the offer sheet by itself, once for each offer, when the home screen is in front and both "Questions over your home screen" and "Usage access" are allowed on the Permissions page. Over another app, with the screen off or locked, or when it can't tell, the question is a notification. Tapped away, the question is in the notification again. A yes on the sheet doesn't count in its first second in sight, so a tap that was already on its way to the home screen can't take a file;
- posts the computer's question about alerts while the app is not on screen, "Show this phone's alerts on (name)?", with "No thanks" and "Allow". "Allow" needs the phone unlocked, and opens Android's page for notification access if that is still missing. A tap on the notification opens the same question in the offer sheet, which also opens by itself for it, once, if that was allowed;
- posts the computer's question about a web address while the app is not on screen, "Open (site) from (name)?", with the whole address and, where they apply, the lines about plain http, a device on this network and this phone itself. "No thanks" is always there. "Open" is only there when the site's name has at most 20 letters, the screen is at least 360 dp wide, the text is no larger than usual and there is nothing to say about the address, and it needs the phone unlocked. A tap on the notification opens the question in the offer sheet, which also opens by itself for it over the home screen;
- says that the computer rings this phone while the app is not on screen, with "Stop", which works on a locked phone. Swiping it away stops the ring too. Over the home screen the ring's whole screen opens by itself, by the same rule as a question;
- offers a screenshot that was just taken, while the computer is here and a folder was chosen (`shots/ShotsWatch.kt`): "Send this screenshot to (name)" with "Send", which needs the phone unlocked. A tap opens `SendCopiedActivity`, which sends that one file. A tap in the notification's first second doesn't count;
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

With "Only while SyncBridge is open" chosen in Settings, the service does not run, and nothing happens once the app is closed.

What the service needs is the group "While SyncBridge is closed" on the Permissions page: "Connect by itself", "Notifications", "Not stopped to save battery", "Run in the background" while someone has set the phone to stop the app, and "Start by itself" on phones whose maker is known to have such a page. See [The Permissions page](#the-permissions-page).

**Notification channels** (`link/Notices.kt`):

| Channel | Importance | For |
|---|---|---|
| `link` | Low | The quiet notification of the service, and the one that says the phone rang and nobody stopped it |
| `offers` | High | Files the computer offers. Android's settings call it "Files from your computer" |
| `questions` | High, or as `offers` was set if that is lower | "Questions from your computer": its questions about alerts and about a web address, and the offer of a new screenshot. It sounds as `offers` did |
| `ringing` | High, or as `offers` was set if that is lower | "Ringing": that the computer rings this phone, with "Stop". No sound and no vibration of its own, because the ringing itself is the sound |
| `copied` | Low | Text copied on the computer |
| `saved` | Low | Files that were saved without asking |

`questions` and `ringing` are each made once, no louder than someone had set `offers` (`noLouderThan`), and never touched again, so they are the person's from then on.

An app cannot lower a channel's importance once the channel exists. A channel named `clips` from an earlier version, which made a sound, is deleted when the app starts.

## Permissions

Source: `android/app/src/main/AndroidManifest.xml`.

| Permission | Why | When it is asked |
|---|---|---|
| `ACCESS_LOCAL_NETWORK` | From Android 17 on, nothing on the local network can be reached without it | Before looking for computers, with one sentence of explanation first. Later from its line on the Permissions page |
| `CAMERA` | Scanning the code on the computer. The camera is not required: a phone without one can pair by number | When the scan button is first tapped, or from its line on the Permissions page |
| `INTERNET` | Android requires it for any network socket. "Check for updates" also uses it, for its one request to GitHub | Granted at install |
| `ACCESS_NETWORK_STATE` | To call the computer again when the network changes | Granted at install |
| `CHANGE_WIFI_MULTICAST_STATE` | To hear the computer asking where this phone is | Granted at install |
| `FOREGROUND_SERVICE`, `FOREGROUND_SERVICE_CONNECTED_DEVICE` | Staying connected while the app is closed | Granted at install |
| `RECEIVE_BOOT_COMPLETED` | Starting with the phone | Granted at install |
| `POST_NOTIFICATIONS` | The question about a file, and the other notifications | Only after a tap: "Continue" on its line of the Permissions page, which comes once after the first pairing with a computer, or "Allow" on Home's card. Without it, files still arrive and wait in the app |
| `REQUEST_IGNORE_BATTERY_OPTIMIZATIONS` | To ask not to be put to sleep with the phone | Only when the person taps "Allow" on the line "Not stopped to save battery", on the Permissions page or on Home's card |
| `SYSTEM_ALERT_WINDOW` | Lets the question about a file, or about alerts, come up by itself over the home screen | Only when the person opens Android's page for it: from the line "Questions over your home screen" on the Permissions page, or from the hint under a file that waited in a notification |
| `PACKAGE_USAGE_STATS` | Tells whether the home screen is showing when a question arrives: the launcher was resumed last and not paused or stopped since. Nothing else is read, and nothing is kept | Only when the person opens Android's page for it, from the line "Usage access" on the Permissions page |
| `VIBRATE` | Vibrates when the computer rings a phone that is set to vibrate. The app's light ticks in the hand don't need it | Granted at install |
| `WAKE_LOCK` | Keeps the phone awake while a file is moving, and only then | Granted at install |
| `HIDE_OVERLAY_WINDOWS` | Keeps other apps' windows from lying over a control that allows something: the computer that's tapped to connect, the pairing number, a pairing link's question, a file's or the alerts question, the Alerts tab, Settings and Permissions | Granted at install |

Four more things are not permissions the app requests:

- **Notification access.** `link/AlertListener.kt` is a notification listener. Android starts it only after the person allows SyncBridge to read notifications, on a page of Android's own settings. The app opens that page (`openAlertAccess` in `settings/Permissions.kt`): SyncBridge's own entry where the phone has one, and otherwise the list of all apps. It does so from the switch and "Allow" on the Alerts tab, from "Continue" on the line "Reading notifications", and after "Allow" on the computer's question.
- **A package query.** The manifest declares that the app may list apps that have a launcher icon. The page with the apps (`alerts/AppsScreen.kt`) uses it. It also declares that it may ask which app is the home screen, for a question that opens over it.
- **The Screenshots folder.** Someone picks one folder in Android's own file picker, and Android lets the app read what is in that folder until it is given back (`takePersistableUriPermission`, for reading only). The app asks for no photos or storage permission. See the last line of the Permissions page.
- **The gyroscope.** "Hold to point" reads it 50 times a second, only while the circle is held. Android asks for a permission only above 200 readings a second.

The Play Store restricts apps that ask for the battery exemption.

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
| (the last line) | Screenshots folder | "Choose folder", then "Change folder" and "Remove". Gone: "Choose again" | Always |

- **What each line says is decided in `Needs.kt`,** without Android, so a test can go through it. `Permissions.kt` looks at the phone, again each time the app comes to the front. The page, its count in Settings, the page after pairing and Home's card all read the same one.
- **Refused twice, Android does not ask again,** and does not say so. The app works it out from whether an explanation is due before and after the question (`asked` in `Needs.kt`), keeps it as `refused_for_good`, and the button then says "Open settings". A question that was put away, with Back or a tap beside it, is not a no (`Asked.PutAway`). If Android said no within 0.4 seconds without having shown anything, the settings page opens at once.
- **"Start by itself" cannot be checked.** It says "Opened on (date)" after a visit and never "Allowed", and it is not in the count. If the maker's page does not open, Android's page for the app does.
- **After an update** the same page comes once (`AfterUpdate`), for someone who has a computer and never went through the first start: "SyncBridge now asks for everything at the start. These aren't allowed on this phone yet.", every line this phone doesn't allow yet, the Screenshots folder if none is chosen, and "Done". A switch someone chose is never listed. It is owed until "Done" or going back (`after_update_due`), and doesn't come at all when nothing is missing. A phone that was paired through a link from outside before it finished the first start gets this page too. A file that is offered meanwhile asks on top of it.
- **"Screenshots folder" is not one of Android's permissions,** and it is not in the count (`shots/FolderLine.kt`). "Choose folder" first shows a sheet that says where to go in Android's picker: "Pictures", "Screenshots", "Use this folder", and that on some phones "Screenshots" is inside DCIM. The picker opens at the folder this phone most likely keeps them in. Chosen, the line says "Chosen: (name)". If the folder is not the screenshots' own, it adds that only screenshots in it are offered. "Remove" gives the folder back to Android. If it was renamed or deleted, or the access was taken away in Android's settings, the line says "The folder isn't there any more".
- **Home's card** is there while something that is switched on is not allowed (`missing` in `Needs.kt`): the local network, then, with "Connect by itself" on, running in the background, notifications and the battery, then reading notifications if alerts are switched on. It names the first with its sentence and its button, and "And 2 more" leads to the page. For notifications it says "Files from (name) can't ask while SyncBridge is closed". The camera, the two lines for a question that opens by itself and the Screenshots folder are never on it.

## Components

| Component | Kind | What it is |
|---|---|---|
| `MainActivity` | Activity, exported | The launcher entry. Also opens for `syncbridge://` links, which is how the phone's own camera app can hand over a pairing code. Any app or web page can open such a link, so it is held and asked about, never used directly (see below). Portrait only |
| `share.SendActivity` | Activity, exported | Receives "Share" from other apps (`SEND` and `SEND_MULTIPLE`, any type). Shows a small sheet and closes by itself |
| `share.SendToMac` | Activity alias, off at first | The entry over selected text, labelled "Send to Mac" |
| `share.SendToComputer` | Activity alias | The same entry, labelled "Send to computer". The bridge turns on whichever fits |
| `share.OpenOnComputer` | Activity alias of `SendActivity`, exported, off at first | "Open on my computer" in the share menu, for plain text (`SEND`, `text/plain`). The bridge turns it on while the paired computer says that it opens web addresses. Text without exactly one web address gets "That isn't a web address." |
| `share.SendCopiedActivity` | Activity, not exported | "Send what I copied" on the quiet notification, and a tap on the offer of a new screenshot |
| `link.OfferActivity` | Activity, not exported | The question about a file, about showing this phone's alerts on the computer, or about opening a web address, as a small sheet with big buttons, and the whole screen while the computer rings. Other apps' windows are kept away from it |
| `link.AlertListener` | Service, bound by the system | Hears the phone's notifications |
| `link.LinkService` | Service, not exported | The foreground service |
| `link.Starter` | Receiver | Runs after the phone restarts or the app is updated |
| `link.Answer` | Receiver, not exported | "Take it" and "No thanks" on a notification about a file, "No thanks" on the ones about alerts and about a web address, and "Stop" while it rings |
| `link.CopyHere` | Receiver, not exported | "Copy here" on a notification |
| `androidx.core.content.FileProvider` | Provider, not exported, authority `com.nascent.syncbridge.pictures` | Lends the one picture from the computer that is on this phone's clipboard. It serves one folder, `clipboard-picture/` in the app's cache (`res/xml/picture_paths.xml`). No app can ask it by itself: Android gives each app that pastes the right to that one address |

There are two aliases over selected text because Android only takes the name of that entry from the manifest. The third alias is a second name for the share sheet, so that "Open on my computer" can stand beside "Send to my computer" and be switched off alone.

**What is taken from other apps.** An address that another app shares, or that is on the clipboard, is only opened if it is a `content://` address that isn't SyncBridge's own and doesn't lead through a chosen folder (`canBeLent` in `share/Lent.kt`). Android opens an address with whatever right SyncBridge has, so without this another app could name the picture in the cache or a file in the Screenshots folder and have it sent.

**A link that opens the app.** While the first start shows, and in the moment before the app knows what it shows, a link waits (`linkWaits`): its question, or its refusal, comes when the first start is over. Only the newest link is kept. It survives the screen being drawn anew and is gone if Android ends the app. One that waited longer than five minutes, which is how long the computer's code works, is dropped without a word (`stillAsked`), and so is the sentence about a refused one. `MainActivity` reads a `syncbridge://` link from the intent only when the screen is new (`savedInstanceState == null`, and not when opened from the list of recent apps) and in `onNewIntent`. A link that points at a local address is held, and the app asks "Connect to a computer?" over whatever it is showing, with the address from the link and, when a computer is paired, the name of the one it would replace. The question is `LinkQuestion` in `connect/ConnectScreens.kt`. Only "Connect" calls `Bridge.useCode`. "No thanks", going back, or tapping beside the question drops the link. A yes only counts once that question has been in plain sight for a second, and not while the screen is still opening (`onEnterAnimationComplete`, or 7 seconds if Android never says so), because the app that opened the link can hide the opening and catch a tap. Other apps' windows are kept away while it asks (`setHideOverlayWindows`). Links longer than 200 letters are refused. A held link is kept in the saved instance state, so it survives a rebuilt screen, and an answered one is not asked about again. A link that does not point at a local address, or is not a code, gets no question, and the phone says that the code points outside the network.

## The screens

**The first start** (`first/`) comes before anything else on a phone without a computer: a welcome, then a step for each thing the app needs that isn't allowed yet ("Find your computer", "Stay connected while SyncBridge is closed", "This phone's alerts on your computer", "Questions on your home screen", "New screenshots"), then "All set" with the five switches, all on. Each line on a step is the Permissions page's line, and only its button asks Android. "Not now" is always the lowest button and asks nothing. A step whose things are all allowed is left out, and a step goes on by itself 0.6 seconds after its last thing was allowed, unless a screen reader is on. The switches of "All set" are kept as `start_choices` and count for the next computer that's paired, also a remembered one, for which they can only switch things off; nothing is on while there's no computer. Going on names the step it leaves (`next(from)`), so going on by itself and a tap on "Next" in the same moment move one step, not two. If the app dies between the engine's pairing and the moment the computer gets its choices, the next start gives them to it (`isUnseenPairing`). In the debug app, "First start" under "Try" shows it again on a phone that has been through it.

**Before there is a computer** (`Stage.kt`, `connect/`). The states: asking for local network access, access refused, looking, nothing found, one computer found, several to choose from, the number while the computer's person answers, and pairing failed. Nothing is asked after pairing, and no page comes: the app goes to Home. The round button opens the camera (`connect/ScanScreen.kt`). `connect/Camera.kt` shows the back camera with CameraX and hands each picture's brightness to `connect/CodeReader.kt`, which finds the code with ZXing. ZXing is open source, which Google's ML Kit is not, so the app can be built for F-Droid.

**Once there is a computer** (`Shell.kt`). One bar at the bottom, always there.

| Tab | File | What it shows |
|---|---|---|
| Home | `home/HomeTab.kt` | The computer: its drawing, name and how things stand, "Disconnect" as an outlined button on a line of its own, a card while something that is switched on isn't allowed yet, and what the computer says about itself |
| Files | `files/FilesList.kt` | A slot where files from the computer come out, the list of everything that moved, and "Send files". Empty, it has a drawing: the slot, and the broken outline of a paper that hasn't come out of it |
| Clipboard | `clipboard/ClipboardScreen.kt` | One list of cards for both devices, text and pictures, with sync and clear in the top row. A picture's card has a small preview and its size, and "Send as a file" when it is over 5 MB or the computer doesn't take pictures. Empty, it shows the two devices, "Copy on one, paste on the other", and why the phone only sends by itself while it's in front |
| Alerts | `alerts/AlertsScreen.kt` | The switch "Show this phone's alerts on (name)". Off, a drawing of what it does. Switched on but not allowed by the phone, "Not allowed on this phone yet" with "Allow". On, when the last notification went and from which app, "Only while this phone is locked", and one row, "Apps" |
| Remote | `remote/RemoteScreen.kt` | Three modes: Trackpad, Slides, and Media with a computer that has media keys. Open only while the screen is in front, after the computer said yes. Until then, "Ask (name)" |

All five tabs are in the debug app and in the release app.

**The apps** (`alerts/AppsScreen.kt`) is a page of its own, behind "Apps" on the Alerts tab, which says how many are off. It has a search on top that filters with every letter, without minding capitals or accents, and one switch for each app. When nothing fits it says "No app called (what was typed)". The list is read once, beside the main thread, when the app opens (`alerts/PhoneApps.kt`), so it is there when the page opens.

**Light and dark.** Every colour is in `ui/theme/Look.kt`, once for light and once for dark. Scanning and the Remote tab are always dark.

**Help under a file** (`files/Hints.kt`). One line, once ever each: after the first file sent from inside the app ("From any app: Share, then Send to my computer"), after the first that had to be answered (it leads to "Take files without asking" in Settings), and after the first that waited in a notification (it leads to Android's page for showing over other apps). Nothing is said about what is switched on already. Until a file was sent from here, the front paper also lifts once by itself when Files opens, three times at most (`files/Nudge.kt`), and not with "Remove animations" on.

**The modes of Remote.** Trackpad has the switch "Pointer spot" with a computer that draws one, except while typing. Slides (`remote/SlidesScreen.kt`) has the time on top, which begins with the first slide that's turned, "Start over", "Next", "Back", and the round "Hold to point": while it is held, the gyroscope's readings move the computer's pointer and the spot is on. Gravity says where up is, so sideways is sideways however the phone is held, and a hand that is nearly still is evened out (`remote/Pointing.kt`). It is only there with a gyroscope and a computer that draws the spot. For a screen reader one tap begins and another ends. A line that teaches it shows until it was held once (`has_pointed`). Media (`remote/MediaScreen.kt`) has tiles for "Play or pause", "Previous", "Next" and "Mute", and the computer's volume as a bar: a tap sets it, a drag follows the finger, and the phone's volume keys go in steps of 5 (`remote/Level.kt`). While a finger is on the bar, and for a moment after, the computer's own word doesn't move it. Without a volume from the computer there is no bar, and the volume keys press the computer's keys.

**Settings** (`settings/SettingsPage.kt`), reached from the settings icon on any tab: "Connect by itself" (every time, or only while SyncBridge is open), "Look" (system, light, dark), "Take files without asking", "Let (name) ring this phone", "For the remote" with "Natural scrolling" and "Pointer speed" (Slow, Medium, Fast), "Permissions" with how many are allowed, where received files go, this phone's name, the version, and "Check for updates", which asks GitHub for the newest release only when it is tapped (`settings/Updates.kt`).

**Small sheets over other apps**: the send sheet (`share/SendSheet.kt`), the sheet of "Open on my computer" (`share/OpenSheet.kt`), and the offer sheet (`link/OfferActivity.kt`), which asks about a file, about alerts or about a web address.

**The computer's question about a web address** (`link/OpenQuestion.kt`, `link/WebQuestion.kt`): "Open (site) from (name)?", with the whole address under it as it came, and "No thanks" and "Open". The site is the host from the address, whole. A line is added for plain http, for a device on this network, and for this phone itself. With the app open it comes over whatever the app shows, after a pairing problem or the question about alerts was dealt with, and tapping beside it or going back means no. Otherwise it is a notification, and the offer sheet. A yes opens the address first, in the phone's browser, which is found with an address that no other app can claim. Only if that worked does the computer hear yes. If nothing opens web addresses, the phone says so and the computer hears no.

**"Open on my computer"** (`share/OpenSheet.kt`): the sheet shows the site and the address, and says "Asked. Look at (name)". Then "It opened on (name)", and it closes by itself, or what happened instead: the computer said no, nobody answered, SyncBridge there has to be updated, or it is away, with "Try again". Its button says "Close" and not "Stop", because the engine can't take the question back.

**While it rings** (`ring/RingScreen.kt`): the phone's drawing with rings around it, "(name) is ringing this phone", why there is nothing to hear when the phone is on silent, on vibrate or in Do Not Disturb, "It stops by itself after a minute", and one button, "Stop". Nothing behind it can be tapped, and going back stops it too.

**What lies over what.** A sheet or the ring's screen covers what is under it (`CoversTheRest` and `OnLayer` in `ui/InPlainSight.kt`). A yes to a question that comes unasked only counts once the question has been in sight for a second without anything of the app's own lying over it (`rememberInSight`). The tap that connects is such a yes: "Connect" under a computer that was found, and each row of the list, which has a second of its own that starts anew when another computer takes that row (`rememberRowsInSight` in `connect/ConnectScreens.kt`). On a notification the second counts from when it was posted (`link/Posted.kt`).

**The computer's question about alerts** (`alerts/AlertsQuestion.kt`): "Show this phone's alerts on (name)?", with "No thanks" and "Allow". With the app open it comes over whatever the app shows, and tapping beside it or going back means no. Otherwise it is a notification, and the offer sheet. A yes only counts once the question has been in sight for a second. After "Allow", Android's page for notification access opens if that is still missing.

The app goes to the Files tab when something is offered. It vibrates when a file lands or fails (`Touch` in `ui/Motion.kt`), following the phone's own vibration setting.

## Settings kept on the phone

`SharedPreferences` named `settings`:

| Key | Default | Meaning |
|---|---|---|
| `connects_by_itself` | On for a computer that was just paired | Stay connected while the app is closed. Not set without a computer, and removed on disconnect |
| `syncs_clipboard` | On | Copied text goes across by itself |
| `takes_without_asking` | On for a computer that was just paired | Take files from this computer without a question. Off without a computer |
| `on_from_start` | Off | Set once the choices from before everything started switched on were brought along: on the first start of that version, the paired computer and the remembered ones got "Take files without asking", and "Connect by itself" unless "Only while SyncBridge is open" had been chosen |
| `shows_alerts` | Off without a computer, on for a computer that was just paired | Send notifications to the computer |
| `may_ring` | On | "Let (name) ring this phone" |
| `natural_scrolling` | On | Two fingers move the page as on the phone. It belongs to the phone, not to one computer |
| `pointer_speed` | `Medium` | `Slow`, `Medium` or `Fast`: the pointer goes 0.6, 1 or 1.6 times as far for the same finger |
| `screenshots_folder` | Not set | Android's address for the folder that was chosen for screenshots. Removed by "Remove" |
| `has_pointed` | Off | The circle on Slides was held once, so the line that teaches it doesn't come again |
| `choices_of`, `known_computers` | Not set | Whose choices the switches above are, by fingerprint, and the choices kept for the last five computers. "Connect by itself", "Take files without asking", alerts, clipboard sync and ringing come back from there when the same computer is paired again |
| `last_alert`, `last_alert_app` | Not set | When the last notification went to the computer, and from which app. Removed on disconnect and on pairing with a new computer |
| `after_update_due` | Off | The page after an update is still to be shown, once, to someone who has a computer and never went through the first start |
| `first_done`, `first_at`, `first_steps` | Not done | Whether the first start is over, and where someone is in it. A phone that has a computer counts as done |
| `leaving` | Not set | The fingerprint of the computer that's being disconnected, from the tap until the engine was told. A start that finds it finishes the disconnect, with nothing on, and never takes that computer for one that was just paired |
| `start_choices` | Everything on | The switches of "All set", a letter for each that's on, until the next computer is paired. One that was never here starts with them. One that's remembered keeps its own choices, with whatever was switched off on "All set" switched off for it too. Then they're removed |
| `tried` | Nothing | Which things were asked for on a line and not allowed, so the line can say so |
| `refused_for_good` | Empty | Which of local network, notifications and camera Android no longer asks about |
| `autostart_opened` | Not set | When the phone maker's "start by itself" page was last opened from the app |
| `hints_seen` | Empty | Which lines of help under a file were shown |
| `files_nudges`, `files_has_sent` | 0, off | How often the front paper lifted by itself, and whether a file was ever sent from Files |
| `theme` | System | The "Look" choice |

A second file named `alerts` holds two choices of the Alerts tab: "Only while this phone is locked" and the apps told to keep quiet. `link/AlertChoices.kt` reads and writes it. The tab's main switch is `shows_alerts` in the first file.

The identity and the paired computer are in `engine/` in the app's private files. The backup rules (`res/xml/backup_rules.xml`, `res/xml/data_extraction_rules.xml`) leave that folder out of cloud backups and device transfers, because a copy could pretend to be this phone. They leave out both preference files too. A restored phone has no computer, so the next one starts like a new one, with the Permissions page after pairing, and it starts with the alert switches as they are on a new phone. The "Look" choice is in the same file and is not restored either.

## The pretend computer

Source: `android/app/src/debug/java/com/nascent/syncbridge/TryOut.kt`.

The debug app has a "Try" chip at the side of the screen. Before pretending it also offers "First start", which shows the first start again as a new phone would see it (what it puts aside is kept in the settings as `try_aside…` and put back by "Stop pretending", or at the next start), and "After an update", which shows the page an updater gets. It swaps the real bridge for `Pretend`, a `Bridge` with no network behind it, to see the screens and movements before there is a real computer. Nothing leaves the phone. Its chips: no, one or three computers nearby (the pretend computer's person says yes four seconds after its number shows), disconnecting there, fail to connect, offers of several kinds (also one that waited while the app was closed), copy on the computer, alerts (not allowed, the computer's question, a notification that went), reconnecting, away, here, the remote's answers, an engine that can't start, and stop pretending. Also: a picture copied on the computer, the question about a link (an ordinary one, a router's, a very long one), ringing with a sound and on silent, and a computer that does or doesn't take pictures, have media keys, say its volume and draw a spot.

The release app does not contain it. Its `TryOut` passes the real bridge straight through.

This is different from a "stand-in computer", which is a real program on a computer that speaks the protocol. See [glossary.md](glossary.md).

### Whether notifications may be read

The app goes by Android's own list of the apps that may read notifications, and looks at it again whenever a screen comes to the front. It doesn't go by whether its listener is attached. Android can set the listener aside while the access stays given: the app asks for exactly that when it was stopped on purpose, so that it stays stopped. When the app is opened again, and whenever access is given and the listener isn't attached, it asks Android to attach it (`EngineBridge.lookAtAlertAccess`).

## What Android stops

| Rule | What the app does about it |
|---|---|
| Android 10 and later lets no app read the clipboard in the background | The phone's copies go up only while the app is in front (`SendWhatWasCopied`). Writing the clipboard is allowed in the background, so text from the computer still lands |
| A closed app may not open a screen by itself | The offer sheet opens by itself only over the home screen, with "Questions over your home screen" and "Usage access" both allowed. Otherwise the notification is tapped |
| The clipboard holds a picture as an address, not as the picture | A picture from the computer is written to the app's cache and lent through a `FileProvider` that isn't exported |
| An app can't be told when a screenshot is taken without a photos permission | The person picks the Screenshots folder once in Android's file picker. The app lists that folder when Android says something changed, at most every 4 seconds |
| A notification's title is cut off when it is long | "Open" stands on the notification about a web address only when the site's name surely fits. Otherwise the sheet asks |
| Android can refuse to start a foreground service from the background | The app tries, logs the refusal, and starts the service with the next visit |
| Notifications need permission on Android 13 and later | Asked after a tap on the Permissions page or on Home's card, never by itself. Without it, offers wait in the app |
| The local network needs permission from Android 17 on | Asked before looking. Refused, nothing can connect, not even by scanning |
| Apps may not write to shared storage freely | A single file goes through MediaStore. A folder is written by path into `Download/SyncBridge`, which apps may do for their own files since Android 11 |
| Paths from other apps could point at this app's own files | Only `content://` addresses are taken from the share menu and the clipboard, and none of SyncBridge's own or through a chosen folder |
| Some phone makers stop background apps whatever an app does | The Permissions page has the battery exemption, and "Start by itself" on phones whose maker is known to have a page for it |

## Tests

`android/app/src/test/java/com/nascent/syncbridge/connect/CodeReaderTest.kt` reads pictures of the desktop's stylised QR code, also from the side, small and noisy. `clipboard/WebAddressTest.kt` checks which copied texts may be opened as a web address, `files/OpenTest.kt` which files are never opened, and `settings/AutostartTest.kt` which phones have a page for starting by itself. `link/LocalAddressTest.kt` checks which pairing codes may be used: local addresses pass, and a public address, a host name, an empty host and a malformed link are refused. `settings/NeedsTest.kt` goes through the lines of the Permissions page, their buttons, the count, Home's card, and when a no is for good. `link/QuestionsTest.kt` checks when the computer hears yes about alerts, and the wait after a no to the remote. `alerts/AlertsTest.kt` checks the three states of the Alerts tab and the search on the page with the apps. `files/HintsTest.kt` and `files/NudgeTest.kt` check the help under a file and the paper that lifts. `ui/LookTest.kt` works out the contrast of the colour pairs in light and dark. The rest: `alerts/PhoneAppsTest.kt` (the list of apps is only asked for what's new), `clipboard/OnClipboardTest.kt` (what "Send what I copied" finds), `connect/ProblemTest.kt` (the words for a failed pairing), `link/PassedAlertsTest.kt` (notifications that are taken away or posted anew), `link/StoppedTest.kt` (staying stopped) and `remote/PadTest.kt` (what fingers become on the trackpad).

Also: `clipboard/PicturesTest.kt` (a picture's first bytes, one that says it's huge, the states of its card), `clipboard/PictureShelfTest.kt` (only one file, under a name made here, and how a picture on its way ends), `link/WebQuestionTest.kt` (the host, what is said about an address, when "Open" may stand on the notification, an address beside a page's title), `link/RingingTest.kt` (the phone's setting decides the sound, a new channel is never louder than the old one, only a ring nobody stopped leaves a notification), `link/PostedTest.kt` (a tap counts after a second), `link/ChoicesTest.kt` (ringing is on from the start and a no is remembered), `link/HomeScreenTest.kt` (when a question opens over the home screen), `remote/ModesTest.kt` (Media only with its keys, the bar and its steps, the clock), `remote/PointingTest.kt` (what turning the phone becomes), `share/LentTest.kt` (which addresses from other apps are taken), `shots/ScreenshotsTest.kt` (what counts as a screenshot, once and only right after, the 4 seconds between looks) `settings/UpdatesTest.kt` (versions are compared as numbers, only a page of SyncBridge's own releases is opened, what each answer from GitHub means) and `ui/PlainSightTest.kt` (a covered question starts its second anew).

