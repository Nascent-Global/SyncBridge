#!/bin/sh
# Builds rust/target/SyncBridge.app. Pass --release for an optimised build.
set -eu
here=$(cd "$(dirname "$0")" && pwd)
root=$(cd "$here/../.." && pwd)
profile=debug
[ "${1:-}" = "--release" ] && profile=release

cargo build --manifest-path "$root/Cargo.toml" -p syncbridge-desktop "$@"

app="$root/target/SyncBridge.app"
mkdir -p "$app/Contents/MacOS" "$app/Contents/Resources"
cp "$root/target/$profile/syncbridge-desktop" "$app/Contents/MacOS/"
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
  <key>CFBundleShortVersionString</key><string>0.1.0</string>
  <key>CFBundleVersion</key><string>1</string>
  <key>NSHighResolutionCapable</key><true/>
  <key>NSLocalNetworkUsageDescription</key><string>SyncBridge looks for your phone on this network, and sends files to it.</string>
</dict>
</plist>
PLIST
touch "$app"
echo "Built $app"
