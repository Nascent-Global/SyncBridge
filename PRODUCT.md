# Product

## Register

product

## Users

Anyone with an Android phone and a Mac or Linux computer, not only people who know computers. They are in the middle of something else: a photo is on the phone and wanted on the computer, a link is on the computer and wanted on the phone, the phone buzzed while their hands are on the keyboard. They open SyncBridge rarely and meet it mostly at its edges: a share menu, a notification, a bubble under the menu bar icon. The job is to move one thing across and get back to what they were doing.

## Product Purpose

The phone and the computer feel like one device. They find each other by themselves on the same Wi-Fi, and moving something between them takes one gesture. There is one phone with one computer, paired once, with no account and no server, and nothing leaves the network. It works while closed, and nothing arrives without a yes. It is free and open source.

Success is someone forgetting the app is there: the file is simply on the other device, the copied text simply pastes.

`design/GOAL.md` is the full statement, with what is left out on purpose.

## Brand Personality

Plain, physical, quiet.

- **Plain:** short words about the person's own things ("Take it", "Send up to your Mac"), the computer called by its real name, errors that say what happened and what to do next. No jargon, no cheerfulness.
- **Physical:** things behave like objects. A file is a paper that comes out of a slot and follows the thumb, the computer is a laptop whose screen lights when it's there, and a slanted edge marks where things pass between the two devices.
- **Quiet:** nothing asks for attention it hasn't earned. No sounds, nothing moving at rest, no badge or notification that isn't about the person's own file, text or alert.

Measured against: AirDrop and Handoff for being simply there with almost no interface; KDE Connect for breadth, without its settings-heavy feel; LocalSend for one clear job done plainly, with nothing to sign up for.

## Anti-references

- Anything that reads as machine-made: status pills with a glowing dot, small capital labels above every section, rows of identical cards with an icon and a heading, gradient text, glass for decoration, a coloured stripe down one side of a card, hand-drawn line icons that look generic. Small icons are Phosphor, regular weight, in both apps.
- A settings-heavy companion app where every feature is a page of switches and the person has to configure before anything works.
- A dashboard: numbers and charts shown because they exist, not because someone needs them.
- Sample content. A screen with nothing real to show gets an empty screen that is personal and can be used, never made-up files or messages.
- Nagging: onboarding tours, repeated permission prompts, "rate this app", notifications about the app itself.

## Design Principles

1. **The computer is the home.** The phone app starts from the paired computer and returns to it. Each device shows the other as a thing that is here or away, not as a connection status.
2. **One gesture, and also a button.** The fast way is physical (flick a paper, drop a file). The obvious way is always there too, labelled in words.
3. **Every state says what to do.** Looking, connected, reconnecting, away, offered, moving, failed, empty and refused each have their own screen and their own sentence. Silence is a defect.
4. **Ask once, at the moment it matters.** A permission is asked when the person turns on the thing that needs it, with one sentence of why. A yes that was given is remembered, and a yes for one computer is not a yes for another.
5. **The same on both sides.** One name for each thing, one look for each kind of control, on the phone and on the computer.
6. **Features appear when they work.** Nothing half-built is shown. A feature has no place in the app until it does its job on a real phone.

## Accessibility & Inclusion

- Text contrast at least 4.5:1, and 3:1 for large text and for the parts of controls that carry meaning.
- Touch targets at least 48 dp on the phone. On the computer, every action can be reached with the keyboard and shows where the focus is.
- A screen reader (TalkBack, VoiceOver, Orca) reads every state and every control by name.
- Text at twice the size still fits. Screens scroll rather than cut off.
- With "Remove animations" or "Reduce motion" on, movement becomes a short fade.
- Meaning never rests on colour alone: the lit laptop also has words under it.
- Vibration follows the phone's own setting, and there are no sounds.
