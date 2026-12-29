#!/bin/sh
# Builds rust/target/SyncBridge.app. Pass --release for an optimised build. Set
# SYNCBRIDGE_FOR_RELEASE=1 for a build that's handed on: then macOS isn't told about the app.
set -eu
here=$(cd "$(dirname "$0")" && pwd)
root=$(cd "$here/../.." && pwd)
profile=debug
[ "${1:-}" = "--release" ] && profile=release

cargo build --manifest-path "$root/Cargo.toml" -p syncbridge-desktop "$@"

app="$root/target/SyncBridge.app"
mkdir -p "$app/Contents/MacOS" "$app/Contents/Resources"
# Swapped in under its final name, so that a copy of the app that's running keeps the old one.
cp "$root/target/$profile/syncbridge-desktop" "$app/Contents/MacOS/syncbridge-desktop.new"
mv "$app/Contents/MacOS/syncbridge-desktop.new" "$app/Contents/MacOS/syncbridge-desktop"
cp "$here/assets/syncbridge.icns" "$app/Contents/Resources/"
cat > "$app/Contents/Info.plist" <<'PLIST'
<?xml version="1.0" encoding="UTF-8"?>
<!DOCTYPE plist PUBLIC "-//Apple//DTD PLIST 1.0//EN" "http://www.apple.com/DTDs/PropertyList-1.0.dtd">
<plist version="1.0">
<dict>
  <key>CFBundleName</key><string>SyncBridge</string>
  <key>CFBundleIdentifier</key><string>com.nascent.syncbridge</string>
  <key>CFBundleExecutable</key><string>syncbridge-desktop</string>
  <key>CFBundleIconFile</key><string>syncbridge</string>
  <key>CFBundlePackageType</key><string>APPL</string>
  <key>CFBundleShortVersionString</key><string>__VERSION__</string>
  <key>CFBundleVersion</key><string>__VERSION__</string>
  <key>NSHighResolutionCapable</key><true/>
  <key>NSLocalNetworkUsageDescription</key><string>SyncBridge looks for your phone on this network, and sends files to it.</string>
  <!-- Files and folders can be handed to the app: "Open With" in the Finder, and dropping them
       on the Dock icon. "Alternate" keeps it from becoming what opens them on a double-click.
       The first three cover anything dropped on the icon. "Open With" only lists an app for the
       kinds of file it names, which is what the rest are for. -->
  <key>CFBundleDocumentTypes</key>
  <array>
    <dict>
      <key>CFBundleTypeName</key><string>File or folder</string>
      <key>CFBundleTypeRole</key><string>Viewer</string>
      <key>LSHandlerRank</key><string>Alternate</string>
      <key>LSItemContentTypes</key>
      <array>
        <string>public.item</string>
        <string>public.data</string>
        <string>public.folder</string>
        <string>public.text</string>
        <string>public.image</string>
        <string>public.audiovisual-content</string>
        <string>public.archive</string>
        <string>public.composite-content</string>
        <string>public.spreadsheet</string>
        <string>public.presentation</string>
        <string>public.font</string>
        <string>public.executable</string>
        <string>public.3d-content</string>
      </array>
    </dict>
  </array>
  <!-- "Send to phone" in the Finder's right-click menu. macOS calls sendToPhone:userData:error:
       on the app, see src/outside/service.rs. -->
  <key>NSServices</key>
  <array>
    <dict>
      <key>NSMenuItem</key>
      <dict><key>default</key><string>Send to phone</string></dict>
      <key>NSMessage</key><string>sendToPhone</string>
      <key>NSPortName</key><string>SyncBridge</string>
      <key>NSSendFileTypes</key>
      <array><string>public.item</string></array>
      <key>NSRequiredContext</key><dict/>
    </dict>
  </array>
  <!-- "SyncBridge" in the Share menu hands its files over as an address that starts like this,
       see share-extension/Share.swift and src/outside/mod.rs. -->
  <key>CFBundleURLTypes</key>
  <array>
    <dict>
      <key>CFBundleURLName</key><string>com.nascent.syncbridge.send</string>
      <key>CFBundleTypeRole</key><string>Viewer</string>
      <key>CFBundleURLSchemes</key>
      <array><string>syncbridge-send</string></array>
    </dict>
  </array>
</dict>
</plist>
PLIST

# The version comes from the VERSION file at the top of the repository, the same one the phone
# app and the engine have, so the app says what its release is called.
version=$(tr -d '[:space:]' < "$root/../VERSION")
case "$version" in
    '' | *[!0-9.]*) echo "VERSION doesn't hold a version: '$version'" >&2; exit 1 ;;
esac
sed -i '' "s/__VERSION__/$version/g" "$app/Contents/Info.plist"

# "SyncBridge" in the Share menu is a small program of its own inside the app, an extension.
share="$app/Contents/PlugIns/SyncBridgeShare.appex"
mkdir -p "$share/Contents/MacOS" "$share/Contents/Resources"
xcrun --sdk macosx swiftc -O -parse-as-library -application-extension \
    -module-name SyncBridgeShare -target "$(uname -m)-apple-macos13.0" \
    "$here/share-extension/Share.swift" -o "$share/Contents/MacOS/syncbridge-share.new" \
    -Xlinker -e -Xlinker _NSExtensionMain
mv "$share/Contents/MacOS/syncbridge-share.new" "$share/Contents/MacOS/syncbridge-share"
cp "$here/share-extension/Info.plist" "$share/Contents/"
sed -i '' "s/__VERSION__/$version/g" "$share/Contents/Info.plist"
cp "$here/assets/syncbridge.icns" "$share/Contents/Resources/"

# macOS only runs an extension that's signed and shut in a sandbox. No certificate is needed on
# the computer it was built on. The app is signed last, which seals everything inside it.
codesign --force --sign - --entitlements "$here/share-extension/sandbox.entitlements" "$share"
codesign --force --sign - "$app"

touch "$app"
# A build that's made to be handed on, as for a release, isn't this Mac's own app. With
# SYNCBRIDGE_FOR_RELEASE set, macOS isn't told about it.
if [ -n "${SYNCBRIDGE_FOR_RELEASE:-}" ]; then
    echo "Built $app, and left macOS as it was"
    exit 0
fi
# Tells macOS about the app again, so that "Open With", "Send to phone" and the Share menu know
# it's there. The Share menu only shows it once it's switched on, see design/desktop/BUILD.md.
/System/Library/Frameworks/CoreServices.framework/Frameworks/LaunchServices.framework/Support/lsregister -f "$app" || true
/System/Library/CoreServices/pbs -update || true
pluginkit -a "$share" || true
echo "Built $app"
