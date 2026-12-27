# SyncBridge documentation

SyncBridge connects one Android phone with one computer (macOS, Linux or Windows) on the same local network. Once paired, the two stay connected over QUIC, an encrypted transport on top of UDP. They share files and folders, the clipboard, the phone's notifications and web addresses, and the phone can be the computer's trackpad, keyboard and slide remote. There is no account and no server.

To install or build SyncBridge, see the [README at the top of the repository](../README.md).

| Page | What it covers |
|---|---|
| [features.md](features.md) | What a person can do, feature by feature, with every switch and limit |
| [status.md](status.md) | What works, what is untested and what is not built, with the known limits and risks |
| [privacy-and-security.md](privacy-and-security.md) | What leaves each device, what is kept and for how long, permissions, and the limits of the design |
| [architecture.md](architecture.md) | The pieces, where each one runs, the threads, how the repository is laid out, and where to start reading |
| [protocol.md](protocol.md) | Everything on the network: identities, pairing, finding devices, the lasting connection, every kind of stream |
| [desktop.md](desktop.md) | The desktop app: modules, screens, running in the background, files from outside, settings, and what differs between macOS, Linux and Windows |
| [android.md](android.md) | The Android app: packages, the bridge to the engine, the foreground service, permissions, components |
| [engine.md](engine.md) | The Rust library the Android app loads: its functions, its events, how Kotlin polls it |
| [glossary.md](glossary.md) | The words the code and the apps use for their own things |
