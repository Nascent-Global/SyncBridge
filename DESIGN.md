# SyncBridge: the design specification

One system for the Android app and the desktop app. Pictures and code are held to this page. `CLAUDE.md` outranks it: where the two disagree, `CLAUDE.md` is right and this page is wrong.

Written on 2026-12-26, after round eleven was judged bad. Nothing here is built. Every change to how a screen looks still needs its picture and the owner's yes (rule 2).

**How to read it.** A choice names its source in square brackets. `[rule 10]` and `[ruling]` point at `CLAUDE.md`. `[round 4]` points at `design/android/round4.py`. The other keys are pages of published guidance, listed with their addresses in "Sources" at the end. Three marks say how sure a statement is:

- *read*: read in the code or the notes, with the file named
- *inferred*: my reading of the history, not something written down as decided
- *not checked*: nobody ran it, or I couldn't confirm it

Colours and contrast numbers were worked out for this page with the WCAG formula. Nothing was looked at on a device.

---

## 0. Rulings

Everything the owner has decided about the interface, and where it was said. Section 0.1 repeats `CLAUDE.md`. Section 0.2 is what the history holds and `CLAUDE.md` doesn't say yet. Section 0.3 is round eleven, sorted into what was objected to and what wasn't.

### 0.1 In CLAUDE.md today

| # | Ruling | Where |
|---|---|---|
| 1 | No made-up data in the app. An empty screen is personal and can be used. Mockups may use made-up content | Rule 1 |
| 2 | A picture before the look changes, and the owner's yes. A fix for something broken needs none | Rule 2 |
| 3 | Phosphor icons, regular weight, for every small icon in both apps. No status pill with a glowing dot, no small capital labels above sections, no rows of identical cards, no gradient text, no glass for decoration, no coloured stripe down one side of a card | Rule 3, and the last row of the table of rulings |
| 4 | The motifs carry the look: the slanted edge where things pass between the devices, papers, the slot, the lit laptop, violet for "live, or yours to press". The slanted edge is not decoration for every screen | Rule 4 |
| 5 | Closing keeps it running, stopping keeps it stopped. Out of range, no repeated notifications | Rule 8, 2026-12-26 |
| 6 | Plain words, short, about the person's things. An error says what happened and what to do next. The computer's real name where it fits | Rule 9 |
| 7 | Nothing is implicit. Every permission is asked for by the app, up front, with one sentence of why, a button that asks or opens the exact settings page, and a line that shows whether it's allowed. Nobody is told to go and find a setting. The app guides with motion that explains, not text to read first | Rule 10, 2026-12-26 |
| 8 | A feature that shows has to work, also in the debug app | Rule 11, 2026-12-26 |
| 9 | Improve, don't only restore, and argue from published guidance. "It looks better" is no argument | Rule 12, 2026-12-26 |
| 10 | The phone's Home has no "Send files" and no "Send what's copied" rows. Home is about the computer | Before round 6. Again 2026-12-26 |
| 11 | The phone's Files screen has no labels at the slot or at the papers. Nothing may look cut off there | `BUILD.md`: "one screen with no halves and no labels". Again 2026-12-26 |
| 12 | "Disconnect" is a control that can't be missed, never quiet words | `BUILD.md`: "always visible". Again 2026-12-26: "feels hidden" |
| 13 | Dark mode is not near-black | 2026-12-26 |
| 14 | A list is there at once. No lag while it fills | 2026-12-26, the apps on the Alerts tab |
| 15 | The Alerts tab's look is not good enough | 2026-12-26 |
| 16 | The remote (trackpad and slides) works | 2026-12-26 |
| 17 | No Quick Settings tile | Set aside after round 8 |
| 18 | One word for each thing, the same in both apps | The table of words in `CLAUDE.md` |
| 19 | Nothing arrives without a yes, nothing leaves the network, nothing is queued for later. Every state has a screen. Every gesture also has a button. 48 dp targets, 4.5:1 text, text at twice the size fits, "Remove animations" gives short fades, a screen reader reads every state. Springs that can turn around, 150 to 250 ms for ordinary changes, nothing moving at rest | "Rules of the craft" |

### 0.1a The owner's answers on round twelve, 2026-12-26

These overrule anything further down that says otherwise.

| # | Ruling | Changes |
|---|---|---|
| R1 | The phone's empty Files screen shows a drawing of nothing-here-yet in the app's own motifs, instead of the sentence "Nothing has moved yet" | 4.3 |
| R2 | The send button on Files carries "Send files", at the size drawn in round 12 | Question 10 |
| R3 | The long list on Files, as proposed | 4.3 |
| R4 | The phone's Alerts tab has no list of apps. One row, "Apps", leads to its own screen with the apps and a search that filters while typing | 4.5 |
| R5 | "Ask (name)" for the remote, as proposed | 4.6, question 5 |
| R6 | Dark is set B | 5.2, question 1 |
| R7 | The desktop as proposed in round 12, with nothing on it that doesn't work | 4.8 to 4.16 |

Not answered, so they stay as they are in the app today: the chosen tab's icon (question 2: regular), the mark on a tab (3: none), the battery question (4: as today), turning sideways (6: upright), the bar's words at large text (8: as today), the row of colours on Home (9: kept), and the fill of a quiet button on the desktop (grey). The words of question 7 are used, because the approved pictures have them.

### 0.2 Decided in the history, and not in CLAUDE.md

Each was *read* in the file named. Whether the owner said yes in so many words is only recorded where the notes say "built from".

**The phone**

| # | Decision | Where |
|---|---|---|
| P1 | One bar at the bottom, always there and always the same: Home, Files, Clipboard, Alerts, Remote. "Nothing turns into it, and it never moves" | `default.py`, 2026-12-25. `BUILD.md`, "The default layout" |
| P2 | Why Home has no send rows: "Files and Clipboard now start everything themselves, so Home only repeats them. It needs a job nobody else has, or it should go" | `round5.py`, the page's first sentence |
| P3 | Home is a page about the computer, in the manner of fastfetch, "in the app's own style": the violet header carries the drawing, the name and Disconnect. The facts follow in two columns with thin bars for memory, disk and battery | `round6.py`, option 1. `BUILD.md` names round 6 as what Home was built from |
| P4 | The header is the one big shape, with the slanted edge: violet while the computer is there, grey when it's away | `default.py`. `BUILD.md` |
| P5 | The state is plain words under the name. The lit screen already says "connected", so there's no status dot | `BUILD.md`, "Home" |
| P6 | Files: the slot alone on top, what moved in the middle newest first with an arrow for the direction, three compact papers tucked behind the send button. Flick one up, or tap the button | `round3.py`, `round4.py`. Built from round 4 |
| P7 | What the computer sends is a speech bubble under the slot, with its tail pointing up at it, in the darker shade that belongs to the computer. Question, then progress with a cross. Then the bubble goes and the file joins the list | `round7.py`. Built from it |
| P8 | The app goes to Files when something is offered | `BUILD.md` |
| P9 | "Take files without asking" is a switch in Settings. It belongs to one computer, and is off again after disconnecting | `round7.py`. Built from it |
| P10 | Clipboard: one list of cards for both devices. Darker cards are the computer's and have a copy icon. Lighter ones are this phone's and have a send icon. Sync and Clear are two icons in the top row | `round4.py`. Built from it |
| P11 | Clipboard and Alerts have no title. On Alerts "the question is the heading" | `round2.py`. Approval not recorded: *inferred* |
| P12 | Clipboard sync is on by default | `BUILD.md`. Commit cf93957 |
| P13 | Settings has "Look": System, Light, Dark | `round2.py`. `BUILD.md` |
| P14 | Sending from outside the app is a small sheet over the other app. The main app doesn't open | `round9.py`. Built from it |
| P15 | A file's question with big buttons is the same kind of sheet | `round10.py`. Built from it |
| P16 | "Keep SyncBridge running" is a page in Settings. Each line shows whether it's done | `round9.py`. Built from it. Since round twelve the page is "Permissions" (4.7) |
| P17 | Every feature has the computer small at the top, with its state in words and the way to Settings | `default.py`. `BUILD.md` |
| P18 | Trackpad and Slides share the Remote tab, "because six tabs don't fit" | `BUILD.md` |
| P19 | Scanning, Trackpad and Slides are always dark | `BUILD.md`, "Look" |
| P20 | Wallpaper colours stay off, "so SyncBridge always looks like itself" | `BUILD.md`, "Look" |
| P21 | Android's own font, in four sizes: title, heading, body, small | `BUILD.md`, "Look" |
| P22 | No sounds. Vibration has four meanings and follows the phone's own setting | `BUILD.md`, "Touch" |
| P23 | "There are no welcome pages and no account" | `BUILD.md`, "First time" |
| P24 | One computer nearby gets the whole screen. Several are a plain list. "A carousel was tried and dropped: it hid the others off screen" | `choose.py`. `BUILD.md` |
| P25 | Phones stay upright for now | `BUILD.md`, "Order of work" |
| P26 | A "yes" to a pairing number in its first 0.6 seconds doesn't count | `BUILD.md`, "The bridge" |

**The desktop**

| # | Decision | Where |
|---|---|---|
| D1 | Without a phone there's only the Connect screen. One phone at a time | `pair.py`. `BUILD.md`, step 3 |
| D2 | Files is one living picture: Send and Receive share the screen with a slanted edge between them, and the busy side grows | `BUILD.md`, step 2 |
| D3 | On the desktop, Send and Receive explain themselves with four signs: a label with an arrow on each half, a real "Choose files" button, arrowheads that point the way files travel, a dashed frame for dropping | `clearer.py`. Ruling 11 names the phone's Files screen, not this one |
| D4 | The phone is in the sidebar with its name, its battery and Disconnect. Under it Files, Clipboard and Alerts. Settings at the bottom | `next.py`. `BUILD.md` |
| D5 | Trackpad and Slides stay out of the sidebar "until they do something" | `next.py`, line 13 |
| D6 | Clipboard cards as on the phone. Settings in groups: this computer, with the phone, files, about | `next.py`. Built from it, "nobody has seen them on a screen" (`docs/status.md`) |
| D7 | The Dock follows the window, "and isn't a choice" | `BUILD.md`, "Settings screen". Round 10 drew a switch first |
| D8 | A file from the phone is asked about in a bubble under the menu bar icon. Files from the Finder go through a small window, 340 wide | `round10.py`. Built from it |
| D9 | Light or dark follows the computer. There's no setting | `docs/features.md`. Round 11 on the desktop |
| D10 | Focus never comes by itself to a question about a file or a number, so typing can't answer it | `BUILD.md`, "Round eleven" |
| D11 | Nothing moves at rest. Only the signal on Connect moves, while it looks | `BUILD.md`, step 2 |
| D12 | The violet half of Files looks the same in light and in dark | `theme.rs`, the comment on `sheet` |
| D13 | The QR code is dark on white in both looks | `theme.rs`, the comment at the top |
| D14 | "Ring my phone" isn't built. "It's not decided" | `BUILD.md`, "Round eleven" |

**Said on 2026-12-26 and not yet a line in CLAUDE.md**

| # | The owner's words | What it asks |
|---|---|---|
| N1 | "where is the new suggested features" | A new feature must be findable in the app without knowing it's there. Section 3 answers this |
| N2 | "ask about the permissions in mac app to allow what is needed, have it open the respective settings page" | Rule 10 holds for the desktop as much as for the phone |
| N3 | "the swipe paper has a cutoff just below the whats send here label" | The cut is at the papers, and the label above them is one of the labels that were ruled out |

### 0.3 Round eleven

| Objected to on 2026-12-26 | Where it was drawn |
|---|---|
| "Send files" and "Send what's copied" back on Home | `round11.py`: "The two things people come for, then the facts" |
| "Disconnect" as a word without a shape, and waiting at the end of the page | `round11.py`: "'Disconnect' waits at the end of the page". `HomeTab.kt` line 183: "only a word" |
| A line at the slot and a line at the papers on an empty Files screen | `round11.py`: "One line at each end". `FilesList.kt` lines 106 to 110 |
| The dark colours | `Look.kt`, `theme.rs` |
| The Alerts tab, and its list of apps | Not drawn in round 11. `AlertsScreen.kt` |

Not objected to, so they stand until the owner says otherwise (*inferred*): the file question with the whole name on up to three lines and "No thanks"; opening a received file with a tap; the grey "is away" card with "Try again"; the two shades of Clipboard cards in the dark being further apart; the question before a pairing link is used; "SyncBridge couldn't start"; the layouts for large text; on the desktop the looks of controls, the keyboard, "Open" on web addresses, and "Hide, keep sending".

---

## 1. Who it is for

