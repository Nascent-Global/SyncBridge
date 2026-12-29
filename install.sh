#!/bin/sh
# Installs SyncBridge on a Mac or a Linux computer from a release on GitHub. Nothing is built
# here: it fetches the program that was built for the release, checks it against the release's
# list of checksums, and puts it in place. Running it again updates what's there.
#
#   curl -fsSL https://raw.githubusercontent.com/Nascent-Global/Syncbridge/main/install.sh | sh
#
# What can be set before it:
#   SYNCBRIDGE_VERSION=v0.2.0   Take this release. Without it: the newest one, also if it's
#                               marked as a pre-release.
#   SYNCBRIDGE_STABLE=1         Only take the one GitHub calls the latest, which is never a
#                               pre-release.
#
# It needs no sudo and never asks for a password. On a Mac the app goes to /Applications, or to
# ~/Applications if that can't be written. On Linux the program goes to ~/.local/bin and is
# added to the app menu.
#
# A release's download for Linux is the program itself. Its menu entry, its icons and the small
# script that puts them in place aren't in the release: they're fetched from the repository as
# it was at the release's tag, over the same connection this script itself came by. Releases up
# to v0.4.0 had all of that in one archive, and those still install.
#
# While the repository is private, nothing can be fetched without signing in. If the GitHub
# command line tool `gh` is installed and signed in, this uses it and that works too.
set -eu

repo="Nascent-Global/Syncbridge"
api="https://api.github.com/repos/$repo"
web="https://github.com/$repo"

say() { printf '%s\n' "$*"; }
stop() {
    printf 'SyncBridge was not installed: %s\n' "$*" >&2
    exit 1
}
has() { command -v "$1" >/dev/null 2>&1; }

# ---- Which download fits this computer --------------------------------------

# Prints the name of the release's file for a system and a kind of processor, or nothing if
# there is none. Kept apart so that it can be tried without a network.
file_for() {
    case "$1/$2" in
        Darwin/arm64) echo "SyncBridge-mac-arm64.zip" ;;
        Linux/x86_64 | Linux/amd64) echo "SyncBridge-linux-x86_64" ;;
        *) echo "" ;;
    esac
}

# What the same download was called in releases up to v0.4.0, where it was an archive, or
# nothing if it always had the one name.
older_file_for() {
    case "$1" in
        SyncBridge-linux-x86_64) echo "SyncBridge-linux-x86_64.tar.gz" ;;
        *) echo "" ;;
    esac
}

# Which of the two this release has, going by its list of checksums: the name of today if it's
# there, else the older one, else nothing.
file_in_list() {
    if [ -n "$(expected_sha256 "$1")" ]; then
        echo "$1"
    elif [ -n "$2" ] && [ -n "$(expected_sha256 "$2")" ]; then
        echo "$2"
    fi
}

# Why there's nothing for this computer, in words a person can act on.
why_not() {
    case "$1/$2" in
        Darwin/x86_64) echo "there is no build for a Mac with an Intel processor yet, only for Apple silicon" ;;
        Linux/aarch64 | Linux/arm64) echo "there is no build for Linux on an ARM processor yet, only for Intel and AMD" ;;
        Darwin/* | Linux/*) echo "there is no build for this kind of processor ($2)" ;;
        *) echo "this script installs on a Mac or on Linux. For Windows and Android, take the file from $web/releases" ;;
    esac
}

# ---- Which release ----------------------------------------------------------

# Reads the first "tag_name" out of what GitHub answers, which lists the newest release first.
# The answer can come on one long line, so it's cut at every comma and brace first: otherwise
# the last tag on the line would be found, which is the oldest. A tag is letters, digits, dots,
# dashes and underscores; anything else is not taken, because it goes into addresses and file
# names.
tag_in() {
    tr ',{' '\n\n' |
        sed -n 's/^[[:space:]]*"tag_name"[[:space:]]*:[[:space:]]*"\([A-Za-z0-9._-]*\)".*/\1/p' |
        head -n 1
}

is_tag() {
    case "$1" in
        '' | *[!A-Za-z0-9._-]*) return 1 ;;
        *) return 0 ;;
    esac
}

