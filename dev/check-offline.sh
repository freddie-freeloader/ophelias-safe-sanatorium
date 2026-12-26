#!/usr/bin/env bash
# A fresh Sanatorium with the internet blocked: does everything still work? (macOS only so far.)
set -euo pipefail
cd "$(dirname "$0")/.."
[ -x /usr/bin/sandbox-exec ] || { echo "check-offline.sh needs macOS' sandbox-exec" >&2; exit 1; }
cargo build --quiet

# Short, because the path of PostgreSQL's socket may only have 103 characters.
state=$(mktemp -d /tmp/sanatorium.XXXXXX)
trap 'rm -rf "$state"' EXIT
export SANATORIUM_STATE=$state KERNOID_PORT=18180 SANATORIUM_PORT=18181
/usr/bin/sandbox-exec -f dev/offline.sb bash dev/check-inside.sh
