#!/usr/bin/env bash
#
# Builds the kpm binary from this checkout and installs it for the current user.
#
# The binary goes where cargo puts everything it installs: ~/.cargo/bin (or
# $CARGO_HOME/bin), which is already on PATH for anyone who installed Rust with
# rustup. Running the script again replaces the binary with a fresh build.
#
# Usage:
#   scripts/local_install.sh
#   KPM_INSTALL_ROOT=/usr/local scripts/local_install.sh   # installs to /usr/local/bin
#
# To remove it again: cargo uninstall kpm (add --root <dir> if one was given here).

set -euo pipefail

# the repository is found from where this script is, so it runs from any directory
SCRIPT_DIR="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)"
REPO_ROOT="$(cd "$SCRIPT_DIR/.." && pwd)"

if ! command -v cargo >/dev/null 2>&1; then
    echo "error: cargo is not on PATH; install Rust from https://rustup.rs first" >&2
    exit 1
fi

if [ -n "${KPM_INSTALL_ROOT:-}" ]; then
    BIN_DIR="$KPM_INSTALL_ROOT/bin"
    ROOT_ARGS=(--root "$KPM_INSTALL_ROOT")
else
    BIN_DIR="${CARGO_HOME:-$HOME/.cargo}/bin"
    ROOT_ARGS=()
fi

# --locked builds with the versions in Cargo.lock, and --force replaces a kpm
# that is already installed
cargo install --path "$REPO_ROOT/bin" --locked --force ${ROOT_ARGS[@]+"${ROOT_ARGS[@]}"}

echo
echo "installed $("$BIN_DIR/kpm" --version) to $BIN_DIR/kpm"

case ":$PATH:" in
    *":$BIN_DIR:"*) ;;
    *)
        echo "note: $BIN_DIR is not on your PATH. Add it with:"
        echo "  export PATH=\"$BIN_DIR:\$PATH\""
        ;;
esac