Someone with an Android phone and a Mac or a Linux computer, who is in the middle of something else. A photo is on the phone and wanted on the computer. A link is on the computer and wanted on the phone. The phone buzzed while both hands are on the keyboard. They are not technical, they open the app rarely, and they meet it at its edges: a share menu, a notification, a bubble under the menu bar. **The pain:** moving one small thing between two devices on the same desk takes a cable, a cloud account or a message to oneself, and the tools that avoid those make people set up permissions and settings they don't understand before anything works. (`PRODUCT.md`, "Users".)

---

## 2. The flows

### 2.1 What "up front" means here

Rule 10 says every permission is asked for by the app, up front. The guidance pulls two ways, so the order is argued here once.

| The guidance says | Source |
|---|---|
| Ask in context, when the person starts the thing that needs it. Don't ask for everything at startup | [AND perm] [AND perm-notes] |
| Asking at first launch is right only for what the app can't work without, and the reason must be plain | [HIG privacy] [HIG onboarding] [NNg perm] |
| A prompt that follows the person's own tap feels expected. Several prompts in a row at launch alarm people | [NNg perm] |
| Explain the benefit before the system's prompt, in one sentence about the person, not the technology | [AND perm] [HIG privacy] [NNg perm] |
| Refused twice on Android, the system's prompt never shows again. So a wasted ask is lost for good | [AND perm] |
| After a refusal, say which feature is off and make it easy to allow later, with a way to the exact place in settings | [NNg perm] [AND perm], "Handle permission denial" |
| After a refusal, don't nag, don't block the screen, and don't push people to settings to change their mind | [AND perm] |

**What this page does with it.** "Up front" means the app raises each permission itself, the first time it has a reason, and always shows how it stands. It doesn't mean five prompts on the first screen.

1. **What nothing works without is asked at the start**, with its sentence first: the local network, on both devices [HIG privacy] [NNg perm] [AND lnp].
2. **Right after pairing, one page lists what the chosen way of working needs.** Each line has a sentence, its state and one button. Nothing on it fires by itself: every system prompt follows a tap [NNg perm]. The page has "Done" from the first moment, so it never blocks [AND perm]. This is the page called **Permissions**, and it stays in Settings afterwards.
3. **What belongs to one feature is asked on that feature**, when it's switched on or first used: the camera at the scan button, notification access at the Alerts switch, Accessibility at the remote's switch [AND perm] [AND special] [HIG privacy].
4. **A refusal becomes a line where the feature is**, with the one button that fixes it. The app never opens settings by itself, never asks twice in one visit, and never covers the screen [AND perm] [NNg perm].

Where Android and Nielsen Norman disagree about a way to settings after a refusal, this page follows Nielsen Norman and rule 10: the line and its button are always there. It follows Android in everything about pressure: no repeats, no blocking, no opening by itself.

Apple's pre-prompt rule (one button, no cancel, never the word "Allow") is written for a screen that covers the app [HIG privacy]. Android wants a way to say no on the same kind of screen [AND perm]. Here the sentence is a line in a list, not a covering screen, so there's nothing to cancel. The button says what happens next: "Continue" before a system prompt, "Open settings" before a settings page.

### 2.2 Every permission

"Knows" is how the app finds out, so the line can show it. The app looks again every time it comes back to the front [AND special].

**Android**

| What | Asked when | The sentence | The button opens | Knows by | When refused |
|---|---|---|---|---|---|
| Local network (Android 17 and later) | Start of Connect, before looking | "SyncBridge uses your Wi-Fi to reach your computer. Nothing leaves this network." | "Continue": Android's own prompt for `ACCESS_LOCAL_NETWORK`. After two refusals: the app's page in Android's settings, and the line names the entry there, "Permissions, then Nearby devices" | `checkSelfPermission` | Connect shows "SyncBridge can't reach your computer without this", the button, and nothing else to tap. Scanning is off too, and says why |
| Camera | The scan button is tapped | "The camera reads the code on your computer's screen. Nothing is recorded." | Android's prompt for `CAMERA`. After two refusals: the app's page in settings | `checkSelfPermission` | The scan screen says so, offers "Look nearby instead", and the way to settings (as today) |
| Notifications (Android 13 and later) | Permissions page, after "Yes, every time" | "When SyncBridge is closed, a file from (name) asks to be taken in a notification." | "Continue": Android's prompt for `POST_NOTIFICATIONS`. After two refusals: Android's page for this app's notifications (`ACTION_APP_NOTIFICATION_SETTINGS`) | `areNotificationsEnabled()` | Files still arrive and wait in the app. Home shows one line: "Files from (name) can't ask while SyncBridge is closed" with "Allow" |
| Not being stopped to save battery | Permissions page, under notifications | "Some phones stop apps to save battery. This keeps (name) connected. It costs a little battery." | "Allow": Android's own yes-or-no question (`ACTION_REQUEST_IGNORE_BATTERY_OPTIMIZATIONS`). See question 4 in section 7 | `isIgnoringBatteryOptimizations()` | The line stays "Not allowed". Nothing else changes. If the link then drops while the app is closed, Home says so once it's opened |
| Running in the background being restricted by the person | Looked at when the app opens, and on the Permissions page | "This phone is set to stop SyncBridge in the background." | "Open settings": the app's page in Android's settings, where battery use is. *Not checked* which call reports this on each Android version | *Not checked* | The same line, on Home and on the page |
| Starting by itself (phone makers with their own page) | Permissions page, last line, only on phones whose maker is known to have one | "(Maker) phones need telling that SyncBridge may start by itself." | "Open": that maker's page (`autostartPages` in `settings/Permissions.kt`). If none opens: the app's page in settings | It can't be known. The line never claims "Allowed". It says "Opened on (date)" after a visit | Nothing. The risk is in section 6 |
| Reading notifications | The Alerts switch is turned on | "To show this phone's alerts on (name), Android has to let SyncBridge read them. You switch SyncBridge on in the list that opens." | "Continue": Android's page for this one listener (`ACTION_NOTIFICATION_LISTENER_DETAIL_SETTINGS`), or the list of all of them where that's missing | The bridge's `alertsNeedAccess` | The switch stays off and says "Not allowed on this phone yet" with "Allow". Never "look for it in settings", which is what `alerts_no_page` says today |
| Showing over other apps | Offered, never pushed: a line on the Permissions page, and once under the first file that had to wait in a notification | "A file's question can come up with big buttons over what you're doing, instead of waiting in a notification." | "Open settings": `ACTION_MANAGE_OVERLAY_PERMISSION`. On newer Android this may open the list of apps, not this app's line. *Not checked* | `Settings.canDrawOverlays` | Nothing is lost. The question stays in the notification |

A phone that installed the app from outside a store may grey out notification access and show "Restricted setting" (Android 13 and later). *Not checked* on the owner's phone. If it happens, the line has to say so and open the app's page, where the restriction is lifted. This must be tried before the Alerts flow is called done.

**macOS**

| What | Asked when | The sentence | The button opens | Knows by | When refused |
|---|---|---|---|---|---|
| Local network (macOS 15 and later) | First start, on Connect, as the search begins | The system's own prompt carries it. Today's text: "SyncBridge looks for your phone on this network, and sends files to it." (`bundle-mac.sh`). Proposed: "SyncBridge finds your phone on this network and moves files, copied text and alerts between them." | macOS's own prompt, which comes with the first search [TN3179]. Later: `x-apple.systempreferences:com.apple.preference.security?Privacy_LocalNetwork` (as `nearby.rs` does today) | There's no call that tells [TN3179]. The app infers it from the network's refusals | Connect shows "SyncBridge isn't allowed to use the local network yet" and "Open settings" (as today). The code and the signal stand still |
| Notifications and banners | The first time Alerts has a reason: the Alerts screen is opened with the switch on, or the phone turns its alerts on. Not at the first alert, where the prompt comes and goes unseen (`docs/status.md`, known gaps) | "Alerts from (phone) show like this Mac's own. macOS will ask once." | "Show me one": the app posts one notification of its own, "This is how alerts from (phone) look", which makes macOS ask while the person is looking. Later: `x-apple.systempreferences:com.apple.Notifications-Settings.extension?id=com.nascent.syncbridge` (as today) | macOS can report whether notifications are allowed and whether banners are on. The app doesn't ask today, and whether GPUI 0.3.0 lets it is *not checked* | The list in the app still fills. A line on Alerts: "Not allowed: alerts only show in this list" with "Open settings". Today's "No banners?" line guesses. It should state |
| Accessibility, for the remote | "Let (phone) control this computer" is switched on | "To move the pointer and press keys for you, macOS has to trust SyncBridge. You switch it on in the list that opens." | "Continue": the system's own prompt, which leads to Privacy & Security, Accessibility [AX]. Later: `x-apple.systempreferences:com.apple.preference.security?Privacy_Accessibility` (*not checked*, same scheme as the two above) | `AXIsProcessTrusted()`, asked again whenever the window comes forward [AX] | The switch stays off: "Not allowed on this Mac yet". The phone's Remote tab says the same, with the computer's name |
| "SyncBridge" in the Share menu | A line on the Permissions page. Optional | "Send from the Share menu in the Finder and other apps." | "Open settings": System Settings, General, Login Items & Extensions. No app can switch this on by itself (`BUILD.md`) | `pluginkit` lists it once it's on (`BUILD.md`). Whether the running app may ask is *not checked* | Nothing is lost. "Open With", the right-click entry and dropping on the window still work |
| Opening at login | A switch on the Permissions page and in Settings | "SyncBridge starts with this Mac, without a window, so files can arrive." | The switch does it. macOS then says in a notification of its own that a login item was added | The LaunchAgent file is there (`startup.rs`). If the person switches it off in System Settings, the app can't see that today: *not checked* | The switch is off. The app works while it's open |
| The Downloads folder | When the first file is saved | *Not checked* whether macOS asks an app like this one before it writes into Downloads. If it does, the sentence belongs in the bundle, and a refusal must read "Couldn't save in Downloads/SyncBridge" with the way to settings | | | |

**Linux, where it differs.** Notifications, the clipboard and the network need no permission. There's no page to open for a firewall, so a blocked port can only be named, not fixed: *not checked*, Linux was never run. Without a tray, closing the window quits, and Settings has to say so in a line instead of pretending (`docs/status.md`). The remote on X11 needs nothing. On Wayland each desktop asks in its own way: *not checked*, and it has to be tried before the remote is shown on Linux at all [rule 11].

### 2.3 First opening, to a thing having moved

**The computer first.** The phone can't do anything until a computer shows a code or is found.

| Step | The person sees | The person does | Never left to work out |
|---|---|---|---|
| 1 | The desktop opens on Connect: the code, "Open SyncBridge on your phone", and the signal looking. macOS asks about the local network | Allows it | Why macOS is asking: the prompt's sentence says it. If refused: what's off and the button to the page |
| 2 | The phone opens on Connect. On Android 17 the sentence about Wi-Fi, then Android's prompt | Taps "Continue", allows | That nothing leaves the network |
| 3 | The phone shows the computer by name with "Connect", or the scan button | Taps "Connect", or scans | Which computer it is: its real name. That scanning is the other way |
| 4 | Both show "Does (name) show (number)?" | "Yes, they match" on both | What the number is for: one sentence under it, "So nobody else can pretend to be your computer" (proposed) |
| 5 | The rings close in, the laptop lights, one firm double tap in the hand | Nothing | That it worked: motion, light, touch and the word "Connected" [NNg status] |
| 6 | "Connect by itself from now on?" (as today) | Picks one | What each answer costs: the small notification |
| 7 | **Permissions**, once: the lines that answer needs, each with its state and one button, and "Done" | Taps what they want, then "Done" | Where this page is later: its last line says "You'll find this in Settings" |
| 8 | Home. The laptop is lit | Looks | What to do next: the bar's five words, and step 9 |
| 9 | The first time Files is opened: the front paper lifts and settles once, and a paper peeks out of the slot once (section 4.3) | Flicks a paper up or taps "Send files", picks a photo | Where sending is and where files come out, without a label |
| 10 | The paper leaves upward, the row shows the file going, then "It arrived". One firm tap. On the computer the file is in the bubble, then "Saved in Downloads/SyncBridge" with "Show" | Nothing | That it arrived, and where it is |

Steps 7 and 9 are the whole guide. There are no welcome pages (P23) [NNg onboarding] [HIG onboarding].

The desktop has its own step 7: after the first pairing, the big window shows its Permissions lines once, over Files, with "Done" (section 4.14).

### 2.4 Every day