newest_tag() {
    if [ -n "${SYNCBRIDGE_VERSION:-}" ]; then
        echo "$SYNCBRIDGE_VERSION"
    elif [ "$use_gh" = yes ]; then
        if [ -n "${SYNCBRIDGE_STABLE:-}" ]; then
            gh api "repos/$repo/releases/latest" 2>/dev/null | tag_in
        else
            gh api "repos/$repo/releases?per_page=1" 2>/dev/null | tag_in
        fi
    elif [ -n "${SYNCBRIDGE_STABLE:-}" ]; then
        curl -fsSL "$api/releases/latest" 2>/dev/null | tag_in
    else
        # The list has the newest first, pre-releases included.
        curl -fsSL "$api/releases?per_page=1" 2>/dev/null | tag_in
    fi
}

# Fetches one file of the release into the folder that's being worked in.
fetch() {
    if [ "$use_gh" = yes ]; then
        gh release download "$tag" --repo "$repo" --pattern "$1" --dir "$work" >/dev/null
    else
        curl -fsSL --proto '=https' --tlsv1.2 -o "$work/$1" "$web/releases/download/$tag/$1"
    fi
}

# Fetches one file of the repository as it was at the release's tag: `$1` is where it is in
# the repository, `$2` where it goes. The tag was checked to be plain letters, digits, dots,
# dashes and underscores before it's put into an address.
fetch_from_repository() {
    # There are ten of these, one after the other, so one that fails is tried once more.
    once_from_repository "$1" "$2" || once_from_repository "$1" "$2"
}

once_from_repository() {
    if [ "$use_gh" = yes ]; then
        gh api -H "Accept: application/vnd.github.raw" "repos/$repo/contents/$1?ref=$tag" > "$2" 2>/dev/null
    else
        curl -fsSL --proto '=https' --tlsv1.2 -o "$2" "https://raw.githubusercontent.com/$repo/$tag/$1"
    fi
}

# ---- Checking what arrived --------------------------------------------------

sha256_of() {
    if has sha256sum; then
        sha256sum "$1" | cut -d ' ' -f 1
    else
        shasum -a 256 "$1" | cut -d ' ' -f 1
    fi
}

# The line for this file in the release's list, which has a checksum, two spaces and a name.
expected_sha256() {
    awk -v name="$1" '$2 == name { print $1 }' "$work/SHA256SUMS" | head -n 1
}

# ---- Putting it in place ----------------------------------------------------

install_on_mac() {
    has unzip || stop "this Mac has no unzip"
    unzip -q "$work/$file" -d "$work/unpacked"
    [ -d "$work/unpacked/SyncBridge.app" ] || stop "the download has no SyncBridge.app in it"

    place="/Applications"
    if [ ! -w "$place" ]; then
        place="$HOME/Applications"
        mkdir -p "$place"
    fi
    app="$place/SyncBridge.app"

    # A running copy keeps using the old program until it's closed, and two copies at once
    # confuse sharing from the Finder. So it's asked to quit first, the way its menu does.
    was_open=no
    if pgrep -f "SyncBridge.app/Contents/MacOS/syncbridge-desktop" >/dev/null 2>&1; then
        was_open=yes
        say "Closing SyncBridge to replace it…"
        osascript -e 'tell application id "com.nascent.syncbridge" to quit' >/dev/null 2>&1 || true
        waited=0
        while pgrep -f "SyncBridge.app/Contents/MacOS/syncbridge-desktop" >/dev/null 2>&1; do
            waited=$((waited + 1))
            [ "$waited" -gt 20 ] && stop "SyncBridge is still open. Quit it from its icon in the menu bar and run this again"
            sleep 0.5
        done
    fi

    # The old app is moved aside first and only removed once the new one is in place, so a
    # failure halfway leaves the old one where it was.
    old="$work/old.app"
    if [ -e "$app" ]; then
        mv "$app" "$old" || stop "couldn't replace $app"
    fi
    if ! mv "$work/unpacked/SyncBridge.app" "$app"; then
        [ -e "$old" ] && mv "$old" "$app"
        stop "couldn't put SyncBridge into $place"
    fi

    say "SyncBridge $tag is in $place."
    if [ "$was_open" = yes ]; then
        open "$app" >/dev/null 2>&1 || true
        say "It's open again. If the phone can't move the pointer any more, allow SyncBridge once more under Privacy & Security, Accessibility: to macOS every new version is a new app."
    else
        say "Open it from Applications, or with: open \"$app\""
    fi
}

