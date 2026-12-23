#!/usr/bin/env bash
#
# Builds the kpm binary from this checkout and installs it for the current user.
#
# The binary goes where scripts/install.sh puts a released one, so there is only ever one
# kpm: running either script replaces what the other installed.
#
# Usage:
#   scripts/local_install.sh
#
# Environment:
#   KPM_INSTALL_DIR   where the binary goes (default: ~/.local/bin)
#
# To remove it again, delete the binary.

set -euo pipefail

INSTALL_DIR="${KPM_INSTALL_DIR:-$HOME/.local/bin}"

# the repository is found from where this script is, so it runs from any directory
SCRIPT_DIR="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)"
REPO_ROOT="$(cd "$SCRIPT_DIR/.." && pwd)"

if ! command -v cargo >/dev/null 2>&1; then
    echo "error: cargo is not on PATH; install Rust from https://rustup.rs first" >&2
    exit 1
fi

# --locked builds with the versions in Cargo.lock
cargo build --release --locked -p kpm \
    --manifest-path "$REPO_ROOT/Cargo.toml" --target-dir "$REPO_ROOT/target"

mkdir -p "$INSTALL_DIR"
# moved into place in one step, so a kpm that is running is never half replaced
install -m 755 "$REPO_ROOT/target/release/kpm" "$INSTALL_DIR/.kpm.new"
mv -f "$INSTALL_DIR/.kpm.new" "$INSTALL_DIR/kpm"

echo
echo "installed $("$INSTALL_DIR/kpm" --version) to $INSTALL_DIR/kpm"

case ":$PATH:" in
    *":$INSTALL_DIR:"*) ;;
    *)
        echo "note: $INSTALL_DIR is not on your PATH. Add it with:"
        echo "  export PATH=\"$INSTALL_DIR:\$PATH\""
        ;;
esac

# a kpm somewhere else, such as one from `cargo install`, can be the one that runs
FOUND="$(command -v kpm || true)"
if [ -n "$FOUND" ] && ! [ "$FOUND" -ef "$INSTALL_DIR/kpm" ]; then
    echo "note: \`kpm\` runs $FOUND, which comes first on your PATH; remove it to use this one"
fi
