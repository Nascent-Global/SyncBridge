# Status

This page says how far each part of SyncBridge is. For how a feature behaves, see [features.md](features.md).

| State | Meaning |
|---|---|
| Works | In use between a real phone and a real computer |
| Built, untested | The code is there and its unit tests pass. It has not been tried between real devices |
| Untested | It has not been run in this setting |
| Not built | There is no code for it |

## Platforms

| Platform | State |
|---|---|
| Android 12 and later | Works |
| macOS on Apple silicon | Works |
| Linux, x86-64 | Untested |
| Windows 10 and 11, x86-64 | Untested |
| iPhone | Not built |

The Linux and Windows apps compile and have not been started on a real desktop. An iPhone app is not planned.

## Features

Between an Android phone and a Mac.

| Feature | State |
|---|---|
| Pairing by scanning the computer's code, or by opening its link | Works |
| Pairing by tapping the computer on the phone, and saying yes at the computer | Built, untested |
| Disconnecting from either device | Works |
| Files, both ways | Works |
| A folder from the computer to the phone | Works |
| A folder from the phone to the computer | Not built |
| Answering an offer on the phone's notification while the app is closed | Works |
| A question opening by itself over the phone's home screen | Built, untested |
| A screenshot offered right after it was taken | Built, untested |
| Clipboard text, both ways | Works |
| Pictures on the clipboard, both ways | Built, untested |
| "Send what I copied" on the phone's notification | Works |
| The phone's notifications on the computer | Works |
| A switch for each app's notifications | Built, untested |
| The computer asking the phone to show its notifications | Built, untested |
| Closing a notification on the phone from the computer | Built, untested |
| Closing one in the Mac's Notification Centre so that it closes on the phone | Not built |
| Answering a notification from the computer | Not built |
| A web address opened on the other device | Built, untested |
| Ring my phone | Built, untested |
| Details each device shows about the other, and the phone's low battery on the computer | Built, untested |
| The remote: trackpad, slides and typing | Works |
| The remote: media keys and the volume | Built, untested |
| The remote: the pointer spot and "Hold to point" | Built, untested |
| The remote: the slides timer, "Natural scrolling" and "Pointer speed" | Built, untested |
| Staying connected while the phone app is closed, and reconnecting after a restart or a change of network | Works |
| The bubble under the Mac's menu bar icon | Works |
| The panel under the menu bar or tray icon | Built, untested |
| Pairing, disconnecting and Settings from the panel, without the window | Built, untested |
| The Material theme with its four sets of colours, on the phone | Built, untested |
| The Material theme with its four sets of colours, on the computer | Built, untested |
| Starting with the computer | Built, untested |
| Sharing to the computer from another app on the phone | Works |
| "Send to Mac" over selected text on the phone | Built, untested |
| "SyncBridge" in the Mac's Share menu | Works |
| "Open With", the Dock icon and "Send to phone" on a Mac | Built, untested |
| The Permissions page on the phone | Works |
| The Permissions page on the computer | Built, untested |
| "Check for updates" | Built, untested |
| A Quick Settings tile on the phone | Not built |

Transfers over the internet, linking without a local network, screen mirroring, calls and SMS are not planned.

## The desktop app on each system

