// "SyncBridge" in the Share menu of the Finder and other apps.
//
// macOS runs this small program, not the app, when someone picks it. It shows nothing: it
// passes the chosen files on to the app as one address, like
// `syncbridge-send:?file=%2FUsers%2Fme%2FBeach%2Ejpg&file=...`, and is done. The app reads that
// in `src/outside/mod.rs` and shows its small sending window. `bundle-mac.sh` builds this into
// `SyncBridge.app/Contents/PlugIns`.

import AppKit

/// macOS wants something with a view here, and tells the app that shared the files that it went
/// wrong if there's none. So there is one, with nothing in it and no size. It's gone before it
/// could be shown.
@objc(ShareHandler)
final class ShareHandler: NSViewController {
    override func loadView() {
        view = NSView(frame: .zero)
        preferredContentSize = .zero
    }

    override func viewDidLoad() {
        super.viewDidLoad()
        guard let context = extensionContext else { return }
        let items = context.inputItems.compactMap { $0 as? NSExtensionItem }
        let files = items.flatMap { $0.attachments ?? [] }
            .filter { $0.hasItemConformingToTypeIdentifier(fileAddress) }

        // Each one answers when it likes, so they're put back in the order they were chosen.
        var paths = [String?](repeating: nil, count: files.count)
        let lock = NSLock()
        let all = DispatchGroup()
        for (index, file) in files.enumerated() {
            all.enter()
            file.loadItem(forTypeIdentifier: fileAddress, options: nil) { item, _ in
                let path = path(of: item)
                lock.lock()
                paths[index] = path
                lock.unlock()
                all.leave()
            }
        }
        all.notify(queue: .main) {
            if let address = address(for: paths.compactMap { $0 }) {
                // To the app this is part of, and not to another copy of it somewhere else.
                NSWorkspace.shared.open(
                    [address], withApplicationAt: app, configuration: NSWorkspace.OpenConfiguration())
            }
            // Right away. Waiting for the app would leave time for an empty sheet to show up.
            context.completeRequest(returningItems: nil)
        }
    }
}

/// How macOS names the kind of thing that says where a file is.
private let fileAddress = "public.file-url"

/// The app this is built into: three folders up from `Contents/PlugIns/SyncBridgeShare.appex`.
private let app = Bundle.main.bundleURL
    .deletingLastPathComponent().deletingLastPathComponent().deletingLastPathComponent()

/// Where a shared file is. Apps hand it over in more than one shape.
private func path(of item: NSSecureCoding?) -> String? {
    var url: URL?
    if let item = item as? URL {
        url = item
    } else if let item = item as? Data {
        url = URL(dataRepresentation: item, relativeTo: nil)
    } else if let item = item as? String {
        url = URL(string: item)
    }
    guard let url, url.isFileURL else { return nil }
    return url.path
}

/// The address that hands the files to the app. Everything but plain letters and digits is
/// written as a percent sign and two digits, so no name can be mistaken for part of the address.
private func address(for paths: [String]) -> URL? {
    let files = paths.compactMap { $0.addingPercentEncoding(withAllowedCharacters: .alphanumerics) }
    if files.isEmpty {
        return nil
    }
    return URL(string: "syncbridge-send:?" + files.map { "file=" + $0 }.joined(separator: "&"))
}
