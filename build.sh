#!/bin/bash
# Builds SyncBridge and puts the results in output/.
# Run it with no arguments for a menu, or see ./build.sh --help.
# Works with the old bash that comes with macOS.
set -u

root=$(cd "$(dirname "$0")" && pwd)
output="$root/output"

# ---- What can be built ------------------------------------------------------
# To add something: add it to these four lists, then write a build_<key> function.

keys=(desktop cli android)
names=("Desktop app" "Command line tool" "Android app")
notes=("The SyncBridge window" "syncbridge-cli" "An APK to install on a phone")
picked=(1 0 0) # What the menu starts with
mode=debug

build_desktop() {
    if [ "$(uname)" = Darwin ]; then
        "$root/rust/crates/desktop/bundle-mac.sh" ${flag:+"$flag"} &&
            place "$root/rust/target/SyncBridge.app" SyncBridge.app
    else
        local assets="$root/rust/crates/desktop/assets/linux"
        cargo build --manifest-path "$root/rust/Cargo.toml" -p syncbridge-desktop ${flag:+"$flag"} || return
        rm -rf "$output/desktop-linux" && mkdir -p "$output/desktop-linux/icons" || return
        cp "$root/rust/target/$mode/syncbridge-desktop" "$assets/com.nascent.syncbridge.desktop" \
            "$output/desktop-linux/" && cp "$assets"/*.png "$output/desktop-linux/icons/" &&
            made desktop-linux
    fi
}

build_cli() {
    cargo build --manifest-path "$root/rust/Cargo.toml" -p syncbridge-cli ${flag:+"$flag"} &&
        place "$root/rust/target/$mode/syncbridge-cli" syncbridge-cli
}

build_android() {
    local task=assembleDebug apk="app-debug.apk" name="SyncBridge-debug.apk"
    if [ "$mode" = release ]; then
        # Nothing signs it yet, so phones will refuse to install it.
        task=assembleRelease apk="app-release-unsigned.apk" name="SyncBridge-release-unsigned.apk"
    fi
    use_android_studio_java
    (cd "$root/android" && ./gradlew ":app:$task" --console=plain) &&
        place "$root/android/app/build/outputs/apk/$mode/$apk" "$name"
}

# ---- Helpers ----------------------------------------------------------------

# Gradle needs Java. Android Studio brings its own if there's no other.
use_android_studio_java() {
    local bundled="/Applications/Android Studio.app/Contents/jbr/Contents/Home"
    if [ -z "${JAVA_HOME:-}" ] && ! java -version >/dev/null 2>&1 && [ -d "$bundled" ]; then
        export JAVA_HOME="$bundled"
    fi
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

What to build:  ${keys[*]} all
Options:        --release      Optimised. Slower to build
                -h, --help     Show this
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

if [ $# -gt 0 ]; then
    pick_all 0
    for argument in "$@"; do
        known=0
        case "$argument" in
            -h | --help) usage; exit 0 ;;
            --release) mode=release known=1 ;;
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
