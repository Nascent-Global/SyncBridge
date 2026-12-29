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
in
stdenv.mkDerivation {
  pname = "syncbridge";
  inherit version;

  src = fetchurl {
    url = "https://github.com/Nascent-Global/Syncbridge/releases/download/v${version}/SyncBridge-linux-x86_64.tar.gz";
    sha256 = "ab62352aef2867004f6d5a2621cac37f25940dd64862d98c6fd90d1e4c48d14c";
  };

  nativeBuildInputs = [ autoPatchelfHook makeWrapper ];
  buildInputs = libraries;

  installPhase = ''
    runHook preInstall
    install -Dm755 syncbridge-desktop "$out/bin/syncbridge-desktop"
    install -Dm644 com.nascent.syncbridge.desktop "$out/share/applications/com.nascent.syncbridge.desktop"
    for icon in icons/*.png; do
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
