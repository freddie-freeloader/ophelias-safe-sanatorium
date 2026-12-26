#!/usr/bin/env bash
# A staff computer, on this machine too: waits until stack.sh has made its token, and then needs nothing of it any more.
set -euo pipefail
umask 077

here=$(cd "$(dirname "$0")" && pwd)
folder=${SANATORIUM_STATE:?where the data is}/staff-computer
port=${STAFF_COMPUTER_PORT:-8182}
until [ -f "$folder/token" ]; do sleep 0.5; done

cat >"$folder/staff-computer.toml" <<TOML
listen = "127.0.0.1:$port"
server = "http://sanatorium.localhost:${SANATORIUM_PORT:-8181}"
token_file = "$folder/token"
folder = "$folder/kept"
time_zone = "Europe/Berlin"
every_seconds = ${STAFF_COMPUTER_EVERY:-15}
TOML
echo "💻 A staff computer: http://localhost:$port"
exec "$here/../target/debug/staff-computer" "$folder/staff-computer.toml"
