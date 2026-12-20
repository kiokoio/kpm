#!/usr/bin/env bash
#
# Installs a released kpm binary for this machine from GitHub.
#
# With no argument it installs the latest release; with a version it installs that one. The
# download is checked against the checksum published beside it before anything is installed.
#
# Usage:
#   scripts/install.sh              # the latest release
#   scripts/install.sh v0.1.0       # one version (0.1.0 works too)
#
# Without a checkout of the repository:
#   curl -fsSL https://raw.githubusercontent.com/kiokoio/kpm/main/scripts/install.sh | bash
#   curl -fsSL https://raw.githubusercontent.com/kiokoio/kpm/main/scripts/install.sh | bash -s -- v0.1.0
#
# Environment:
#   KPM_INSTALL_DIR   where the binary goes (default: ~/.local/bin)
#   KPM_RELEASES_URL  where releases are (default: https://github.com/kiokoio/kpm/releases)
#
# Covers macOS and Linux on arm64 and x86_64. On Windows, download the .zip from the
# releases page.

set -euo pipefail

RELEASES_URL="${KPM_RELEASES_URL:-https://github.com/kiokoio/kpm/releases}"
INSTALL_DIR="${KPM_INSTALL_DIR:-$HOME/.local/bin}"

fail() {
    echo "error: $*" >&2
    exit 1
}

# Prints the target of this machine, as the release archives name it.
detect_target() {
    local os arch
    os="$(uname -s)"
    arch="$(uname -m)"
    case "$arch" in
        arm64 | aarch64) arch="aarch64" ;;
        x86_64 | amd64) arch="x86_64" ;;
        *) fail "there is no kpm build for the $arch processor" ;;
    esac
    case "$os" in
        Darwin) echo "$arch-apple-darwin" ;;
        Linux) echo "$arch-unknown-linux-gnu" ;;
        *) fail "there is no kpm install for $os; see $RELEASES_URL" ;;
    esac
}

# Prints the tag of the latest release. GitHub sends /releases/latest on to the page of the
# latest release, so the tag is the end of the address it lands on.
latest_tag() {
    local landed
    landed="$(curl -fsSL -o /dev/null -w '%{url_effective}' "$RELEASES_URL/latest")" ||
        fail "could not reach $RELEASES_URL"
    case "$landed" in
        */tag/*) echo "${landed##*/tag/}" ;;
        *) fail "kpm has no releases yet; see $RELEASES_URL" ;;
    esac
}

# Prints the SHA-256 of a file as hex.
sha256_of() {
    if command -v sha256sum >/dev/null 2>&1; then
        sha256sum "$1" | awk '{print $1}'
    elif command -v shasum >/dev/null 2>&1; then
        shasum -a 256 "$1" | awk '{print $1}'
    else
        fail "neither sha256sum nor shasum is installed, so the download cannot be checked"
    fi
}

# everything runs from here, so a script cut short on its way down a pipe runs nothing
main() {
    [ "$#" -le 1 ] || fail "expected at most one argument, the version to install"
    command -v curl >/dev/null 2>&1 || fail "curl is not installed"
    command -v tar >/dev/null 2>&1 || fail "tar is not installed"

    local target tag archive url expected actual
    target="$(detect_target)"

    if [ "$#" -eq 1 ]; then
        tag="v${1#v}"
    else
        tag="$(latest_tag)"
    fi

    archive="kpm-$tag-$target.tar.gz"
    url="$RELEASES_URL/download/$tag/$archive"
    # not local: the directory is removed when the script exits, after this function is gone
    WORK="$(mktemp -d)"
    trap 'rm -rf "$WORK"' EXIT

    echo "downloading kpm $tag for $target"
    curl -fsSL -o "$WORK/$archive" "$url" ||
        fail "could not download $url; is $tag a release with a build for $target?"
    curl -fsSL -o "$WORK/$archive.sha256" "$url.sha256" ||
        fail "could not download the checksum of $archive"

    expected="$(awk '{print $1; exit}' "$WORK/$archive.sha256")"
    actual="$(sha256_of "$WORK/$archive")"
    [ "$expected" = "$actual" ] ||
        fail "$archive does not match its checksum: expected $expected, got $actual"

    tar -xzf "$WORK/$archive" -C "$WORK"
    mkdir -p "$INSTALL_DIR"
    # moved into place in one step, so a kpm that is running is never half replaced
    install -m 755 "$WORK/kpm" "$INSTALL_DIR/.kpm.new"
    mv -f "$INSTALL_DIR/.kpm.new" "$INSTALL_DIR/kpm"

    echo "installed $("$INSTALL_DIR/kpm" --version) to $INSTALL_DIR/kpm"
    case ":$PATH:" in
        *":$INSTALL_DIR:"*) ;;
        *)
            echo "note: $INSTALL_DIR is not on your PATH. Add it with:"
            echo "  export PATH=\"$INSTALL_DIR:\$PATH\""
            ;;
    esac
}

main "$@"