| Flow | The person sees | The person does | Never left to work out |
|---|---|---|---|
| A file to the computer | Any app's share sheet has "Send to my computer". A small sheet shows it going, then closes | Shares | Whether it went. If the computer is away, the sheet says "(name) is away. Nothing is kept for later" and offers "Try again" |
| A file to the phone | App open: a paper comes out of the slot, and a bubble asks with the whole name, "No thanks" and "Take it". App closed: a notification with the same two answers, or the big-button sheet | Answers | Who is asking and what it is. Where it was saved: the row says "Saved in Download/SyncBridge", and a tap opens it |
| Copied text, computer to phone | Nothing. It pastes | Pastes | That sync is on: the Clipboard tab's sync icon, and the card that appears |
| Copied text, phone to computer | App open: it goes by itself. App closed: "Send what I copied" on the quiet notification, or "Send to Mac" over selected text | One tap | Why it isn't automatic: one line on the Clipboard tab's empty screen, "Android only lets the app in front read what you copy" |
| Alerts | First time: the Alerts switch, the sentence, Android's page, back, the switch is on. After that: the phone's notifications show on the computer | Once: three taps | Whether it's working: "The last one went at 14:02" under the switch (section 4.5). On the Mac: whether banners are allowed |
| Remote | First time: the phone's Remote tab says "(name) hasn't said yes to this yet" with "Ask (name)". The computer then asks, like it asks about a file: "Let (phone) move the pointer, click and type here?" with "No thanks" and "Allow", and on a Mac leads on to the system's page. After that: Trackpad or Slides | Once: one tap on the phone, two on the computer. Then moves a finger, taps Next | Where to allow it: the phone asks and the computer opens the question itself. Nobody is sent to look for a switch [rule 10] |
| Disconnecting | The button on Home's header, or under the phone in the sidebar. Then "Disconnect (name)?" with what happens | "Disconnect" or "Stay connected" | What it means: the other device is told if it's here, and files already received stay |
| The other device is away | The laptop goes dark and the header grey. "(name) is away". Sending places make way for the grey card with "Try again". On the computer the phone dims in the sidebar | Waits, or "Try again" | That nothing is kept for later. That it comes back by itself |
| The app was stopped on purpose | Nothing, until it's opened (rule 8) | Opens it | Nothing |

---

## 3. Where things are

### 3.1 The phone

```
No computer yet:  Connect  (looking, one found, several, the number, scanning, failed, not allowed)

With a computer:  Home | Files | Clipboard | Alerts | Remote      the bar, always the same (P1)
                  the computer, small, on top of every tab  ->  Settings  ->  Permissions
                                                                          ->  What you can do

Outside the app:  any app's share sheet      "Send to my computer"
                  selected text              "Send to Mac" or "Send to computer"
                  the quiet notification     how things stand, "Send what I copied"
                  a file's notification      "Take it", "No thanks", or the sheet with big buttons
```

Five places is the most a bar may hold, each a top-level place of its own, each with an icon and a word [M3 nav]. Remote joins the bar in the release app once it works [rule 11] (P18). Settings isn't a tab: it's reached from the computer on top of every screen (P17), because it's rarely needed [HIG settings].

### 3.2 The desktop

```
No phone yet:     Connect  (the code, phones nearby, the number, not allowed)

With a phone:     sidebar   the phone: drawing, name, battery, Disconnect
                            Files | Clipboard | Alerts | Remote
                            Settings (at the bottom)  ->  Permissions, What you can do
                  pane      the chosen screen

Outside the window:  the menu bar icon     its menu, and the bubble under it
                     the small sending window
                     the Finder            "Open With", "Send to phone", the Share menu, the Dock icon
                     the Mac's own notifications
```

Remote returns to the sidebar the day it works (D5) [rule 11]. The sidebar holds one level, on the leading side, and isn't hidden [HIG sidebars]. Settings stays the last row: it isn't critical, and Cmd and comma opens it too [HIG sidebars] [HIG settings]. The app must never depend on the menu bar icon alone, because macOS hides icons when the bar is full: the Dock and the window stay as ways in (as today) [HIG menubar].

### 3.3 Every feature, and how a new person finds it

"Finds it" names what shows the feature to someone who doesn't know it exists. Nothing may rest on knowing (N1).

| Feature (`docs/features.md`) | On the phone | On the computer | Finds it by |
|---|---|---|---|
| Pairing with a code | Connect, the scan button | Connect, the code | Both apps open there. The code's caption says "Scan this with SyncBridge on your phone" |
| Pairing by number | Connect, "Connect" under the computer | Connect, the phone in "Nearby", then the number | The other device appears by name, by itself |
| A file to the computer | Files: the papers and "Send files". Any app: Share | Files, the Receive side. The bubble | The bar's word "Files". The button. The first-use motion (4.3). After the first file, one line once: "From any app: Share, then Send to my computer" |
| A file or a folder to the phone | Files: the slot and the bubble. A notification when closed | Files: drop, or "Choose files". Finder: "Send to phone", "Open With", Share, the Dock | Desktop: the dashed frame and the button (D3). On the empty Files screen one line: "Or right-click a file in the Finder" |
| Opening a file that arrived | Files: tap the row, which ends in "Open" | The bubble and the row: "Show" | The word on the row |
| Take files without asking | Settings | Settings | Under the first file's question, once: "Tired of answering? You can take files from (name) without asking", which opens that switch [NNg onboarding: at the moment of need] |
| Copied text both ways | Clipboard: cards, sync, send | Clipboard: cards, the switch | The bar's and the sidebar's word. The empty screen says what will happen, with the two devices drawn |
| "Send what I copied" with the app closed | The quiet notification | | The Clipboard tab's line about why it isn't automatic ends with "or use the button on SyncBridge's notification" |
| "Send to Mac" over selected text | Android's menu over a selection | | The Clipboard empty screen, and "What you can do" |
| "Open" on a web address | Clipboard card | Clipboard card | The word on the card |
| The phone's notifications on the computer | Alerts: the switch, "Only while this phone is locked", the apps | Alerts: the list and its switch | The bar's and sidebar's word. Off, the tab teaches (4.5) |
| What each device says about itself | Home: the facts | Sidebar: the phone's battery | It's what Home is |
| Trackpad and slides | Remote | Remote | The bar's and sidebar's word. A small mark on the tab until it's first opened (4.6) |
| Staying connected while closed | The question after pairing. Settings: "Connect by itself" | Settings: "Open when the Mac starts". Closing keeps it running | Asked, not found |
| What the phone needs to keep running | Settings: Permissions. Home, when something isn't allowed | | Home says so by itself |
| What the Mac has to allow | | Settings: Permissions. Each screen, when its own isn't allowed | The screen says so by itself |
| Disconnect | Home's header. | Sidebar, under the phone. Settings | Always visible (ruling 12) |
| Light and dark | Settings: Look | Follows the computer | Phone: Settings |
| Keyboard on the computer | | Tab, Enter, Cmd with 1 to 3 and comma today. Cmd with 4 for Remote is new | The app menu shows the keys. "What you can do" lists them |

**"What you can do"** is a short list at the end of Settings in both apps: one sentence for each thing in this table that lives outside the app or behind a gesture, and a tap goes there where there is a "there". It's the one place that holds everything, for someone who looks for it [HIG onboarding: keep help findable later]. It isn't shown at first start [NNg onboarding].

---

## 4. The screens

Sizes are dp on the phone and points on the desktop. "Today" is the code on this branch. Each screen lists what changes and why.

### 4.0 What every phone screen shares

- **Grid.** 360 wide is the narrowest phone that has to work. Side margins 24, four columns, 16 between. Vertical steps of 4 and 8 (section 5.4).
- **The computer on top** (`ComputerChip`): its drawing in a 44 circle, its name, the state in words, then what the screen adds, then Settings (48). Unchanged (P17).
- **The bar.** Five items, icon 24 with its word under it, an indicator 56 by 32 behind the chosen icon, 64 high plus the system's inset [M3 nav]. The chosen item is violet with a medium-weight word and the indicator, so it never rests on colour alone [WCAG 1.4.1]. Tapping the chosen item scrolls its screen to the top [M3 nav]. No swiping between tabs [M3 nav].
- **A row** is 56 high with one line and 72 with two. What you tap is at least 48 [AND touch]. The icon or picture leads, the words follow, the control ends the row, in the same places in every row [M3 lists].
- **A switch** works at once and its line says what on means [M3 switch] [NNg toggle]. Off, its track is 3:1 against what it lies on. Today's isn't (section 6.1).
- **A question** comes up from the bottom as a sheet, over a shade. A tap beside it, a swipe down and Back all mean the answer that changes nothing [M3 sheets].
- **States.** Every screen has: here, reconnecting (after 2 s), away, and its own empty and refused states. A reason is words plus a button, never a colour alone.
- **Loading.** No screen waits for the network before it can draw: every list lives in memory. The only waits are looking for the computer (a state of its own), a file moving (a line that fills), the list of apps (4.5), and the engine starting. Until the engine is ready nothing is shown, and if it can't start the app says "SyncBridge couldn't start" with "Try again" (round 11).

### 4.1 Phone: Connect

| | |
|---|---|
| For | Getting one computer. Nothing else is on screen |
| Hierarchy | The app's name small on top. The laptop large in the middle of the rings. One sentence. One main button. The round scan button |
| Empty | Looking: rings spread, the laptop is an outline, "Looking for your computer", the scan button |
| Nothing found after 8 s | "Open SyncBridge on your computer", and under it "Both have to be on the same Wi-Fi". The scan button stays |
| Found | One: the laptop fills in, its real name, "Connect". Several: a plain list (P24) |
| The number | "Does (name) show (number)?", **Yes, they match**, **No**. A yes in the first 0.6 s doesn't count (P26) |
| Error | One screen per reason, with "Look again" and the scan button (as today). A code that points outside the network has its own sentence (as today) |
| Refused | Local network: the sentence, "Continue" or "Open settings". Camera: as today |

**Changes from today.** (1) The sentence under the number. (2) "Nothing found" gets a time and the Wi-Fi sentence, because silence looks like a fault [NNg status] [NNg empty]. (3) After two refusals the button changes from asking to "Open settings", because Android stops showing its prompt then [AND perm]. *Not checked* whether today's code tells the two apart.

### 4.2 Phone: Home

**What Home is for.** One question: is my computer there, and is anything standing between it and this phone? It's the computer's page (P3). It starts nothing that a tab starts (P2, ruling 10).

**What earns a place.**

| On Home | Why |
|---|---|
| The laptop drawing, lit or dark | The state, without reading [rule 4] |
| The computer's real name, the state in words, and since when | The state, in words [WCAG 1.4.1] (P5) |
| Disconnect, as a button | Ruling 12 |
| Settings | P17 |
| What isn't allowed yet, if anything | Rule 10: "a line that shows whether it's allowed" |
| What the computer says about itself | P3 |

**What doesn't.** Send rows (ruling 10). The latest files, which are the Files tab. A tile for each feature, which is the bar. The row of colour squares is not decided here: the owner approved it in round 6, round 11 removed it without his word, and it's back in the app since 2026-12-26. Whether it stays is question 9.

**Layout.** The header is the one big shape (P4): violet, slanted edge, stripe. In it, from the top: the laptop (124 wide) beside the name (heading size), the state (body, medium), and since when (small). Under those, on a line of its own, the Disconnect button. Settings is the round button at the top right. Below the header, on the page: the "not allowed yet" card if there is one, then the facts in two columns with thin bars (as today).

**Disconnect, so it can't be missed.**

