#!/bin/sh
# Installs one AWF808 client for this user on macOS or Linux. It needs no
# administrator. On Windows run it inside WSL 2.
set -eu
umask 077

client=awf-runtime
version=@VERSION@
base=${AWF_DOWNLOADS:-https://app.awf808.com/download}
# SHA-256 of every package of this release, written when it was built.
digests='
@DIGESTS@
'

fail() { printf 'install: %s\n' "$*" >&2; exit 1; }

digest() {
    if command -v sha256sum >/dev/null; then sum=$(sha256sum < "$1"); else sum=$(shasum -a 256 < "$1"); fi ||
        fail "Cannot read $1"
    printf '%s\n' "${sum%% *}"
}

usage='Usage: sh install.sh [--from DIR] [--uninstall]
  --from DIR    Use a package that is already on this computer
  --uninstall   Remove the program. Registration, sign-in and work stay
Set AWF_BIN_DIR for another place than ~/.local/bin.'

main() {
    source=
    uninstall=no
    while [ "$#" -gt 0 ]; do
        case $1 in
            --from) [ -n "${2:-}" ] || fail "$usage"; source=$2; shift ;;
            --uninstall) uninstall=yes ;;
            --help|-h) printf '%s\n' "$usage"; return ;;
            *) fail "$usage" ;;
        esac
        shift
    done
    case $client in
        awf-cli) name=awf ;;
        awf-runtime) name=awf-runtime ;;
        *) fail "This copy of the installer is incomplete" ;;
    esac
    bin=${AWF_BIN_DIR:-"$HOME/.local/bin"}
    share=${AWF_SHARE_DIR:-"$HOME/.local/share/awf808"}
    case $bin in /*) ;; *) fail "Use an absolute path for AWF_BIN_DIR" ;; esac
    case $share in /*) ;; *) fail "Use an absolute path for AWF_SHARE_DIR" ;; esac
    target=$bin/$name
    notes=$share/$client
    receipt=$notes/receipt
    [ ! -L "$target" ] || fail "$target is a link. Remove it or set another AWF_BIN_DIR"
    previous=
    if [ -e "$target" ] || [ -e "$receipt" ]; then
        if [ ! -f "$target" ] || [ ! -f "$receipt" ]; then
            fail "$target was not installed by this program. Move it away or set another AWF_BIN_DIR"
        fi
        previous=$(digest "$target")
        [ "$previous" = "$(cat "$receipt")" ] || fail "$target was changed. Move it away and run this again"
    fi

    if [ "$uninstall" = yes ]; then
        [ -n "$previous" ] || { printf '%s is not installed\n' "$name"; return; }
        if [ "$client" = awf-runtime ]; then
            "$target" service uninstall || fail "Could not stop the service. Nothing was removed"
        fi
        rm -f -- "$target" "$receipt" "$notes/LICENSE" "$notes/NOTICE" "$notes/THIRD-PARTY-NOTICES.txt" "$notes/README.md"
        rmdir -- "$notes" 2>/dev/null || :
        printf 'Removed %s\n' "$target"
        if [ "$client" = awf-runtime ]; then
            printf 'Your registration and Codex sign-in stay in ~/.awf808/runtime. Revoke the node in the dashboard before you delete them.\n'
        else
            printf 'Run "awf logout" before removing awf to end its sign-in, or end it in the browser.\n'
        fi
        return
    fi

    case $(uname -s) in
        Darwin) system=macos ;;
        Linux)
            system=linux
            case $(uname -r) in
                *-[Mm]icrosoft) fail "WSL 1 is unsupported. Run this inside WSL 2" ;;
            esac
            ;;
        *) fail "Use Apple Silicon macOS or Linux. On Windows run this inside WSL 2" ;;
    esac
    case $(uname -m) in
        x86_64|amd64) machine=amd64 ;;
        aarch64|arm64) machine=arm64 ;;
        *) fail "There is no package for $(uname -m)" ;;
    esac
    if [ "$system" = macos ] && [ "$machine" = amd64 ]; then
        # A shell running under Rosetta reports x86_64 on Apple Silicon.
        [ "$(sysctl -n hw.optional.arm64 2>/dev/null || :)" = 1 ] || fail "macOS requires Apple Silicon"
        machine=arm64
    fi
    file=$client-$version-$system-$machine.tar.gz
    expected=$(printf '%s\n' "$digests" | awk -v file="$file" '$2 == file { n++; sum = $1 }
        END { if (n != 1 || sum !~ /^[0-9a-f]+$/ || length(sum) != 64) exit 1; print sum }') ||
        fail "This release has no package for $system on $machine"

    if [ "$system" = macos ]; then
        printf '%s\n' 'This Mac beta has no Developer ID signature or Apple notarization.' \
            'The checksum alone cannot verify the publisher.' >&2
    fi

    mkdir -p -- "$bin" "$notes"
    stage=$(mktemp -d "$bin/.$name.XXXXXXXX") || fail "Cannot write to $bin"
    trap 'rm -rf -- "$stage"' EXIT
    trap 'exit 1' HUP INT TERM
    if [ -n "$source" ]; then
        cp -- "$source/$file" "$stage/package" || fail "$source has no $file"
    else
        command -v curl >/dev/null || fail "Install curl, or use --from DIR"
        curl -q --fail --silent --show-error --location --proto '=https' --proto-redir '=https' --retry 2 \
            --output "$stage/package" "$base/$client/$version/$file" || fail "Could not download $file"
    fi
    [ "$(digest "$stage/package")" = "$expected" ] || fail "$file does not match its digest. Nothing was installed"
    listed=$(tar -tzf "$stage/package" | LC_ALL=C sort | tr '\n' ' ')
    [ "$listed" = "LICENSE NOTICE README.md THIRD-PARTY-NOTICES.txt $name " ] || fail "$file has unexpected content"
    mkdir "$stage/files"
    tar -xzf "$stage/package" -C "$stage/files"
    chmod 755 "$stage/files/$name"
    "$stage/files/$name" --version >/dev/null || fail "$name does not start on this computer. Nothing was installed"
    if [ -n "$previous" ] && [ "$(digest "$target")" != "$previous" ]; then fail "$target changed during the download"; fi
    if [ -z "$previous" ] && [ -e "$target" ]; then fail "$target appeared during the download"; fi
    digest "$stage/files/$name" > "$stage/files/receipt"
    mv -f -- "$stage/files/$name" "$target"
    for note in receipt LICENSE NOTICE README.md THIRD-PARTY-NOTICES.txt; do
        mv -f -- "$stage/files/$note" "$notes/$note"
    done

    printf 'Installed %s %s at %s\n' "$name" "$version" "$target"
    if [ "$(command -v "$name" || :)" != "$target" ]; then
        if [ "$bin" = "$HOME/.local/bin" ]; then
            printf '%s\n' 'For this shell, run export PATH="$HOME/.local/bin:$PATH"'
        else
            printf 'Add %s to the start of your PATH before using %s.\n' "$bin" "$name"
        fi
    fi
    if [ "$client" = awf-cli ]; then
        [ -n "$previous" ] || printf 'Next: awf login\n'
        return
    fi
    if [ "$system" = linux ]; then
        command -v git >/dev/null || printf 'Install Git and put git on your PATH.\n'
        command -v bwrap >/dev/null || printf 'Install Bubblewrap before running tasks. On Ubuntu run sudo apt install bubblewrap.\n'
    elif ! xcode-select -p >/dev/null 2>&1; then
        printf 'Install the Command Line Tools with xcode-select --install.\n'
    fi
    command -v "${AWF_CODEX_PROGRAM:-codex}" >/dev/null ||
        printf 'Install Codex CLI 0.179 or later and put codex on your PATH, or set AWF_CODEX_PROGRAM.\n'
    if [ -n "$previous" ]; then
        printf 'If you use the service, wait for tasks to finish and run awf-runtime service restart.\n'
    else
        printf 'Next: awf-runtime login\n'
    fi
}

main "$@"