# The folder that the script for Linux works from: the program, the menu entry, the icons and
# the script itself. Up to v0.4.0 the download was that folder as an archive. Since then the
# download is the program, and the rest comes from the repository as it was at the tag.
unpack_for_linux() {
    folder="$work/SyncBridge-linux-x86_64-folder"
    case "$file" in
        *.tar.gz)
            has tar || stop "this computer has no tar"
            tar -xzf "$work/$file" -C "$work"
            folder="$work/SyncBridge-linux-x86_64"
            ;;
        *)
            parts="rust/crates/desktop/assets/linux"
            mkdir -p "$folder/icons"
            cp "$work/$file" "$folder/syncbridge-desktop"
            for part in install.sh com.nascent.syncbridge.desktop; do
                fetch_from_repository "$parts/$part" "$folder/$part" ||
                    stop "couldn't fetch SyncBridge's entry for the app menu. Nothing was changed"
            done
            for size in 16 24 32 48 64 128 256 512; do
                fetch_from_repository "$parts/$size.png" "$folder/icons/$size.png" &&
                    [ -s "$folder/icons/$size.png" ] ||
                    stop "couldn't fetch SyncBridge's icons. Nothing was changed"
            done
            ;;
    esac
}

install_on_linux() {
    unpack_for_linux
    [ -s "$folder/install.sh" ] && [ -s "$folder/syncbridge-desktop" ] &&
        [ -s "$folder/com.nascent.syncbridge.desktop" ] ||
        stop "the download doesn't have what was expected in it"
    # The program into ~/.local/bin, its entry into the app menu.
    sh "$folder/install.sh"
    say "That was SyncBridge $tag. Running this again later updates it."
}

# ---- From here on it does things --------------------------------------------

main() {
    system=$(uname -s)
    machine=$(uname -m)
    file=$(file_for "$system" "$machine")
    [ -n "$file" ] || stop "$(why_not "$system" "$machine")"

    # With the GitHub tool signed in, a private repository works too.
    use_gh=no
    if has gh && gh auth status >/dev/null 2>&1; then
        use_gh=yes
    elif ! has curl; then
        stop "this needs curl"
    fi

    tag=$(newest_tag)
    if ! is_tag "$tag"; then
        if [ -n "${SYNCBRIDGE_STABLE:-}" ]; then
            stop "no release is marked as the latest yet. Leave SYNCBRIDGE_STABLE out to take the newest pre-release"
        fi
        stop "couldn't find a release at $web/releases. If the repository is private, install the GitHub tool and sign in with: gh auth login"
    fi

    work=$(mktemp -d "${TMPDIR:-/tmp}/syncbridge-install.XXXXXX")
    trap 'rm -rf "$work"' EXIT INT TERM

    say "Fetching SyncBridge $tag for this computer…"
    fetch "SHA256SUMS" || stop "release $tag has no list of checksums, so the download can't be checked"
    # An older release has the same download under an older name.
    listed=$(file_in_list "$file" "$(older_file_for "$file")")
    [ -n "$listed" ] || stop "the list of checksums doesn't name $file"
    file=$listed
    fetch "$file" || stop "couldn't fetch $file from release $tag"

    wanted=$(expected_sha256 "$file")
    got=$(sha256_of "$work/$file")
    [ -n "$wanted" ] || stop "the list of checksums doesn't name $file"
    [ "$wanted" = "$got" ] || stop "$file isn't what the release says it is (its checksum differs). Nothing was changed"

    case "$system" in
        Darwin) install_on_mac ;;
        Linux) install_on_linux ;;
    esac
}

# Running `sh install.sh --try` only loads the parts above, for the script that tests them.
[ "${1:-}" = "--try" ] || main