- A real button: a shape with an outline 1.5 thick, a Phosphor icon and the word, at least 48 high, as wide as its words. White on the violet header (6.4:1). Dark ink on the grey header when the computer is away (8.2:1). The outline alone is 3:1 or more against the header [WCAG 1.4.11].
- It has a line to itself in the header, the first thing under the computer's state. It doesn't scroll away: the header stays (as today, unless it's taller than half the page).
- It reads as one control to a screen reader: "Disconnect (name), button".

**And so it isn't pressed by accident.**

- Nothing else that can be tapped is within 24 of it. Settings is in the far corner [NNg proximity].
- The top of the screen is the hard place for a thumb. That's right for something rare and wrong for something frequent [Hoober].
- One tap never disconnects. It opens "Disconnect (name)?" with what will happen, and two buttons that name their outcome: **Stay connected**, large, and **Disconnect**, in the danger colour [NNg confirm]. Answers in the first 0.6 s don't count, as with the pairing number (P26).
- It isn't filled red at rest. A filled red button would be the loudest thing on a screen whose job is to be calm, and red on violet is 1.0:1, which nobody could read.

**The "not allowed yet" card.** One soft card, only while something is missing. It names the most important missing thing in one sentence, with its one button: for instance "Files from (name) can't ask while SyncBridge is closed", "Allow". If more is missing, a second line: "And 2 more", which opens Permissions. When nothing is missing the card isn't there. It's the same state the Permissions page shows, never a second copy with its own truth [NNg status] [AND perm: show where a feature is limited].

**States.**

| State | Home shows |
|---|---|
| Here | Violet header, lit laptop, "Connected", "for 2 h 14 min", Disconnect, the card if needed, the facts |
| Facts not in yet | The header, and "(name) hasn't said more about itself yet" (as today). No empty bars |
| Reconnecting | After 2 s: the laptop dims, "Looking for (name)". The header stays violet |
| Away | Grey header, dark laptop, "(name) is away", "last here 12 min ago", Disconnect. On the page: "Try again", "Nothing is kept for later", then the facts in grey under "When it was last here" (as today) |
| Offered a file | The app goes to Files (P8) |

**Changes from today.** The two send rows go (ruling 10). Disconnect becomes a button on its own line (ruling 12) [NNg proximity] [NNg confirm]. The card is new [rule 10] [NNg status]. The rest stays.

### 4.3 Phone: Files

**Layout, top to bottom.** The computer. The slot, 132 wide, centred. The list, which scrolls. The papers and "Send files" at the bottom, where the thumb is [Hoober].

**Why the papers looked cut off** (*read* in `FilesList.kt`, not seen on a phone).

- The papers are drawn inside a box 220 by 104 that cuts off whatever leaves it (`clipToBounds`, line 242).
- The front paper is 84 tall and stands at the bottom of that box. A flick lifts it by up to 90 (line 253). So its top would be 70 above the box, and the box's upper edge slices it straight across.
- That edge is directly under whatever stands above the papers. On an empty screen that's the line "What you send goes up from here" (line 109), 14 above. So a paper being flicked looks cut just below that label.
- The list ends at the same edge with nothing to soften it, so a half-scrolled row is cut there too.

**How it's avoided.**

1. The papers are drawn over the whole Files screen, above the list, so they can travel all the way up. Nothing clips them at the top.
2. The only place a paper disappears is behind the button, and that comes from the button being drawn in front of them, not from a cutting box.
3. The two lines of words go (ruling 11). Nothing stands between the list and the papers.
4. The list has room at its end as tall as the papers and the button, so the last row scrolls fully clear of them.
5. A check for the picture and the build: with a paper lifted as far as it goes, at 360 wide and at twice the text size, no paper has a straight cut edge anywhere.

**How someone new understands it, without labels.**

| What teaches | When | Source |
|---|---|---|
| The send button. Whether it carries the words "Send files" or stays the round button with the icon that the owner approved is question 10 | Always | Every gesture has a button. [NNg empty: a direct way to the task] |
| The front paper lifts 24 and settles, once | 400 ms after Files opens, each time until the first file was sent from here, and at most three times in all | [rule 10: motion that explains] [NNg overlay: one hint, at the place, sparingly] [HIG onboarding: teach by doing] |
| A paper peeks 10 out of the slot and goes back, once | Right after the paper's nudge, the first time only | The same. It's the motion the slot makes when the computer really sends |
| One sentence in the middle of the empty list: "Nothing has moved yet" | While the list is empty. It's about the list, and it isn't at the slot or at the papers | Round 3's empty screen. [NNg empty: say that it's empty, not broken] |
| The real thing: after pairing, step 9 leads here | First run | [NNg onboarding: doing beats a tour] |
| For a screen reader: the slot is named "Files from (name) come out here", and the papers aren't a stop, the button is | Always | [WCAG 2.5.7: dragging has a tap instead] |

With "Remove animations" on, nothing nudges. The button and the sentence carry it.

**Micro-interactions.** A paper follows the thumb one to one. Past 56 it ticks once in the hand, and letting go there opens the picker. Let go sooner and it springs back. A file from the computer pushes a paper out of the slot as far as the bytes have come. The bubble's "Take it" is the main button, "No thanks" the soft one, both 48 high, with the name on up to three lines above them (round 11).

**States.**

| State | Files shows |
|---|---|
| Empty | The slot, "Nothing has moved yet" in the middle, the papers and the button |
| Offered | The slot's paper comes out, the bubble with the question. A second offer is a second bubble without a tail |
| Moving | The bubble, or the row, with "2.4 of 3.8 MB", a thin line that fills, and a cross to stop |
| Arrived | The row: name, arrow, "It arrived" or "Saved in Download/SyncBridge", and "Open" on what came in |
| Failed | The row in the danger colour with the reason, and "Try again" as a button with its icon |
| Away | The papers make way for the grey card: "(name) is away", "Nothing is kept for later", "Try again" (as today) |
| No room | The offer is turned down with "No room for it" (as today) |

**Changes from today.** The cut (above). The two lines go. The nudge and the peek are new. "Nothing has moved yet" comes back to the middle.

### 4.4 Phone: Clipboard

Unchanged in shape (P10): the computer on top with the sync and Clear icons, then one list of cards, the phone's unsent text first.

| State | Clipboard shows |
|---|---|
| Empty | The laptop and the phone with a note between them (the desktop's drawing), "Copy on one, paste on the other", and under it "Android only lets the app in front read what you copy. From other apps, select text and choose Send to Mac" |
| Sync off | The sync icon is an outline. One grey line on top: "Sync is off. Send and copy each one yourself" |
| Away | The grey card on top. Send icons can't be pressed and say so to a screen reader (as today) |
| Private | "Something private" instead of the text (as today) |
| Too long, or failed | The card says why, with "Try again" |

**Changes from today.** The two icons in the top row each get a name that TalkBack reads and a hint on long press. An icon without a word is the one place this app leans on recognition alone, and a tooltip is the least that makes up for it. I found no guidance that settles icon-only against labelled here, so the icons stay as decided (P10). The empty screen gets the sentence about why sending isn't automatic, so nobody has to work that out [NNg empty].

### 4.5 Phone: Alerts

**What was wrong** (*read* in `AlertsScreen.kt`). Line 56 reads every app with an icon on the home screen, and draws each one's icon into a picture, before the first row is shown. Until all of them are done the list is empty, and then all rows land at once: that's the lag. The screen has a title and a headline that say the same thing twice (lines 65 to 70). A label stands above the apps (line 94). Off, more than a hundred faded rows sit under the switches. When neither of Android's pages opens, it tells the person to "look for notification access in its settings" (`alerts_no_page`), which rule 10 forbids.

**Structure.**

1. The computer on top.
2. The question as the heading: "Who gets to ring on (name)?" (P11). No "Alerts" title above it.
3. **The main switch**, "Show this phone's alerts on (name)", with its state under it.
4. Under the switch, once it's on: "The last one went at 14:02, from Messages". It proves that it works without anyone having to test it [NNg status]. Until the first: "Nothing has gone yet".
5. **"Only while this phone is locked"**, with "No doubles when you're using it".
6. **Apps.** A search field, then the apps by name, each with its icon, its name and its switch. Above them one plain line in sentence case, "Apps", with how many are off: "3 are off".

**Off, the tab teaches instead of listing.** The phone and the laptop are drawn with a notification going across once, "Your phone's alerts show on (name), so you don't have to pick it up", and the main switch. No app list yet: switches that can't be used are noise [NNg empty: teach, and give the way in].

**Not allowed by the phone.** The main switch stays off. Under it: "Not allowed on this phone yet" and the button "Allow", which opens the exact page (2.2). Coming back, the switch turns on by itself if it was allowed, with one soft tap in the hand.

**The list, there at once** (ruling 14).

| Rule | Why |
|---|---|
| The names are read when the app starts, off the main thread, and kept in memory. When the tab opens, the list is already there | Ruling 14. Under 0.1 s feels like no wait at all [NNg time] |
| Icons are loaded one row at a time, only for rows on screen, off the main thread, and kept | The same |
| Every row is 64 high from the start, with a 40 square for the icon that shows the app's first letter in a soft circle until the icon is in. Nothing moves when it arrives | [AND lists: keys, and a size that doesn't change] [NNg skeleton: the real shape, filled as it comes] |
| Every row has a stable key, the app's id | [AND lists] |
| No spinner, and no "loading" line | Under a second, none is needed [NNg skeleton] |
| If the names really aren't in yet on a slow phone, eight rows of the real shape stand in, and the switches above work meanwhile | [NNg skeleton] |

**Search and order.** A phone holds a hundred apps or more. Search is what the guidance gives for many items, placed at the top of what it searches [M3 search]. The order stays by name: I found no published guidance for ordering such a list, and by name is the one order a person can predict. Grouping is left out for the same reason. Typing filters as you type. With nothing found: "No app called (text)".

**Changes from today.** Everything in "what was wrong". The proof line, the taught off-state, search, and loading that never shows are new.

### 4.6 Phone: Remote

Always dark (P19). Two modes behind one control at the top, **Trackpad** and **Slides**. Two choices of which only one holds are a pair of joined buttons, not a switch [M3 switch] (as today).

**Trackpad.**

| Part | Does | Size |
|---|---|---|
| The pad | One finger moves the pointer. A tap clicks. Two fingers scroll. A tap with two fingers is a right click | All the room there is |
| A strip along the pad's right edge | One finger scrolls. It's the way to scroll without a second finger | 44 wide [WCAG 2.5.1: a gesture with several fingers needs a way with one] |
| "Click" and "Right click" | The same as the taps, as buttons. Holding "Click" while moving drags | Two buttons, 76 high, at the bottom [Hoober] |

A ring follows the finger, with no delay, so the pad answers at once [NNg time]. The hint "Move one finger to move the pointer" shows until the first touch and not again.

**Slides.** "Next" fills two thirds, "Back" one third, the time since opening on top (a tap starts it over). Each press ticks in the hand. The screen stays on while Slides is open. The time is regular weight, not light: thin strokes are hard to read at a glance [HIG type].

**States.**

| State | Remote shows |
|---|---|
| The computer hasn't said yes | The pad is an outline that takes no touches. "(name) hasn't said yes to this yet", and **Ask (name)**. Tapped: "Asked. Look at (name)" until the answer comes |
| The computer said no | "(name) said no thanks", and "Ask again" |
| Here and allowed | As above |
| Away | The pad dims. "(name) is away". "Try again" |
| The computer can't (a Linux desktop that doesn't let it) | "(name) can't be controlled from here", and why. No dead pad [rule 11] |

**The mark on the tab.** Until Remote was opened once, its icon in the bar carries a small plain mark, 6 across, with no glow and no number. It tells of something new and goes for good on the first visit [M3 nav: a small badge shows an update]. This is the only use of such a mark. It isn't a status and it never comes back (ruling 3). See question 3 in section 7.

**Changes from today.** Today it sends nothing. Everything here has to reach the computer [ruling 16]. The scroll strip, the states and the question to the computer are new. The pad's hint goes after first use.

### 4.7 Phone: Settings, and Permissions

**Settings**, top to bottom: the computer (drawing, name, state). "Connect by itself": Every time, or Only while SyncBridge is open. "Look": System, Light, Dark (P13). "Take files without asking". **Permissions**, with "3 of 4 allowed" as its second line. "Received files": Download/SyncBridge. "This phone's name". "What you can do". "About SyncBridge".

Options that belong to one feature stay on that feature's tab: sync on Clipboard, the Alerts switches on Alerts [HIG settings: options in context]. Settings holds only what belongs to the whole app.

"Look" stays on the phone (P13) and the desktop keeps following the computer without a setting (D9). Apple advises against an app's own appearance setting [HIG dark]. Nielsen Norman advises letting people switch [NNg dark]. Each app keeps its own platform's habit, and both follow the system unless told otherwise.

**Permissions** takes the place of "Keep SyncBridge running" (P16) and holds every line of 2.2, grouped by what it's for, in sentence-case lines:

| Group | Lines |
|---|---|
| To reach (name) | Local network (only on Android 17 and later) |
| While SyncBridge is closed | Connect by itself. Notifications. Not stopped to save battery. Start by itself (only some makers) |
| For alerts | Reading notifications |
| For scanning a code | Camera |
| Nice to have | A file's question over other apps |

**One line.** The name. One sentence of why. The state, as an icon and a word: a check and "Allowed", or "Not allowed yet". Then one button: "Continue" where the system asks, "Open settings" where a page opens, and nothing once it's allowed. When the state turns to "Allowed" the check appears with one soft tap in the hand, the moment the app is back in front.

**What it never does.** It never asks by itself. It never shows "Allowed" for something it can't check: that line says "Opened on (date)". It never hides a line because it was refused.

**After pairing** the same page is shown once, with only the group that the answer to "Connect by itself?" needs, and "Done".