| Part | macOS | Linux | Windows |
|---|---|---|---|
| Pairing, files, clipboard text, notifications from the phone | Works | Built, untested | Built, untested |
| A picture copied on the computer going to the phone | Built, untested | Built, untested | Built, untested |
| A picture from the phone landing on the clipboard | Built, untested | Not built | Not built |
| Skipping what a password manager copied | Built, untested | Not built | Built, untested |
| The remote: pointer, clicks, scrolling, slides and typing | Works | Built, untested | Built, untested |
| The remote: media keys | Built, untested | Not built | Built, untested |
| The remote: the volume and the pointer spot | Built, untested | Not built | Not built |
| The icon in the menu bar or tray, with its menu | Works | Built, untested | Built, untested |
| The panel under the icon | Built, untested | Built, untested | Built, untested |
| The Material theme | Built, untested | Built, untested | Built, untested |
| The bubble under the icon | Works | Not built | Not built |
| "Open (site) on my phone" in the icon's menu | Built, untested | Not built | Not built |
| Starting with the computer | Built, untested | Built, untested | Built, untested |
| Files handed in as arguments ("Open With") | Built, untested | Built, untested | Built, untested |
| "SyncBridge" in the Share menu | Works | Not built | Not built |
| "Send to phone" in the right-click menu | Built, untested | Not built | Not built |
| The Permissions page | Built, untested | Built, untested | Built, untested |
| Asking the firewall to let SyncBridge through | Not needed | Built, untested | Not needed |
| Following the system's setting for less motion | Built, untested | Not built | Built, untested |

On Linux the panel is a small window of its own, because a tray icon there can only show a menu. Linux has no mark for what a password manager copied, so there is nothing to skip by.

## Conditions

| Condition | State |
|---|---|
| The phone's own hotspot as the network | Untested |
| Phones whose maker stops background apps to save battery | Untested |
| Larger text and TalkBack on the phone | Untested |
| Restoring the phone from a backup | Untested |
| Typing through the remote with autocorrect, swipe typing, voice input or another language's keyboard | Untested |

## Distribution

| Where | State |
|---|---|
| Play Store | Not built |
| F-Droid | Not built |
| The download page in `website/` | Published at https://syncbridge.nascentlab.dev/ by the "Download page" workflow, whenever `website/` changes on `main`, a release is made or changed, or a build on GitHub adds its file to one. A copy of the list of releases is published with the page, and the page shows that copy when GitHub can't be asked, as happens when a network has used up the questions GitHub answers in an hour. Tried on the published page while GitHub refused: the copy the workflow saved showed the downloads. Starting the workflow from a release or from a build hasn't run yet |

Builds for every system are on the GitHub releases page. From 1.0.0 on a release holds four plain files and a list of checksums: the phone's APK, the Mac app in a zip (an app is a folder, so it can't be one file otherwise), and the program itself for Windows and for Linux. Up to 0.4.0 the Windows and Linux downloads were archives. `install.sh` installs either kind on Linux: with the plain program it takes the menu entry and the icons from the repository as it was at the release's tag. Its steps were run on a Mac against the 1.0.0 release, with the GitHub tool signed in: the newest release was found, the Linux program and the Mac zip matched the list of checksums, and the program, its menu entry and eight icons were put into a scratch home folder. It hasn't run on Linux, and its other way of fetching, with `curl`, wasn't tried. The Nix package fetches the plain program too, with 1.0.0's checksum, and hasn't been tried since. The download page shows the same releases: the newest as a download under each system's logo, and the older ones in a small list under each download. It is plain files with nothing to build, and it asks GitHub for the list when it's opened.

## Known limits

