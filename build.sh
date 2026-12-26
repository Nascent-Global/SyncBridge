#!/bin/bash
# Builds SyncBridge and puts the results in output/.
# Run it with no arguments for a menu, or see ./build.sh --help.
#
# The desktop app and the command line tool are built for the computer this runs on: macOS,
# Linux, or Windows (in Git Bash). The Android app can be built on any of them.
# Works with the old bash that comes with macOS.
set -u

root=$(cd "$(dirname "$0")" && pwd)
output="$root/output"

case "$(uname -s)" in
    Darwin) os=mac os_name=macOS ;;
    Linux) os=linux os_name=Linux ;;
    MINGW* | MSYS* | CYGWIN*) os=windows os_name=Windows ;;
    *) os=other os_name=$(uname -s) ;;
esac
# What Windows adds to the name of a program.
exe=''
[ "$os" = windows ] && exe=.exe

# ---- What can be built ------------------------------------------------------
# To add something: add it to these four lists, then write a build_<key> function.

keys=(desktop cli android)
names=("Desktop app" "Command line tool" "Android app")
notes=("The SyncBridge window, for $os_name" "syncbridge-cli, for $os_name" "An APK to install on a phone")
picked=(1 0 0) # What the menu starts with
mode=debug

build_desktop() {
    check_desktop || return
    local assets="$root/rust/crates/desktop/assets/linux" folder
    case "$os" in
        mac)
            "$root/rust/crates/desktop/bundle-mac.sh" ${flag:+"$flag"} &&
                place "$root/rust/target/SyncBridge.app" SyncBridge.app
            ;;
        linux)
            folder=desktop-linux
            cargo build --manifest-path "$root/rust/Cargo.toml" -p syncbridge-desktop ${flag:+"$flag"} || return
            fresh "$folder" && mkdir -p "$output/$folder/icons" || return
            cp "$root/rust/target/$mode/syncbridge-desktop" "$assets/com.nascent.syncbridge.desktop" \
                "$assets/install.sh" "$output/$folder/" && cp "$assets"/*.png "$output/$folder/icons/" &&
                chmod +x "$output/$folder/install.sh" && made "$folder"
            ;;
        windows)
            echo "${dim}SyncBridge hasn't been made to work on Windows yet, so expect this to stop in syncbridge-core.${reset}"
            folder=desktop-windows
            cargo build --manifest-path "$root/rust/Cargo.toml" -p syncbridge-desktop ${flag:+"$flag"} || return
            fresh "$folder" || return
            cp "$root/rust/target/$mode/syncbridge-desktop.exe" "$output/$folder/SyncBridge.exe" && made "$folder"
            ;;
        *)
            echo "${red}There's no desktop app for $os_name.${reset}" >&2
            return 1
            ;;
    esac
}

build_cli() {
    check_cli || return
    cargo build --manifest-path "$root/rust/Cargo.toml" -p syncbridge-cli ${flag:+"$flag"} &&
        place "$root/rust/target/$mode/syncbridge-cli$exe" "syncbridge-cli$exe"
}

build_android() {
    local task=assembleDebug apk="app-debug.apk" name="SyncBridge-debug.apk"
    if [ "$mode" = release ]; then
        task=assembleRelease apk="app-release.apk" name="SyncBridge-release.apk"
        # The key is in android/signing/, which isn't in git. Without it nothing signs the app,
        # and phones will refuse to install it.
        if [ ! -f "$root/android/signing/keystore.properties" ]; then
            apk="app-release-unsigned.apk" name="SyncBridge-release-unsigned.apk"
        fi
    fi
    check_android || return
    # The engine first: the part written in Rust, and its Kotlin half. Neither is in the
    # repository, so a fresh copy has nothing to build the app from without this.
    "$root/rust/crates/mobile/build-android.sh" || return
    (cd "$root/android" && ./gradlew ":app:$task" --console=plain) &&
        place "$root/android/app/build/outputs/apk/$mode/$apk" "$name"
}

# ---- What each one needs ----------------------------------------------------
# Each check says everything that's missing at once, and how to get it.

missing=()
need() { missing+=("$1"); }
has() { command -v "$1" >/dev/null 2>&1; }

# Prints what's missing, if anything. Returns 1 if something is.
report() {
    [ ${#missing[@]} -eq 0 ] && return 0
    echo "${red}${bold}$1 can't be built yet.${reset} Missing:" >&2
    local item
    for item in "${missing[@]}"; do echo "  - $item" >&2; done
    missing=()
    return 1
}

need_rust() {
    has cargo || need "Rust: install it from https://rustup.rs"
}

check_desktop() {
    need_rust
    if [ "$os" = mac ] && ! xcrun --find swiftc >/dev/null 2>&1; then
        need "Xcode, for the part that puts SyncBridge in the Share menu: install it from the App Store, then run: xcodebuild -downloadComponent MetalToolchain"
    fi
    report "The desktop app"
}

check_cli() {
    need_rust
    report "The command line tool"
}

check_android() {
    local targets ndk=''
    need_rust
    has cargo-ndk || need "cargo-ndk: cargo install cargo-ndk"
    targets=$(rustup target list --installed 2>/dev/null)
    if [[ "$targets" != *aarch64-linux-android* || "$targets" != *x86_64-linux-android* ]]; then
        need "Rust for Android: rustup target add aarch64-linux-android x86_64-linux-android"
    fi
    if find_android_sdk; then
        [ -d "$ANDROID_HOME/ndk" ] && ndk=$(find "$ANDROID_HOME/ndk" -mindepth 1 -maxdepth 1 | head -1)
        [ -n "${ANDROID_NDK_HOME:-}$ndk" ] ||
            need "The Android NDK: in Android Studio, Settings > Android SDK > SDK Tools > NDK (Side by side)"
    else
        need "The Android SDK: install Android Studio from https://developer.android.com/studio, or set ANDROID_HOME"
    fi
    use_android_studio_java
    has java || [ -n "${JAVA_HOME:-}" ] || need "Java 17 or newer: Android Studio brings one, or install a JDK"
    report "The Android app"
}

# ---- Helpers ----------------------------------------------------------------

# Gradle needs Java. Android Studio brings its own if there's no other.
use_android_studio_java() {
    local bundled
    [ -z "${JAVA_HOME:-}" ] || return 0
    java -version >/dev/null 2>&1 && return 0
    for bundled in "/Applications/Android Studio.app/Contents/jbr/Contents/Home" \
        "$HOME/android-studio/jbr" /opt/android-studio/jbr /snap/android-studio/current/jbr \
        "${PROGRAMFILES:-}/Android/Android Studio/jbr"; do
        if [ -d "$bundled" ]; then
            export JAVA_HOME="$bundled"
            return 0
        fi
    done
}

# Sets ANDROID_HOME to where the Android SDK is, for Gradle and for the engine's build.
# Android Studio puts it in a different place on each system.
find_android_sdk() {
    local folder
    for folder in "${ANDROID_HOME:-}" "${ANDROID_SDK_ROOT:-}" "$HOME/Library/Android/sdk" \
        "$HOME/Android/Sdk" "${LOCALAPPDATA:-}/Android/Sdk"; do
        if [ -n "$folder" ] && [ -d "$folder" ]; then
            export ANDROID_HOME="$folder"
            return 0
        fi
    done
    return 1
}

# An empty folder in output/, in place of the one from last time.
fresh() {
    mkdir -p "$output" && rm -rf "${output:?}/${1:?}" && mkdir -p "$output/$1"
}

# Copies a result into output/, replacing the one from last time.
place() {
    mkdir -p "$output" && rm -rf "${output:?}/$2" && cp -R "$1" "$output/$2" && made "$2"
}

results=()
made() { results+=("$1"); }

if [ -t 1 ] && [ -z "${NO_COLOR:-}" ]; then
    bold=$'\e[1m' dim=$'\e[2m' violet=$'\e[38;5;141m' green=$'\e[32m' red=$'\e[31m' reset=$'\e[0m'
else
    bold='' dim='' violet='' green='' red='' reset=''
fi

usage() {
    cat <<HELP
Builds SyncBridge into output/.

  ./build.sh                     Choose from a menu
  ./build.sh desktop android     Build these, without the menu
  ./build.sh all --release       Build everything, optimised
  ./build.sh all --check         Only say what's missing to build them

What to build:  ${keys[*]} all
Options:        --release      Optimised. Slower to build
                --check        Build nothing, only look for what's needed
                -h, --help     Show this

The desktop app and the command line tool are built for this computer ($os_name).
On Windows, run this in Git Bash. The Android app can be built on any of them.
HELP
}

# ---- Menu -------------------------------------------------------------------

message=''
row=0
# Two more rows after the things to build: the build type, and Build itself.
mode_row=${#keys[@]}
build_row=$((mode_row + 1))

line() { printf '%s\e[K\n' "$1"; }

draw() {
    local i box pointer label
    line ""
    line "  ${bold}${violet}SyncBridge${reset}${bold} build${reset}"
    line ""
    for ((i = 0; i < ${#keys[@]}; i++)); do
        box="${dim}[ ]${reset}"
        [ "${picked[i]}" = 1 ] && box="${violet}[x]${reset}"
        pointer="  " label="${names[i]}"
        [ "$row" = "$i" ] && pointer="${violet}> ${reset}"
        label=$(printf '%-20s' "$label")
        [ "$row" = "$i" ] && label="${bold}${label}${reset}"
        line "  $pointer$box $label ${dim}${notes[i]}${reset}"
    done
    line ""
    pointer="  "
    [ "$row" = "$mode_row" ] && pointer="${violet}> ${reset}"
    if [ "$mode" = debug ]; then
        line "  ${pointer}Type:  ${violet}(x)${reset} ${bold}Debug${reset}   ${dim}( ) Release${reset}   ${dim}Quick to build${reset}"
    else
        line "  ${pointer}Type:  ${dim}( ) Debug${reset}   ${violet}(x)${reset} ${bold}Release${reset}   ${dim}Optimised, slower to build${reset}"
    fi
    line ""
    if [ "$row" = "$build_row" ]; then
        line "  ${violet}> ${bold}Build${reset}"
    else
        line "    Build"
    fi
    line ""
    line "  ${message:-${dim}Up/down: move   Space: choose   A: all   Enter: build   Q: quit${reset}}"
}

switch_mode() { [ "$mode" = debug ] && mode=release || mode=debug; }

toggle() {
    if [ "$row" -lt "$mode_row" ]; then
        picked[row]=$((1 - picked[row]))
    elif [ "$row" = "$mode_row" ]; then
        switch_mode
    fi
}

pick_all() {
    local i
    for ((i = 0; i < ${#keys[@]}; i++)); do picked[i]=$1; done
}

toggle_all() {
    if [[ " ${picked[*]} " == *" 0 "* ]]; then pick_all 1; else pick_all 0; fi
}

# Sets $key to: up, down, left, right, enter, space, escape, or the letter.
read_key() {
    local rest=''
    key=''
    # Input closed.
    IFS= read -rsn1 key || { key=q; return; }
    case "$key" in
        '') key=enter ;;
        ' ') key=space ;;
        $'\e')
            # Arrow keys arrive as Escape and two more characters.
            IFS= read -rsn2 -t 1 rest
            case "$rest" in
                '[A' | 'OA') key=up ;;
                '[B' | 'OB') key=down ;;
                '[C' | 'OC') key=right ;;
                '[D' | 'OD') key=left ;;
                '') key=escape ;;
                *) key=other ;;
            esac
            ;;
    esac
}

# Returns 1 if the person quit.
menu() {
    local rows=$((build_row + 1)) height=$((${#keys[@]} + 9)) key
    printf '\e[?25l'
    trap 'printf "\e[?25h"' EXIT
    trap 'printf "\e[?25h\n"; exit 130' INT TERM
    draw
    while true; do
        read_key
        message=''
        case "$key" in
            up | k) row=$(((row + rows - 1) % rows)) ;;
            down | j) row=$(((row + 1) % rows)) ;;
            left | right) [ "$row" = "$mode_row" ] && switch_mode ;;
            space)
                if [ "$row" = "$build_row" ]; then key=enter; else toggle; fi
                ;;
            a | A) toggle_all ;;
            q | Q | escape)
                printf '\e[?25h'
                return 1
                ;;
        esac
        if [ "$key" = enter ]; then
            if [[ " ${picked[*]} " == *" 1 "* ]]; then
                printf '\e[?25h'
                return 0
            fi
            message="${red}Choose at least one thing to build${reset}"
        fi
        printf '\e[%dA' "$height"
        draw
    done
}

# ---- Start ------------------------------------------------------------------

only_check=0
if [ $# -gt 0 ]; then
    pick_all 0
    for argument in "$@"; do
        known=0
        case "$argument" in
            -h | --help) usage; exit 0 ;;
            --release) mode=release known=1 ;;
            --check) only_check=1 known=1 ;;
            all)
                pick_all 1
                known=1
                ;;
        esac
        for ((i = 0; i < ${#keys[@]}; i++)); do
            [ "${keys[i]}" = "$argument" ] && picked[i]=1 known=1
        done
        if [ "$known" = 0 ]; then
            echo "Don't know how to build \"$argument\"." >&2
            usage >&2
            exit 2
        fi
    done
    # Only options were given.
    [[ " ${picked[*]} " == *" 1 "* ]] || { usage >&2; exit 2; }
elif [ -t 0 ] && [ -t 1 ]; then
    menu || exit 0
else
    usage >&2
    exit 2
fi

if [ "$only_check" = 1 ]; then
    ready=0
    for ((i = 0; i < ${#keys[@]}; i++)); do
        [ "${picked[i]}" = 1 ] || continue
        if "check_${keys[i]}"; then
            echo "${green}Ready:${reset} ${names[i]}"
        else
            ready=1
        fi
    done
    exit "$ready"
fi

flag='' # For cargo
[ "$mode" = release ] && flag=--release

failed=()
SECONDS=0
for ((i = 0; i < ${#keys[@]}; i++)); do
    [ "${picked[i]}" = 1 ] || continue
    printf '\n%s\n\n' "${bold}${violet}${names[i]}${reset} ${dim}($mode)${reset}"
    "build_${keys[i]}" || failed+=("${names[i]}")
done

printf '\n'
if [ ${#results[@]} -gt 0 ]; then
    echo "${green}${bold}Built${reset} ${dim}in ${SECONDS}s${reset}"
    for result in "${results[@]}"; do
        printf '  %-40s %s\n' "output/$result" "${dim}$(du -sh "$output/$result" | cut -f1)${reset}"
    done
fi
if [ ${#failed[@]} -gt 0 ]; then
    echo "${red}${bold}Failed${reset}"
    for name in "${failed[@]}"; do echo "  $name"; done
    exit 1
fi