**Changes from today.** The page is renamed and holds all of them, not four [rule 10]. Lines are grouped by purpose. Camera, the local network and notification access get lines they don't have today. The word "Permissions" is new and needs the owner's yes (question 7).

### 4.8 What every desktop screen shares

- **Grid.** The window is at least 760 by 640 and opens at 900 by 680. The sidebar is 244 and doesn't collapse. The pane is the rest: 516 at the smallest. Pane padding 24. Lists and settings stop growing at 640 wide and stay centred in a wider window.
- **The sidebar.** The phone's drawing, name and battery line, then Disconnect. Then the rows, 40 high, each an icon and a word. The chosen row is filled and its icon is violet. Settings is the last row. A number beside Alerts counts what hasn't been seen (as today).
- **Controls.** A button is 28 high, at least 24 [WCAG 2.5.8]. Everything can be reached with Tab and pressed with Enter or Space, and a ring 2 thick shows where the keyboard is [WCAG 2.4.7] (as today).
- **Text** follows the Mac's own sizes (section 5.3) [HIG type].
- **States.** Here, "Looking for (name)" after starting and waking, "(name) is away" after 2 s, and each screen's own empty, off and not-allowed states.
- **Loading.** Nothing in the window waits before it can draw. A folder's row shows at once, and its size once it's counted (as today). What the computer says about itself is gathered away from the screen (as today).

**Either device can ask the other.** Three things can only be allowed on the other device: alerts (on the phone), the remote (on the computer), and a file (on whoever receives). Today a file is asked about, and the other two are explained with directions: the desktop's empty Alerts screen says "On (phone), open SyncBridge and go to Alerts. Switch on…" (`notifications/mod.rs`, `how_to_switch_on`). Directions are what rule 10 rules out. So one pattern serves all three: **a button asks the other device, and the other device raises the question itself**, the way a file does. "Ask (phone)" on the desktop's Alerts screen makes the phone show its Alerts question. "Ask (name)" on the phone's Remote tab makes the computer show the remote's question. This needs a small new message over the link, which is network work and is taught, not dumped (rule 7).

### 4.9 Desktop: Connect

Unchanged in shape (D1): the code with "Scan to connect your phone" and "Copy link", phones nearby, the number to compare.

| State | Connect shows |
|---|---|
| Looking | The code, the signal moving, "Open SyncBridge on your phone" |
| A phone asks | "Does (phone) show (number)?", **Yes, they match**, **No**. The question never has the focus by itself (D10) |
| Not allowed | "SyncBridge isn't allowed to use the local network yet", and "Open settings" (as today). The signal stands still |
| No network | "This computer isn't on a network", and the code greyed out |
| The phone disconnected | "(phone) disconnected. Scan the code to connect again" (as today) |

**Changes from today.** The buttons under the number use the words of the table in `CLAUDE.md`. `features.md` records "Yes, connect" and "Cancel" on this screen: *read* there, not in the code. Either the notes or the screen is behind (ruling 18).

### 4.10 Desktop: Files

Unchanged in shape (D2, D3): Send on violet, Receive on the pane, the slanted edge between them, and the busy side grows. The labels with arrows on each half stay: ruling 11 is about the phone's screen, and here they were decided on purpose (D3).

| State | Files shows |
|---|---|
| Empty | Send: the dashed frame, "Drop files here", "or", "Choose files". Receive: the slot, "Ready to receive", "Files from your phone land here". New, one line under the button: "Or right-click a file in the Finder, then Send to phone" |
| Held over the window | The whole window tints, "Let go to send" |
| Asked | Receive: the name, the size, **No thanks**, **Take it** |
| Moving, arrived, failed | Rows as today, with "Up next", "It arrived", "Saved in Downloads/SyncBridge" and "Show", or the reason and "Try again" |
| Looking | "Looking for (phone)". Files added now wait a few seconds for the answer (as today) |
| Away | Both halves say "(phone) is away" and "Nothing is kept for later". Dropping still works and fails at once with the reason (as today) |

**Changes from today.** One line that tells of the Finder entries, because nothing in the window shows that they exist (N1) [NNg empty]. Dark values (section 5).

### 4.11 Desktop: Clipboard

Unchanged in shape (D6). The switch and Clear in the top row, the cards below, the grey card on top while the phone is away or sync is off (round 11). No changes but the dark values.

### 4.12 Desktop: Alerts

**Layout.** The header: "Alerts", its switch "Show alerts on this computer", and Clear. Then the list, newest first: the app's first letter in a circle, "Messages: Zoë", the text on up to two lines, and when. Then, on a Mac, the line about banners.

| State | Alerts shows |
|---|---|
| The phone's switch is off | The phone and the laptop drawn with a notification between them. "(phone) isn't showing its alerts here yet". The button **Ask (phone)**. Tapped: "Asked. Look at (phone)" |
| On, nothing yet | "Nothing has come yet. What arrives on (phone) will show here and as a notification" |
| The list | Rows. One that's gone from the phone leaves here too (as today) |
| Switched off here | "Alerts are switched off on this computer", with the switch right there in the sentence's line, not "the switch is at the top" |
| macOS doesn't allow notifications | A line above the list, in words and with an icon: "Not allowed: alerts only show in this list", and "Open settings" |
| Banners are off | "Banners are off: alerts land in Notification Centre without showing", and "Open settings" |
| Not asked yet | "macOS will ask once", and **Show me one** (2.2) |
| Away | The list stays. One line: "(phone) is away. Nothing new arrives" |

**Changes from today.** "Ask (phone)" instead of directions [rule 10]. The banner line states what is the case instead of asking "No banners?" [NNg status], if the Mac's answer can be read (*not checked*). "Show me one" makes macOS ask while someone is looking, instead of at the first alert, where the prompt leaves after a few seconds and nobody sees it (`docs/status.md`) [HIG privacy: ask when the feature is used].

"Show me one" posts a notification that is the app speaking for itself. It isn't a pretend message from a pretend person, so rule 1 holds. The owner should still see it in the picture.

### 4.13 Desktop: Remote

New. Its row comes back to the sidebar when it works (D5).

**Layout.** The header: "Remote". One switch: **Let (phone) control this computer**, with "It can move the pointer, click, scroll and press the arrow keys. Only (phone), and only while it's connected". Under it the permission line (2.2). Then a small drawing of this computer's screen with a pointer in it, which moves when the phone moves it. It shows that it works, and that it's happening, without a word [rule 10: motion that explains] [NNg status].

| State | Remote shows |
|---|---|
| Never asked | The switch off, the sentence, the drawing still |
| The phone asks | The same question as a file gets, in the bubble or the window: "Let (phone) move the pointer, click and type here?", **No thanks**, **Allow**. It never has the focus by itself (D10) |
| Allowed here, macOS not yet | The switch is on, because that's what the person chose, and can be switched off again. The line under it says "Not allowed on this Mac yet", with "Continue". The system's prompt and page follow |
| Allowed | "Allowed", and "In use" while the phone is moving the pointer |
| Away | "(phone) is away" |
| Can't (a Linux desktop that won't let it) | The sentence that says so. No switch |

The switch shows what the person chose, and what macOS allows is the line under it. A switch that drew macOS's state could not be turned off again: it would look off while the choice was on, and every click would say yes once more.

The switch is off until someone turns it on, because a phone that can click anything on the computer is the largest thing this app can do, and nothing arrives without a yes (`design/GOAL.md`). It belongs to the phone it was switched on for, like "Take files without asking" (P9). See question 5.

*Not checked:* an app signed without a certificate may lose macOS's trust with every new build (`docs/status.md`, known gaps). If so, the line will read "Not allowed" after each build on the owner's Mac, and that has to be said in the notes before anyone calls it a bug.

### 4.14 Desktop: Settings, and Permissions

**Settings** stays in groups (D6): This computer. With (phone). Files. About. Sentence-case group lines, as today.

| Group | Lines |
|---|---|
| This computer | Open when the Mac starts. **Permissions**, with "3 of 4 allowed" |
| With (phone) | Sync the clipboard. Show alerts on this computer. Let (phone) control this computer. Take files without asking |
| Files | Saved in Downloads/SyncBridge, "Show" |
| About | The version. This computer shows as (name). What you can do. **Disconnect** |

**Permissions** is one page with the lines of 2.2 for this computer: Local network. Notifications and banners. Accessibility, for the remote. "SyncBridge" in the Share menu. Open when the Mac starts. Each line is built like the phone's: the name, one sentence, the state as an icon and a word, one button. A line whose state can't be read says so: "macOS doesn't tell SyncBridge. Open settings to see".

**After the first pairing** the page is shown once over Files, with "Done", like the phone's (2.3).

The settings stay inside the main window. Apple's own rule is a separate settings window opened from the app's menu [HIG settings]. This app has five switches, and a second window for them would be a third kind of window to keep track of. Cmd and comma and the app menu's "Settings…" both open the screen, which is the part of the rule that people rely on.

**Changes from today.** The Permissions page is new [rule 10] (N2). "Let (phone) control this computer" is new. Disconnect in About becomes the same button as in the sidebar.

**Disconnect on the desktop.** Under the phone in the sidebar it's a button 28 high with the Phosphor icon and the word, in the danger colour on the control's fill (6.0:1). Today it's a pill 24 high in 12-point grey, the quietest thing in the column (`sidebar/device.rs`). It's near the top of the sidebar, never at the bottom edge, where a window may be half off the screen [HIG sidebars]. It asks first, and the question takes the focus on **Stay connected**, never on Disconnect [NNg confirm].

### 4.15 Desktop: the bubble

320 wide, under the menu bar icon, without taking the keyboard (D8).

| State | The bubble shows |
|---|---|
| Asks | The file's drawing, its name on up to two lines, the size, **No thanks**, **Take it** |
| The remote asks | "Let (phone) move the pointer, click and type here?", **No thanks**, **Allow** |
| Arriving | "2.4 MB of 3.8 MB", a line that fills, a cross to stop |
| Saved | "Saved in Downloads/SyncBridge", **Show**. Closes after 4 s, not under the pointer |
| Failed | What happened and what to do, on up to three lines. Stays until its cross is clicked |
| The icon is hidden | The big window opens on Files and asks there (as today) [HIG menubar: never depend on the icon] |

Clicking the icon itself opens a menu, which is what a menu bar icon is for [HIG menubar]. Today's menu has "Open SyncBridge" and "Quit SyncBridge" (`tray/mac.rs`). It gains a first line that can't be clicked and says how things stand, "(phone) is here" or "(phone) is away", and "Send files…". The bubble isn't opened by a click. It comes when something asks, like a notification, so it doesn't stand in the menu's place.

**Changes from today.** The remote's question. The menu's two new lines. Dark values.

### 4.16 Desktop: the small sending window

340 wide (D8): the phone, one line of how it's going, each file, and its buttons. Unchanged: "Stop" and "Hide, keep sending", "Try again" for what failed, "Connect a phone" when there's none, "Looking for (phone)", "(phone) is away" with "Nothing is kept for later" and "Close". It comes back if a file fails, because a failure must not be silent (round 11). Dark values only.

### 4.17 The guide through first use

No tour, no pages to swipe through (P23). Tours are skipped, forgotten, and make a simple app look hard [NNg onboarding] [NNg overlay]. Each thing is taught where it is, once, at the moment it's needed [HIG onboarding], and by motion before words [rule 10].

| Moment | What teaches | Goes away |
|---|---|---|
| First start, either app | Connect is the only screen. The laptop or the code is the only thing on it | When paired |
| Comparing the number | One sentence under the number | With the screen |
| Just paired | Rings close, the laptop lights, a double tap in the hand | After 0.9 s |
| After pairing | Permissions, once, with only what the chosen answer needs | "Done" |
| First time on Files | The front paper lifts and settles. A paper peeks out of the slot | After the first file sent, or the third showing |
| First file sent from inside the app | One line under that row: "From any app: Share, then Send to my computer" | When that row leaves the screen. Never again |
| First file that had to be answered | One line under it: "You can take files from (name) without asking", which opens the switch | The same |
| First file that waited in a notification | One line: "Next time it can ask with big buttons", which opens that permission | The same |
| First time on Clipboard, empty | The two devices drawn with a note between them, and why the phone only sends from in front | With the first card |
| First time on Alerts | The off state: a notification goes across, once | When switched on |
| First time on Remote | The mark on its tab. Then "Ask (name)". Then the pad's hint until the first touch | Each on first use |
| First time the computer is away | The laptop goes dark, the grey card, "Nothing is kept for later" | When it's back |
| Anything not allowed | Its line, where the feature is, and on Home | When allowed |