- **Nothing is queued.** A file, a clip or a notification that can't be delivered now fails or is dropped.
- **Only the local network.** Both bands of one router are one network. A guest network, another router and mobile data are other networks, and SyncBridge doesn't cross them.
- **The macOS app is signed without a developer certificate.** macOS remembers the Accessibility permission for one exact build, so the remote has to be allowed again after the app is built or updated.
- **A Mac shows the phone's notifications without a banner until banners are allowed.** macOS asks once, in a prompt that leaves after a few seconds. Unanswered, notifications still land in Notification Centre and in SyncBridge's list. A line above the list on the Alerts screen says how macOS stands, with a button for it.
- **Closing a notification in the Mac's Notification Centre doesn't reach the phone.** GPUI 0.3.0 has no way to hear of it. The cross on the Alerts screen does.
- **The Share menu extension can report a failure the first time** it is used after a new build, and flash an empty sheet. The files still go.
- **The login item names the program where it was** when the switch was flipped. If the app is moved, it puts that right the next time it is opened, and until then nothing starts at login.
- **Right after a new build, macOS can hold back the app's network traffic** for about 10 seconds, without an error.
- **On Linux and Windows, "Open With" starts a second SyncBridge** if one is already running, and that one cannot reach the phone.
- **Without a tray icon on Linux**, as on GNOME without an extension, closing the window quits the app.
- **Asking the firewall on Linux has never run on a Linux computer.** The app looks for firewalld and ufw and asks through the desktop's password window, and all of that is only checked by tests that need no firewall. The line itself hasn't been looked at on a screen yet: a debug build can pretend a firewall for that, on any system. What is not known: whether firewalld's and ufw's tools answer as the code expects, how the password window reads (for firewalld it names `/bin/sh`, because one shell lets the ports in now and after a restart with one password), and whether a desktop without a password window is told apart from a wrong password. Pairing behind a firewall with the four ports open hasn't been tried either.
- **What the firewall line on Linux can't know.** firewalld is only asked about its usual zone, so a network that's put in another zone, or a zone that lets everything in, reads as "not let through" or is opened in the wrong place. ufw tells nobody but an administrator what it lets in, so its line goes by the yes it got once, or by a phone that's connected, and stays "Allowed" if someone takes the rule out later. Rules written by hand in nftables or iptables aren't seen at all: there the line says "Allowed" and the README names the ports. If firewalld's tool fails after the password was given, the line stays at "Not allowed yet" with "Try again" and never offers the command. And on Linux, Connect no longer says when the system itself refuses to send on the network, which it said before. When the computer itself looks for the phone, the answers come to a port a firewall doesn't know, so there the phone has to be the one that finds the computer, which it always tries.
- **Another program on one of the computer's pairing ports.** SyncBridge then pairs on any free port, which works without a firewall. Behind one that pairing can't be reached, and the Local network line on Linux says "Another program is in SyncBridge's way", with "Try again". On a Mac and on Windows nothing says so.
- **A phone's own cleaner can stop SyncBridge for good.** When a phone maker's battery saver kills the app without saying why, that looks the same as a person stopping it, so it stays stopped until it's opened.
- **On the phone, the screenshot offer and ringing while the app is closed need "Connect by itself".** Both live in the background service.
- **"Connect" on the question about a pairing link can take up to 7 seconds to count** when the app was opened only just before. It's the guard against taps that were meant for something else, and it waits that long when Android doesn't say that the screen has opened.
- **A picture from the computer can stay in the phone's cache after the app was killed.** It is deleted when a newer one arrives, on "Clear", on disconnect and with another computer. Nothing deletes it when the app starts.
- **No line fills up while a picture crosses the clipboard.** The link doesn't say how far a picture is.
- **On the computer, a picture that can't be opened is dropped without a word.**
- **On the computer, "What you can do" in Settings doesn't list** pictures, web addresses, ringing, closing a notification or the media keys.

## Known risks

