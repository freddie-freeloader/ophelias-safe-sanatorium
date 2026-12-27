#!/usr/bin/env bash
# The part of check-offline.sh that runs with the internet blocked.
set -euo pipefail

# First the block itself: 192.0.2.1 is an address for documentation, no machine has it.
blocked=$(bash -c ': >/dev/tcp/192.0.2.1/443' 2>&1 || true)
case $blocked in
    *"not permitted"*) echo "🔌 The internet is blocked." ;;
    *) echo "The internet is not blocked, so this check would prove nothing: $blocked" >&2; exit 1 ;;
esac

export SANATORIUM_DIRECTORY_EVERY=1
dev/stack.sh >"$SANATORIUM_STATE/stack.log" 2>&1 &
stack=$!
STAFF_COMPUTER_EVERY=1 dev/staff-computer.sh >"$SANATORIUM_STATE/staff-computer.log" 2>&1 &
computer=$!
trap 'kill "$stack" "$computer" 2>/dev/null || true; wait "$stack" "$computer" 2>/dev/null || true' EXIT
# outage.spec.js switches it off.
export SANATORIUM_STACK=$stack
for _ in $(seq 1 360); do
    curl -fsS "http://127.0.0.1:$SANATORIUM_PORT/readyz" >/dev/null 2>&1 && break
    kill -0 "$stack" 2>/dev/null || break
    sleep 0.25
done
curl -fsS "http://127.0.0.1:$SANATORIUM_PORT/readyz" || { cat "$SANATORIUM_STATE/stack.log" >&2; exit 1; }

cd e2e && playwright test "$@" || { tail -n 40 "$SANATORIUM_STATE/stack.log" "$SANATORIUM_STATE/staff-computer.log" >&2; exit 1; }