Rules for every hint. One at a time [NNg overlay]. It never covers a control. It looks different from a control, so nobody taps it by mistake [NNg overlay]. It's remembered as seen, and it's never shown twice. With "Remove animations" on it's a sentence without the motion.

---

## 5. The design system

### 5.1 Direction

Plain, physical, quiet: a few flat shapes that behave like objects (the slanted edge, papers, the slot, the lit laptop), on calm lilac and white, with violet kept for what's live or yours to press [rule 4] (`PRODUCT.md`).

What follows from that sentence: one big shape per screen at most. No shadows where a step in tone does the job [M3 elevation]. No decoration that moves. Wallpaper colours stay off (P20), which the guidance allows: an app may bring its own fixed colours [M3 tones].

### 5.2 Colour

**One table for both apps.** "Phone" and "Desktop" are the names in `Look.kt` and `theme.rs`. The dark column is set B, recommended below. Where the two apps differ today, the table says so.

| Role | For | Light | Dark (set B) | Phone | Desktop |
|---|---|---|---|---|---|
| surface | Behind lists and content. The largest area | `#FFFFFF` | `#2E2748` | `front` | `pane` |
| ground | The tinted ground: Connect, Home's page, Settings, the sidebar | `#DDD6F3` | `#3B3259` | `back` | `frame` |
| raised | Sheets, the bubble, a question | `#FFFFFF` over the shade | `#483E69` | `raised` | the bubble |
| text | Words | `#0B0D10` | `#F4F6F8` | `text` | `text` |
| text, soft | Second lines, times | `#565E6C` | `#CFC9E3` | `text` at 70% today | `muted` |
| text on ground | Words in the sidebar | `#4B4468` | `#D5CDF0` | | `frame_text` |
| accent | Violet in front: icons, links, an on switch, a filling line, the focus ring | `#6242D6` | `#CBBBFF` (today `#B9A4FF`) | `accent` | `accent` |
| fill | Violet behind: the main button, Home's header, Send's half, the chosen choice | `#6242D6` | `#6242D6` | `VioletDeep` | `fill` |
| on fill | Words and icons on fill | `#FFFFFF` | `#FFFFFF` | | `on_accent` |
| control | A quiet button, a track, a round icon button | Phone `#F0ECFD`, desktop `#ECEEF2` | White at 11% over what's under it | `soft` | `control` |
| the computer's card | Copied on the computer. The file bubble | `#DDD6F3` | `#52438C` | `fromComputer` | `from_here` (`#E2DAF8` today) |
| the phone's card | Copied on the phone | `#F0ECFD` | `#3B3259` | `fromPhone` | `from_phone` (`#F1EDFC` today) |
| grey | Sending is off | `#CBC6DA` | `#443F52` | `grey` | `grey` |
| on grey | Words on grey | `#2F2A45` | `#E4DEF5` | `greyText` | `grey_text` |
| danger | What went wrong. What can't be taken back | `#B3261E` | `#FFB4AB` | `danger` | `danger` |
| off | The track of a switch that's off | `#6E7686` | `#9D95C0` | `text` at 22% today | `off` (`#868E9C`, `#7D75A0` today) |
| line | Hairlines. Decoration only | `#E4E6EB` | White at 12% | | `line` |
| shade | Behind a question | `#1A103A` at 35% | `#0B0D10` at 60% | Night at 45% | `shade` |
| the laptop | Its body, and its body and screen when away | `#1D1833`, `#6E678C`, `#C9BFEA` | `#DDD6F3`, `#8C84B0`, `#483E69` | `body`, `bodyAway`, `screenAway` | the phone drawing |

Notes on the table.

- **The darker card is always the computer's and the lighter one the phone's, in both apps.** The two apps use slightly different lilacs for them today. They should be the same two.
- **The control fill differs** between the apps: lilac on the phone, grey on the desktop. I found no guidance that picks one. The picture should show both apps side by side with each, and the owner chooses.
- **The always-dark screens** (scanning, Remote, P19) use the dark set's surface and not a darker one of their own, so there is one dark [ruling 13].
- **Danger** stays as it is in both apps. It follows Material's error role: a strong red on light, a pale one on dark [M3 roles] [M3 tones]. Red is never the only sign: an icon or a word goes with it [WCAG 1.4.1].
- **Violet has one meaning** [rule 4]. A fact's name on Home is violet today (`HomeTab.kt` line 318) though it can't be pressed and isn't live. It should be soft text.

**Dark: three sets, from lighter to darker.** All keep the app's own violet-blue hue. L\* is lightness from 0 (black) to 100 (white). The contrast numbers are WCAG ratios.

| | Today | C, darkest | **B, recommended** | A, lightest |
|---|---|---|---|---|
| surface | `#1D1833`, L\* 10 | `#251F40`, L\* 14 | `#2E2748`, L\* 18 | `#37304F`, L\* 22 |
| ground | `#2A2350`, L\* 17 | `#312951`, L\* 19 | `#3B3259`, L\* 23 | `#443C60`, L\* 28 |
| raised | `#332A5C`, L\* 21 | `#3E3561`, L\* 25 | `#483E69`, L\* 29 | `#514870`, L\* 33 |
| the computer's card | `#453888` | `#493B86` | `#52438C` | `#5D4D94` |
| grey | `#352E5C` | `#3B3748` | `#443F52` | `#4E495B` |
| Surface against today's surface | 1.00 | 1.10 | 1.22 | 1.38 |
| Steps: surface to ground, ground to raised | 1.18, 1.12 | 1.16, 1.20 | 1.19, 1.21 | 1.21, 1.22 |
| Text `#F4F6F8` on surface, ground, raised | 15.8, 13.3, 11.9 | 14.4, 12.4, 10.3 | 12.9, 10.9, 8.9 | 11.4, 9.4, 7.7 |
| Soft text `#CFC9E3` on surface, ground, raised, card | 10.7, 9.0, 8.1, 6.0 | 9.7, 8.4, 7.0, 5.8 | 8.7, 7.3, 6.1, 5.2 | 7.7, 6.4, 5.2, **4.4** |
| Accent `#B9A4FF` on surface, raised, card | 8.0, 6.0, 4.5 | 7.3, 5.2, **4.4** | 6.5, 4.5, **3.9** | 5.8, **3.9**, **3.3** |
| Accent `#CBBBFF` on surface, raised, card | 9.8, 7.4, 5.6 | 9.0, 6.4, 5.4 | 8.1, 5.6, 4.8 | 7.1, 4.8, **4.1** |
| Danger `#FFB4AB` on surface, raised | 10.1, 7.6 | 9.2, 6.6 | 8.3, 5.7 | 7.3, 4.9 |
| Off track `#9D95C0` on surface, ground | 6.1, 5.2 | 5.6, 4.8 | 5.0, 4.2 | 4.4, 3.6 |
| Fill `#6242D6` against surface, ground | 2.7, 2.3 | 2.4, 2.1 | 2.2, 1.8 | 1.9, 1.6 |

Bold numbers fail 4.5:1 for words.

What the guidance says about how dark a dark may be.

- Material's dark surfaces run from tone 4 to tone 24, and what lies higher is lighter [M3 tones]. Parts that overlap must differ in tone [M3 elevation]. Today's surface is at 10, where Material's "low" container is. So **the guidance doesn't say today's is too dark. The owner does** (ruling 13), and that's what decides.
- Apple uses dimmer colours for what's behind and brighter ones for what comes forward, asks for 4.5:1 at least, and 7:1 for an app's own colours, above all for small text [HIG dark].
- Light-on-dark reads a little worse than dark-on-light, more so for small text [NNg dark]. That argues for strong text contrast in the dark, and for following the phone's or computer's own setting, which both apps do.

How the sets hold up.

- **C** is safely inside Material's range, but its surface is only 1.10 from today's. That's hard to tell apart side by side. It wouldn't answer "too dark".
- **A** is the lightest. Soft text on the computer's card falls to 4.4 and the accent to 4.1: it fails, and fixing that means lighter text colours, which then glare on the surface. The violet header would be 1.6 from its page, so the one big shape would sink into it.
- **B** puts the largest area at Material's "high" container (tone 17) [M3 tones]. Every step between layers is 1.19 or more, where today's upper steps are 1.12. Text is 12.9, 10.9 and 8.9, all above 7 [HIG dark]. Soft text is 5.2 or more everywhere. It needs the accent to change to `#CBBBFF`, which the desktop already has as its hover colour.

**Recommended: B.** What it costs: the violet shapes stand out a little less (the header against its page goes from 2.3 to 1.8). The header isn't a control and keeps its slanted edge and stripe, so no rule is broken, but the picture must show whether it still reads as the one big shape. If it doesn't, a slightly lighter fill for large shapes in the dark, `#7254E6`, gives 2.3 again and keeps white words at 5.1. That would end "the violet half looks the same in both looks" (D12), so it's the owner's call.

One number to know, unchanged by any set: the main button's violet against the surface behind it is under 3:1 in the dark (2.7 today, 2.2 in B). Its white words are 6.4 and name it, and a button that stands alone needn't reach 3:1 against its background [M3 contrast] [WCAG 1.4.11]. Where two buttons stand together they must differ by more than fill, which "No thanks" and "Take it" do.

### 5.3 Type

The phone keeps Android's own font and the desktop the system's. Nothing in the guidance argues for another typeface, and fewer typefaces is the advice [HIG type].

**Phone.** Four sizes stay four (P21). The change is to put them on Material's steps, so every line height is a multiple of 4 [M3 type]. Today's 33, 22 and 18 aren't.

| Role | Today | Proposed | Material's name | For |
|---|---|---|---|---|
| Title | 32 / 40 | 32 / 40 | headline large | The pairing number's question, "SyncBridge couldn't start" |
| Heading | 27 / 33, and 22 / 28 on Home | 24 / 32 | headline small | A screen's question, the computer's name on Home |
| Body | 15 / 22. Buttons 16 / 22 medium | 16 / 24. Buttons the same, medium | body large | Names, sentences, buttons |
| Small | 13 / 18 | 14 / 20 | body medium | Second lines, states, times, the bar's words at 12 / 16 |

Weights: regular and medium only. Nothing lighter [HIG type]. Numbers that change (progress, the timer) use digits of equal width, so they don't jitter.

A second line carries state ("Saved in Download/SyncBridge", "Not allowed yet"). That's why it goes up from 13 to 14: it's read, not skimmed, and small text is where dark mode costs most [NNg dark].

**Desktop.** The Mac's own text styles [HIG type]. The app is close already. Sizes 14 and 20 are the two that aren't on the list.

| Role | Proposed | Apple's name | Today |
|---|---|---|---|
| Screen title | 22 / 26 | Title 1 | 20 |
| Heading | 17 / 22 | Title 2 | 17 |
| A name | 15 / 20 | Title 3 | 15 |
| Body | 13 / 16 | Body | 13 and 14 |
| Small | 12 / 15 | Callout | 12, used 21 times |

