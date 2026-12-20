#!/usr/bin/env bash
#
# Publishes the kpm-core crate in core/ to crates.io from this machine.
#
# A version on crates.io can never be replaced or removed, only yanked, so the script checks
# what it can first and then asks before it publishes:
#   1. everything is committed
#   2. the version in core/Cargo.toml is not on crates.io already
#   3. the tests pass
#   4. the crate packages and builds the way crates.io will build it (a dry run)
#
# Before the first run, log in once with a token from https://crates.io/settings/tokens:
#   cargo login
#
# Usage:
#   scripts/publish_core.sh             # check, ask, publish
#   scripts/publish_core.sh --dry-run   # check only

set -euo pipefail

CRATE="kpm-core"

fail() {
    echo "error: $*" >&2
    exit 1
}

DRY_RUN=false
case "${1:-}" in
    "") ;;
    --dry-run) DRY_RUN=true ;;
    *) fail "unknown argument \`$1\`; the only one is --dry-run" ;;
esac

# the repository is found from where this script is, so it runs from any directory
SCRIPT_DIR="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)"
cd "$SCRIPT_DIR/.."

command -v cargo >/dev/null 2>&1 || fail "cargo is not on PATH"

VERSION="$(sed -n 's/^version = "\(.*\)"$/\1/p' core/Cargo.toml | head -n 1)"
[ -n "$VERSION" ] || fail "could not read the version from core/Cargo.toml"
echo "==> $CRATE $VERSION"

echo "==> checking everything is committed"
if [ -n "$(git status --porcelain)" ]; then
    git status --short
    fail "there are uncommitted changes; what is published should be what is in git"
fi

echo "==> checking $VERSION is not on crates.io already"
# 200 when the version is there, 404 when it is not
STATUS="$(curl -s -o /dev/null -w '%{http_code}' -A "$CRATE publish script" \
    "https://crates.io/api/v1/crates/$CRATE/$VERSION")" || STATUS="unreachable"
case "$STATUS" in
    404) ;;
    200) fail "$CRATE $VERSION is already published; raise the version in core/Cargo.toml" ;;
    *) fail "could not ask crates.io about $CRATE $VERSION (got $STATUS)" ;;
esac

echo "==> running the tests"
cargo test -p "$CRATE" --locked

echo "==> packaging and building as crates.io will"
cargo publish -p "$CRATE" --locked --dry-run

if [ "$DRY_RUN" = true ]; then
    echo "==> dry run only: nothing was published"
    exit 0
fi

echo
echo "About to publish $CRATE $VERSION to crates.io. This cannot be undone."
read -r -p "Type the version ($VERSION) to go ahead: " ANSWER
[ "$ANSWER" = "$VERSION" ] || fail "that is not $VERSION; nothing was published"

cargo publish -p "$CRATE" --locked
echo "==> published: https://crates.io/crates/$CRATE/$VERSION"