- **Pairing by tapping the computer is checked at the computer only.** The phone says yes by itself, so something on the same network that pretends to be a computer, and gets tapped, is paired with the phone. Scanning the code doesn't have this gap. More in [privacy-and-security.md](privacy-and-security.md).
- **Some phone brands stop background apps** whatever an app does. The phone's Permissions page has a line for the battery exemption and, on phones whose maker is known to have one, for the maker's own "start by itself" page.
- **Battery.** A quiet connection still sends a keep-alive every 5 seconds. What that costs on a phone has not been measured.
- **Some Wi-Fi networks stop devices from finding each other.** Scanning the code can still work, unless the network blocks all traffic between devices.
- **Speed depends on the Wi-Fi band.** With the phone on 2.4 GHz and the computer on 5 GHz of the same router, 2.5 MB took about 20 seconds to the phone and 1 second back. With both on 5 GHz it took under a second each way.
- **The Play Store restricts apps that ask for the battery exemption**, which SyncBridge does.
- **On GNOME under Wayland the window may have no title bar.** The desktop draws none there, and the app draws its own only on Windows.
- **The computer's first start has not been seen.** Its page and its drawings were built from the picture's measures. It's in the window only: the panel under the icon says "Set up SyncBridge first" and opens the window, which was built from words and has no picture. Whether macOS's question about the local network really waits for "Continue" needs a Mac that never ran SyncBridge. On Linux the page is the switch for starting with the session alone, and on Windows two lines; neither has run. The small fades when a line is allowed aren't built, and the keyboard doesn't start on the page's title.
- **The compact panel under the icon has been seen on a Mac, and what that showed is fixed.** Its height follows what it holds, by measuring after it's drawn. On the Mac that measure went wrong: the piece that measures sat under the pane's list and not over it, so it took what the pane holds from the wrong place, and the height settled where a pane showed half of what it holds. On the way there it could ask for a height below nothing, as after "Disconnect", which macOS answers by putting the window in the bottom left corner of the screen. Now it measures from the pane's top, the panel is drawn as tall as its window is, so the measure doesn't change on the way to a new height, and the window is never asked for less than 96 or for more than the screen has room for under the icon. A debug build that opened its own panel and wrote down every height went through the code, the four parts, Settings and "Disconnect": each page was as tall as it was measured to need, each change was one glide, and the window stayed under the icon. Nobody has looked at it with their eyes since. On Windows and Linux it hasn't run. Three of its icons (the ringing bell, and the ones for "Quit" and "Open") wait for their Phosphor files: until then "Ring my phone" has the plain bell and the other two their word alone.
- **A window smaller than the app asks for has not been seen.** In a tiled window words now wrap or end in an ellipsis and things go under each other. That was worked out from the layout code and not looked at on a screen, on any system. A window narrower than about 600 is still not usable.
- **The Material theme has hardly been seen.** On the phone it was looked at on an emulator, screen by screen, and not on a real phone, with large text, with a screen reader or in a right-to-left language. On the computer nobody has seen it at all: its shapes are drawn by hand, and a wrong one would only show on a screen.
- **The magnifying glass in the phone's Apps search** was typed in from memory and still has to be compared with Phosphor's own file.
- **On Windows, three things only a real machine can show:** whether the lock check can read what it needs (if not, the remote never starts), whether Windows drops injected input behind its lock and its administrator prompts, and whether notifications show for a program that isn't installed from the Store.

## Automated tests

Tests live next to the code they test.

| Where | What they cover |
|---|---|
| `rust/crates/core/src/net/` | Identity, the paired list, pairing with a code and by number, finding devices, listing networks, the link (connecting, both calling, reconnecting, files both ways), sending and receiving files and folders, clips, pictures, details, alerts and closing them, web addresses, ringing, the remote with its media keys, volume and spot, the questions either device can ask the other, what each device can do, the text encoding, and file names made safe for Windows |
| `rust/crates/core/src/` | `format`, `clip`, `transfer`, `user` |
| `rust/crates/mobile/src/tests.rs`, `keys.rs` | The whole way through the engine, on one computer, and which notifications the computer may close |
| `rust/crates/desktop/src/` | The settings file, the login item, files from outside, the macOS Service, the wording of notifications, reading the system's details, the clipboard watch, a picture's size and preview, the words about a web address and about ringing, the phone's low battery, the contrast of the colours, and parts of the small windows and the tray. The Windows code runs against a stand-in for Windows' own functions |
| `rust/crates/cli/src/job.rs` | Reading a path that was dragged into the terminal |
| `android/app/src/test/` | The QR code reader, which pairing codes may be used, the lines of the Permissions page, the states of the Alerts tab, the questions between the devices, pictures, web addresses, ringing, screenshots, the remote, the contrast of the colours in both themes, which theme a phone starts in, and the Material theme's shapes and lists. The full list is in [android.md](android.md#tests) |

The link and engine tests use real network ports on the local computer, so they cannot run while SyncBridge itself is open there. The GitHub workflows build the desktop app for Linux and for Windows when started by hand, and run no tests.