Body is 13 and nothing is under 10 [HIG type]. Today most words on the desktop are 12. What has to be read (a file's name, a state, a sentence) should be 13, and 12 is for times and counts.

### 5.4 Space, size and corners

**Space.** Steps of 4 and 8: **4, 8, 12, 16, 24, 32, 48, 64**. 4 inside a control. 8 between an icon and its word. 12 between things in a row. 16 inside a card. 24 for the phone's side margins, the desktop pane's padding and between groups. 32 and up between sections.

**Sizes.**

| Thing | Phone | Desktop |
|---|---|---|
| Anything that's tapped or clicked | 48 by 48 or more, 8 apart [AND touch] | 24 by 24 or more, 28 for buttons [WCAG 2.5.8] |
| A row | 56 with one line, 72 with two | 40 in the sidebar, 36 and 46 in the small windows |
| The main button | 56 high, full pill | 28 high |
| A switch | 52 by 32 | As today |
| An icon | 24. 20 inside a button | 20. 16 inside a button |
| The bar | 64 and the system's inset | |

**Corners.** Today the phone has 4, 10, 15, 16, 22, 24, 28, 32 and 38, and the desktop 1, 3, 6, 7, 9, 10, 11, 12, 14, 15, 16 and 22. One scale for both [M3 type, the shape scale]:

| Step | Radius | For |
|---|---|---|
| Tiny | 4 | The bubble's tail, a battery, a thin bar |
| Small | 8 | Desktop buttons and rows |
| Medium | 12 | Desktop cards, an app's icon square |
| Large | 16 | The slot, the desktop bubble and small windows |
| Extra large | 24 | Phone cards, the phone's bubble, sheets, the pad |
| Full | Half the height | Pills, round buttons, switches, the bar's indicator |

The drawings (laptop, phone, paper) keep their own shapes.

### 5.5 Motion

Motion says what changed and nothing else. It's brief, it can be interrupted, and it's never there for its own sake [HIG motion]. Material offers a bouncy scheme and a plain one, and says the plain one suits products that are tools [M3 motion]. This app is a tool, so: no overshoot, except for the two things that are objects, a paper and something small arriving.

Springs are given as damping and stiffness. "Spatial" moves something. "Effects" changes a colour or fades [M3 motion].

| What moves | When | How | How long | With "Remove animations" or "Reduce motion" |
|---|---|---|---|---|
| A tab or a screen changes | A tap in the bar or the sidebar | The old fades out, the new fades in. Nothing slides | 150 to 200 ms. Desktop 180 ms (as today) | The same fade |
| A sheet or a question | It's asked | Comes up by a third of its height while it fades in. Spatial spring 0.9 / 700. Leaves faster than it came | About 300 ms in, 200 ms out | Fades only |
| The shade behind it | With the sheet | Fades. Effects spring 1 / 1600 | 150 ms | The same |
| Connecting | The number matched | The rings close in, the laptop lights. Spring 1 / 45 (as today) | 0.9 s. The one long movement in the app | The laptop lights by a 200 ms fade |
| The laptop's light | Here, reconnecting, away | The screen's colour fades | 250 ms | The same |
| Home's header colour | Here to away and back | Violet to grey. Effects spring | 250 ms | The same |
| A paper under the thumb | Dragging | Follows one to one. No easing while held | | No dragging hint. The button sends |
| A paper let go too soon | Released under 56 | Springs back, 0.65 / 110, with a little bounce: it's an object (as today) | About 400 ms | Jumps back |
| A paper flicked | Released past 56 | Leaves upward at the speed of the flick, then fades | 200 to 300 ms | Fades |
| The first-use nudge | Files opens, as in 4.3 | Up 24 and back, same spring as the paper | 600 ms, once | Not shown |
| A paper out of the slot | A file arrives | As far out as the bytes have come. Linear, because it's a measure | As long as the file takes | Only the line fills |
| The bubble under the slot | An offer | Grows from the slot, 0.9 / 700 | 250 ms | Fades |
| A switch | Tapped | The knob slides. Fast spatial 0.9 / 1400. The track's colour fades | About 150 ms | Jumps, the colour fades |
| A button pressed | Down | Phone: shrinks to 96%. Desktop: the fill darkens | 100 ms | Phone: the fill darkens |
| A permission turns to "Allowed" | Back in front | The check fades in, one soft tap in the hand | 200 ms | The same |
| Home's "not allowed yet" card | Appears, leaves | The page makes room. Spring 1 / 320 (as today's `grow`) | 250 ms | Appears |
| The papers make way | The computer goes away | Papers sink, the grey card rises | 250 ms | They swap with a fade |
| A row joins a list | A file is added | Slides in 12 and fades. Ease out | 250 ms (as today on the desktop) | Fades |
| An app's icon arrives | Alerts | Fades in over the letter. Nothing shifts | 100 ms | The same |
| The finger's ring | Trackpad | Follows the finger with no delay. Fades when lifted | 150 ms to fade | The same |
| The pointer in the desktop's Remote drawing | The phone moves it | Follows | | Follows |
| The desktop bubble | Something asks | Fades in and settles 4 down | 150 ms | Fades |
| The signal on Connect | While looking, and only then | Rings spread, 1.7 s each (as today) | Until found | Stands still |

**At rest nothing moves** (D11). The rings on Connect are the one thing that goes on for more than five seconds. They stop when looking stops, and they mean "working", which is what such a movement is allowed to be [WCAG 2.2.2]. With reduced motion they stand still and the words "Looking for…" carry it.

**Touch** stays as decided (P22): connected, a paper past the point, a file landed, failed. New, with the same soft tap as "connected": a permission was allowed.

---

## 6. Accessibility, and the hard cases

The bar is WCAG 2.2 at level AA, and Android's and Apple's own rules where they ask for more.

### 6.1 Contrast of every pair

Words need 4.5:1, large words and the parts of controls 3:1 [WCAG 1.4.3] [WCAG 1.4.11]. Dark is set B.

