{ lib, stdenv, fetchurl, autoPatchelfHook, makeWrapper
, fontconfig, freetype, libxkbcommon, wayland, libGL, vulkan-loader
, libx11, libxcb, libxcursor, libxi, libxrandr, dbus, openssl, alsa-lib
}:

let
  version = lib.removeSuffix "\n" (builtins.readFile ../VERSION);
  libraries = [
    fontconfig freetype libxkbcommon wayland libGL vulkan-loader
    libx11 libxcb libxcursor libxi libxrandr dbus openssl alsa-lib
    stdenv.cc.cc.lib
  ];
  # The release's download is the program itself. Its menu entry and icons are in this
  # repository, beside the desktop app.
  assets = ../rust/crates/desktop/assets/linux;
in
stdenv.mkDerivation {
  pname = "syncbridge";
  inherit version;

  src = fetchurl {
    url = "https://github.com/Nascent-Global/Syncbridge/releases/download/v${version}/SyncBridge-linux-x86_64";
    sha256 = "0000000000000000000000000000000000000000000000000000000000000000";
  };
  dontUnpack = true;

  nativeBuildInputs = [ autoPatchelfHook makeWrapper ];
  buildInputs = libraries;

  installPhase = ''
    runHook preInstall
    install -Dm755 "$src" "$out/bin/syncbridge-desktop"
    install -Dm644 ${assets}/com.nascent.syncbridge.desktop "$out/share/applications/com.nascent.syncbridge.desktop"
    for icon in ${assets}/*.png; do
      size="$(basename "$icon" .png)"
      install -Dm644 "$icon" "$out/share/icons/hicolor/''${size}x''${size}/apps/com.nascent.syncbridge.png"
    done
    wrapProgram "$out/bin/syncbridge-desktop" \
      --prefix LD_LIBRARY_PATH : "${lib.makeLibraryPath libraries}"
    runHook postInstall
  '';

  meta = {
    description = "Connect an Android phone and a desktop on the local network";
    homepage = "https://github.com/Nascent-Global/Syncbridge";
    license = lib.licenses.mit;
    platforms = [ "x86_64-linux" ];
    mainProgram = "syncbridge-desktop";
  };
}
