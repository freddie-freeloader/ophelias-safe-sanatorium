#!/usr/bin/env bash
# A fresh Sanatorium with the internet blocked: does everything still work? (macOS only so far.) Arguments go to
# Playwright: check-offline.sh outage
set -euo pipefail
cd "$(dirname "$0")/.."
[ -x /usr/bin/sandbox-exec ] || { echo "check-offline.sh needs macOS' sandbox-exec" >&2; exit 1; }
cargo build --quiet

# Short, because the path of PostgreSQL's socket may only have 103 characters.
state=$(mktemp -d /tmp/sanatorium.XXXXXX)
trap 'rm -rf "$state"' EXIT
# PORTS=1828 for a second one beside the first.
ports=${PORTS:-1818}
export SANATORIUM_STATE=$state KERNOID_PORT=${ports}0 SANATORIUM_PORT=${ports}1 STAFF_COMPUTER_PORT=${ports}2
/usr/bin/sandbox-exec -f dev/offline.sb bash dev/check-inside.sh "$@"
