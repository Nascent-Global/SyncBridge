{
  description = "SyncBridge desktop app and development environment";

  inputs.nixpkgs.url = "github:NixOS/nixpkgs/nixos-unstable";

  outputs = { nixpkgs, ... }:
    let
      systems = [ "x86_64-linux" "aarch64-linux" "x86_64-darwin" "aarch64-darwin" ];
      forAllSystems = f: nixpkgs.lib.genAttrs systems (system: f (import nixpkgs {
        inherit system;
        config = {
          android_sdk.accept_license = true;
          allowUnfree = true;
        };
      }));
    in {
      packages.x86_64-linux.default = (import nixpkgs {
        system = "x86_64-linux";
      }).callPackage ./nix/package.nix { };

      devShells = forAllSystems (pkgs:
        let
          android = pkgs.androidenv.composeAndroidPackages {
            platformVersions = [ "37" ];
            buildToolsVersions = [ "36.0.0" ];
            includeNDK = true;
          };
          androidSdk = "${android.androidsdk}/libexec/android-sdk";
          linuxLibraries = with pkgs; [
            fontconfig freetype libxkbcommon wayland libGL vulkan-loader
            libx11 libxcb libxcursor libxi libxrandr
          ];
        in {
          default = pkgs.mkShell {
            packages = with pkgs; [
              rustup cargo-ndk cmake pkg-config jdk25
            ] ++ lib.optionals stdenv.hostPlatform.isLinux linuxLibraries;

            # GPUI loads graphics and window system libraries at runtime.
            LD_LIBRARY_PATH = pkgs.lib.optionalString pkgs.stdenv.hostPlatform.isLinux
              (pkgs.lib.makeLibraryPath linuxLibraries);
            JAVA_HOME = "${pkgs.jdk25}";
            ANDROID_HOME = androidSdk;
            ANDROID_SDK_ROOT = androidSdk;

            shellHook = ''
              export PATH="$ANDROID_HOME/platform-tools:$PATH"
            '';
          };
        });
    };
}