| Pair | Light | Dark | Needs |
|---|---|---|---|
| Text on surface | 19.5 | 12.9 | 4.5 |
| Text on ground | 13.9 | 10.9 | 4.5 |
| Text on raised | 19.5 | 8.9 | 4.5 |
| Text on the computer's card | 13.9 | 7.6 | 4.5 |
| Text on a control | 16.8 | 9.2 | 4.5 |
| Soft text on surface | 6.5 | 8.7 | 4.5 |
| Soft text on ground | 4.7 | 7.3 | 4.5 |
| Soft text on the computer's card | 4.7 | 5.2 | 4.5 |
| Soft text on grey | **3.9**: use "on grey" there | 6.3 | 4.5 |
| Words on grey ("is away") | 8.2 | 7.7 | 4.5 |
| Sidebar words on ground | 6.4 | 7.7 | 4.5 |
| Accent as a word or link on surface | 6.4 | 8.1 | 4.5 |
| Accent on ground | 4.6 | 6.8 | 4.5 |
| Accent on the computer's card | 4.6 | 4.8 | 4.5 |
| Accent on the phone's card | 5.5 | 6.8 | 4.5 |
| Words on fill (main button, Home's header) | 6.4 | 6.4 | 4.5 |
| Small words on fill, at 85% | 5.1 | 5.1 | 4.5 |
| Danger on surface | 6.5 | 8.3 | 4.5 |
| Danger on ground | 4.7 | 6.9 | 4.5 |
| Danger on a control (Disconnect in the sidebar) | 6.0 | 4.9 | 4.5 |
| Disconnect's outline on the header: white on violet, dark on grey | 6.4, 8.2 | 6.4, 7.7 | 3 |
| A switch that's on: track against surface | 6.4 | 8.1 | 3 |
| A switch that's on: knob against track | 6.4 | 8.1 | 3 |
| A switch that's off: track against surface | 4.6 | 5.0 | 3 |
| A switch that's off: track against ground | 3.3 | 4.2 | 3 |
| The bar: a tab that isn't chosen | 8.0 | 7.5 | 4.5 |
| The bar: the chosen tab on its indicator | 5.2 | 5.9 | 4.5 |
| The focus ring against surface, ground | 6.4, 4.6 | 8.1, 6.8 | 3 |
| The focus ring on fill: white | 6.4 | 6.4 | 3 |
| Words that can't be used | Not required [WCAG 1.4.3], but kept readable | 5.0 | |
| Remote, always dark: white on its ground, the hint on the pad | | 14.0, about 7 | 4.5 |

**Three that fail today** (*worked out* from the code, not seen):

- The phone's switch, off: its track is the text colour at 22% (`Rows.kt`, `Toggle`). That's 1.6:1 on white and 2.0:1 in the dark. It needs 3 [WCAG 1.4.11]. The desktop fixed its own in round 11. The `off` colour in 5.2 fixes both, also on the lilac ground, where the desktop's `#868E9C` would be 2.4.
- Soft text on the light grey card would be 3.9. The card uses its own words colour today, which is right. It must stay so.
- In set B the accent `#B9A4FF` on the computer's card is 3.9. That's why B changes the accent to `#CBBBFF`.

Every pair has to be checked again in the picture and by a test, as `theme.rs` already does for the desktop. The phone has no such test.

### 6.2 Touch, reach and gestures

| Rule | Where it bites |
|---|---|
| 48 by 48 dp, 8 apart [AND touch] | The Clipboard's top-row icons, the cross on a file, the bar's items at 360 wide (68 each: fine) |
| 24 by 24 on the desktop [WCAG 2.5.8] | The bubble's cross is 26: fine. The sidebar's Disconnect is 24 high today and becomes 28 |
| What's used often is low on the phone, what's rare and risky is high [Hoober] | Low: the bar, "Send files", "Take it", "Next". High: Disconnect, Settings, Clear |
| Every drag has a tap [WCAG 2.5.7] | Flicking a paper: "Send files". Dropping on the window: "Choose files" |
| Every gesture with several fingers has one with a single finger [WCAG 2.5.1] | Two-finger scroll: the strip. Two-finger tap: "Right click" |
| Nothing is answered by a tap meant for something else | Answers that can't be undone ignore the first 0.6 s (P26): pairing, Disconnect, "Allow" for the remote |
| The reach charts are rough, not exact [Hoober] | So placement is checked on a real phone in one hand, not from a diagram |

### 6.3 Text at twice the size

The phone has to work at Android's largest text [WCAG 1.4.4]. What's beside each other goes below each other from 1.3 times (as today, `isTextLarge`). Screens scroll and nothing is cut. A long name loses its middle, never its ending (round 11).

**The bar is the one place this can't be met.** Five words in 360 dp have 68 each. "Clipboard" at twice the size is about 112. Material says a bar's words must not be wrapped, cut or shrunk [M3 nav]. WCAG says text must grow to twice its size [WCAG 1.4.4]. Both can't hold. Today the app shrinks all five together, down to 40% (`Shell.kt`, `wordsThatFit`), which breaks Material's rule and can leave 5-point words. See question 8.

The desktop: macOS has no text-size setting for apps to follow [HIG type]. On Linux the desktop's text scale should be followed. Whether GPUI 0.3.0 does is *not checked*.

### 6.4 Screen readers

| What | How it reads |
|---|---|
| A row with a switch | One thing: "Show this phone's alerts on (name), on, switch" (as today, `SwitchLine`) |
| A permission line | "Notifications, not allowed yet. A file from (name) asks to be taken in a notification. Continue, button" |
| A fact on Home | "Memory, 9.2 GB of 16 GB" (as today) |
| The computer coming, going, offering | Said by itself, once, politely (as today, `Aloud`) [WCAG 4.1.3] |
| A permission that was just allowed | Said by itself: "Notifications allowed" |
| The papers | Not a stop. "Send files" is |
| The slot | "Files from (name) come out here" |
| The pad | "Trackpad. Move one finger to move the pointer on (name)". The buttons under it are the way for someone who can't see the pad |
| Icons without a word (sync, Clear, the cross) | Each has a name |
| A hint | Read once, in order, never trapping the focus |
| The desktop's questions | Reached with Tab. They don't take the focus by themselves (D10), so they're also announced when they appear. *Not checked* whether GPUI can announce |

### 6.5 Right to left

Both apps are in English only today, and nothing is translated. For the day they are: the bar's order mirrors, rows mirror (the picture on the right, the control on the left), the slanted edge mirrors, and arrows that mean "back" mirror. The arrows for "to the computer" (up) and "to the phone" (down) don't. The laptop and the phone drawings don't. Numbers, file names and web addresses keep their own direction. No layout in this page uses "left" and "right" where "start" and "end" would do. I didn't read guidance on this, and nothing here was tried.

### 6.6 A phone 360 dp wide

- Home's header: the laptop (124) and the words share a row with 136 left for the name. A long name takes up to five lines and the header grows (as today). Disconnect has its own line, so it never competes for that room.
- Files: the bubble's two answers share a row at 48 high. With large text they stack.
- Alerts: the app's name takes what's left after a 40 icon and a 52 switch, 172 or so, on one line, cut at the end.
- Permissions: the button goes under the sentence, never beside it, so the sentence keeps the full width.
- Remote: the pad keeps at least 240 of height. Under that the two buttons shrink to 56.

### 6.7 A window 760 by 640

- The pane is 516 wide. Files' two halves share it, and names are cut in the middle (as today).
- The sidebar's phone block is 298 high. With the room for the window's buttons, four rows of 40 and Settings it needs about 550 of 640: it fits, with Remote added.
- Permissions has five lines of about 64: it fits without scrolling. If a sixth is needed, the pane scrolls and the header stays.
- Nothing important is at the bottom edge of the sidebar but Settings, which also has a key [HIG sidebars].

### 6.8 Long names

| What | Rule |
|---|---|
| The computer's name on the phone | Up to 2 lines in the small bar on top, 5 on Home, 3 in Settings (as today). In a sentence it's never cut: the sentence wraps |
| The phone's name on the desktop | One line in the sidebar, cut at the end, whole in a tooltip and in Settings |
| A file's name | Three lines in a question. One line in a list, cut in the middle so the ending shows (round 11) |
| An app's name | One line, cut at the end |
| A name with odd characters | Shown as it is. Never used to build a sentence's grammar: "(name) is away" works for any name |

### 6.9 Known shortfalls

- **The phone only works upright** (P25). WCAG wants both ways unless one is essential [WCAG 1.3.4]. See question 6.
- **The bar's words at large text** (6.3).
- **A phone maker's battery saver can stop the app for good**, and the app can't see whether its "start by itself" page was used [DKMA] (`docs/status.md`). The line says what it knows and no more.

---

## 7. Questions for the owner

Each is a real choice. The recommendation comes first.

| # | The question | Recommended | The other way | What the recommendation costs |
|---|---|---|---|---|
| 1 | Which dark? | **Set B**: surface `#2E2748`, ground `#3B3259`, raised `#483E69`, accent `#CBBBFF` | C (barely lighter than today) or A (lightest, but soft text and the accent fail on cards) | The violet header stands out less: 1.8 against its page, 2.3 today. Every dark colour in both apps changes, and the desktop's contrast test has to be redone |
| 2 | The chosen tab's icon: filled, or regular like the rest? | **Regular** (ruling 3), with the indicator, the violet and the heavier word | Phosphor's filled weight for the chosen tab only, which Material asks for [M3 nav] | The chosen tab is a little less obvious than Material would make it |
| 3 | How does someone learn that something is new? | **A small plain mark on a tab that was never opened**, gone for good on the first visit [M3 nav], and the "not allowed yet" card on Home | No mark: only the tab's word and "What you can do" in Settings | It's a dot. Ruling 3 forbids a status pill with a glowing dot. This one has no glow, isn't a status and never comes back, but it's close enough that the owner should see it before it's built |
| 4 | Asking Android not to stop the app to save battery | **The direct yes-or-no question**, which is one tap | Opening Android's list of apps, where the person has to find SyncBridge themselves, which rule 10 rules out | Google Play only allows the direct question for a few kinds of app, and it's doubtful this is one [AND doze]. It's fine for F-Droid and a direct download. It has to be settled before the Play Store (stage 4) |
| 5 | The remote: on as soon as paired, or only after a yes on the computer? | **A yes on the computer first**, asked from the phone with "Ask (name)", remembered for that phone | On by default once paired | One question, once. And a new small message over the link, which is network work (rule 7) |
| 6 | May the phone turn sideways? | **Yes for Remote first**, where a wide pad helps. The rest stays upright until someone needs it | Everything upright (P25) | A sideways layout for two screens. The other tabs still fall short of [WCAG 1.3.4] |
| 7 | The words "Permissions", "Allowed", "Not allowed yet", "Continue", "Open settings", "Ask (name)", "Allow" | **These**, the same in both apps, added to the table of words | Keep "Keep SyncBridge running" as the page's name on the phone and find another for the desktop | "Permissions" is Android's and Apple's own word, so it's found without thinking. It's less warm than "Keep SyncBridge running", which only ever fitted four of the lines |
| 9 | The row of the app's colours at the end of Home | **Keep it**, as approved in round 6, until the owner says otherwise | Drop it: it tells nothing about the computer | Nothing. It was removed once without being asked, so it isn't decided here |
| 10 | The send button on Files | **Show both in the picture**: the round button with the icon (approved before round 11), and the same button with the words "Send files" | Either one | The round one tells a newcomer less. The worded one is close to the labels that were ruled out (ruling: no labels at the slot or the papers), so only the owner can say whether a word on the button itself counts |
| 8 | The bar's words at very large text | **Grow them as far as they fit on one line, never under 12, and stop there.** Icons and screen-reader names carry the rest | Shrink all five together (today), or let them wrap to two lines | Five single words don't reach twice their size on a narrow phone. That's a stated gap against [WCAG 1.4.4], chosen over breaking [M3 nav] |

---

## 8. What I couldn't establish

- **Whether any of this looks right.** Nothing was drawn or run. The cut-off papers, the Alerts lag and the failing switch are from reading code.
- **Material's dark-theme page for version 2** returned no text, so its numbers for overlays and text opacity aren't used here. Material 3's tones are from Google's own component docs.
- **Apple's guidance says nothing about what to do after a refusal** [HIG privacy]. That part rests on Android and Nielsen Norman.
- **No guidance was found** for ordering a long list of apps, for icon-only buttons against labelled ones in a top row, for the lilac against the grey control fill, or for right-to-left beyond common practice.
- **macOS, not checked:** whether GPUI 0.3.0 can read the notification and banner state, announce to VoiceOver, or ask for notifications without posting one. The addresses for the Accessibility and Login Items pages. Whether an app without a certificate keeps its Accessibility trust across builds. Whether macOS asks before the app writes into Downloads. Whether the running app may ask `pluginkit` about the Share extension.
- **Android, not checked:** "Restricted setting" on notification access for an app installed outside a store. Whether the overlay page opens at this app's line on new Android. Which call reports "restricted in the background". How a refusal counts for the local network permission on Android 17 beyond what [AND lnp] says.
- **Linux:** everything. It was never run (`docs/status.md`). The remote on Wayland may not be possible on every desktop.
- **The desktop's Connect buttons:** `features.md` says "Yes, connect" and "Cancel". I didn't read which words the screen has now.

---

## Sources

Read on 2026-12-26. Each line says what the page advises, in my words.

**Material Design 3**

- [M3 nav] m3.material.io/components/navigation-bar/guidelines, and github.com/material-components/material-components-android/blob/master/docs/components/BottomNavigation.md. Three to five top-level places. Every item has an icon and a word of one or two words. Don't wrap, cut or shrink the words. A filled icon for the chosen item. An indicator 56 by 32. A small badge shows an update. Tapping the chosen item goes to the top. No swiping between items.
- [M3 roles] m3.material.io/styles/color/roles. Colours are used in fixed pairs so contrast holds. Surface for backgrounds, containers for cards and sheets, error for what went wrong.
- [M3 tones] github.com/material-components/material-components-android/blob/master/docs/theming/Color.md. In the dark, surface is tone 6 and the containers 4, 10, 12, 17 and 22, with "bright" at 24. Tone replaces the old overlays. An app may use its own colours instead of the wallpaper's.
- [M3 elevation] m3.material.io/styles/elevation/applying-elevation. Parts that overlap differ in tone. Few levels. Shadows only where tone isn't enough.
- [M3 contrast] m3.material.io/foundations/designing/color-contrast. 4.5:1 for small text, 3:1 for large text and graphics. Buttons in a group need 3:1 against the background. One that stands alone doesn't.
- [M3 lists] m3.material.io/components/lists/guidelines. The picture leads, the control ends the row, the same in every row. One to three lines of second text.
- [M3 switch] m3.material.io/components/switch/guidelines. A switch works at once, has a label that says what on does, and isn't for choosing between two opposite things: that's a pair of joined buttons.
- [M3 sheets] m3.material.io/components/bottom-sheets/guidelines. A sheet that blocks is closed by its own action, a tap on the shade, or a swipe down. It starts at half the screen at most.
- [M3 search] m3.material.io/components/search/guidelines. Search is for many items, at the top of what it searches.
- [M3 motion] m3.material.io/styles/motion/overview/how-it-works, and .../docs/theming/Motion.md. Springs, in a bouncy scheme and a plain one for tools. Spatial springs for moving, effects springs for colour and fading. Fast for small things, slow for a whole screen. Durations from 50 to 1000 ms. Entering slows down, leaving speeds up.
- [M3 type] developer.android.com/develop/ui/compose/designsystems/material3. The type scale (32/40, 24/32, 22/28, 16/24, 14/20, 12/16 among others), regular and medium. A product needn't use all of it. A shape scale from extra small to extra large.

**Android**

- [AND perm] developer.android.com/training/permissions/requesting. Ask in context. Explain first when the reason isn't plain. Never block. After a refusal say what's off, be specific, don't nag. Two refusals end the system's prompt.
- [AND perm-notes] developer.android.com/training/permissions/usage-notes. Don't ask for everything at startup. Ask for less.
- [AND special] developer.android.com/training/permissions/requesting-special. Some permissions are granted on a settings page, not in a prompt. Explain before sending people there, say how to grant it there, and look again when the app comes back.
- [AND notif] developer.android.com/develop/ui/views/notifications/notification-permission. Let people get to know the app first. Ask from something they did. A foreground service runs without the permission, but its notice then only shows in the task manager.
- [AND lnp] developer.android.com/privacy-and-security/local-network-permission. From Android 17 the local network needs a runtime permission, in the "Nearby devices" group. Without it local traffic fails.
- [AND doze] developer.android.com/training/monitoring-device-state/doze-standby. Two ways to ask about battery saving: the list in settings, or a direct question that Google Play allows only for a few kinds of app.
- [AND lists] developer.android.com/develop/ui/compose/lists. Stable keys for items. Items keep their size while pictures load.
- [AND touch] support.google.com/accessibility/android/answer/7101858. Targets of 48 by 48 dp, 8 apart.

**Apple**

- [HIG dark] developer.apple.com/design/human-interface-guidelines/dark-mode. Dimmer behind, brighter in front. 4.5:1 at least, 7:1 for an app's own colours. Follow the system. Don't add an appearance setting of your own.
- [HIG privacy] .../privacy. Ask when the feature is used. At launch only when the app can't work without it and the reason is plain. One specific sentence of why. A screen before the prompt has one button and no way round.
- [HIG onboarding] .../onboarding. Best is none. If any: short, optional, by doing, with tips at the place and time. Postpone setup and permissions.
- [HIG sidebars] .../sidebars. For top-level places, on the leading side, two levels at most, not hidden by default, nothing critical at the bottom.
- [HIG settings] .../settings. Few settings, good defaults. Options for one task stay with that task. On a Mac, Settings opens from the app menu with Cmd and comma.
- [HIG menubar] .../the-menu-bar. A menu bar icon shows a menu. The system may hide it, so don't depend on it.
- [HIG motion] .../motion. Only with a purpose, brief, can be cancelled, optional.
- [HIG notif] .../notifications. Short. Nothing private in them. Don't send several about one thing.
- [HIG type] .../typography. The Mac's styles: 22/26, 17/22, 15/20, 13/16, 12/15. Body 13, nothing under 10. Avoid light weights. Few typefaces. macOS has no Dynamic Type.
- [TN3179] developer.apple.com/documentation/technotes/tn3179-understanding-local-network-privacy. macOS 15 asks at the first local network use. No call reads the state. It's inferred from refusals.
- [AX] developer.apple.com/documentation/applicationservices/1459186-axisprocesstrustedwithoptions. Tells whether the app is trusted for Accessibility, and can make the system ask.

**Nielsen Norman Group**

- [NNg perm] nngroup.com/articles/permission-requests. Only core permissions at first launch. The rest when its feature is used. Say the benefit first. After a refusal explain, and link to the exact place.
- [NNg empty] nngroup.com/articles/empty-state-interface-design. An empty screen says that it's empty, teaches, and gives a way to start.
- [NNg onboarding] nngroup.com/articles/mobile-app-onboarding. Most apps need none. Tours don't help. Help at the moment of need does.
- [NNg overlay] nngroup.com/articles/mobile-instructional-overlay. One short hint at a time, at the place, that doesn't look like a control.
- [NNg confirm] nngroup.com/articles/confirmation-dialog. Only before what's serious. Say exactly what happens. Buttons that name the outcome.
- [NNg proximity] nngroup.com/articles/proximity-consequential-options. Keep what's risky away from what's used often, and make it look different.
- [NNg status] nngroup.com/articles/visibility-system-status. Always show what's going on, promptly.
- [NNg time] nngroup.com/articles/response-times-3-important-limits. 0.1 s feels instant. 1 s keeps the thought. 10 s loses attention.
- [NNg skeleton] nngroup.com/articles/skeleton-screens. Under a second, no indicator. Otherwise the real shape, filled as it comes.
- [NNg toggle] nngroup.com/articles/toggle-switch-guidelines. Works at once. A label that says what on means.
- [NNg dark] nngroup.com/articles/dark-mode. Light reads a little better for most. Offer dark, and follow the system.

**Others**

- [WCAG …] w3.org/TR/WCAG22. 1.3.4 both orientations. 1.4.1 not colour alone. 1.4.3 text 4.5:1. 1.4.4 text to twice its size. 1.4.11 parts of controls 3:1. 2.2.2 what moves for more than 5 s can be stopped, unless it shows that something is working. 2.4.7 focus is visible. 2.5.1 a way with one finger. 2.5.7 a way without dragging. 2.5.8 targets of 24 by 24. 4.1.3 changes are announced.
- [Hoober] uxmatters.com/mt/archives/2013/02/how-do-users-really-hold-mobile-devices.php. About half hold a phone in one hand. The thumb reaches the lower middle easily and the top corners badly. The author later called his charts rough.
- [DKMA] dontkillmyapp.com. Which phone makers stop background apps hardest. Not an official source, but the one that keeps the list.
