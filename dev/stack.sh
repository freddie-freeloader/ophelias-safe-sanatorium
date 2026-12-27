#!/usr/bin/env bash
# Starts PostgreSQL, kernoid and the Sanatorium together, for trying out on one machine; when one ends, all end.
# The first start also makes the invented staff (setup.sh). Everything is kept in SANATORIUM_STATE.
set -euo pipefail
umask 077

here=$(cd "$(dirname "$0")" && pwd)
state=${SANATORIUM_STATE:?where to keep the data}
program=${SANATORIUM_PROGRAM:-$here/../target/debug/sanatorium}
export KERNOID_PORT=${KERNOID_PORT:-8180} SANATORIUM_PORT=${SANATORIUM_PORT:-8181}
staff_computer_port=${STAFF_COMPUTER_PORT:-8182}
edition=${SANATORIUM_EDITION:-hospital}
export KERNOID_HOST=login.sanatorium.localhost
export SANATORIUM_URL="http://sanatorium.localhost:$SANATORIUM_PORT"

mkdir -p "$state/run"
state=$(cd "$state" && pwd)
export SANATORIUM_STATE=$state PGHOST="$state/run" PGUSER=postgres
unset PGPORT PGDATABASE
config="$state/kernoid.toml"

servers=()
# The newest first, so that nobody loses the database under their feet.
stop() {
    trap - EXIT INT TERM
    for ((i = ${#servers[@]} - 1; i >= 0; i--)); do
        kill -INT "${servers[i]}" 2>/dev/null || true
        wait "${servers[i]}" 2>/dev/null || true
    done
}
trap stop EXIT
trap 'exit 130' INT
trap 'exit 143' TERM

# wait_for <what> <command…>: until the command works, a minute at most.
wait_for() {
    local what=$1
    shift
    for _ in $(seq 1 240); do
        "$@" >/dev/null 2>&1 && return 0
        for server in "${servers[@]}"; do
            kill -0 "$server" 2>/dev/null || { echo "$what did not start" >&2; exit 1; }
        done
        sleep 0.25
    done
    echo "$what is not ready after a minute" >&2
    exit 1
}

# A first start that broke off begins again: nobody has worked with it yet.
[ -f "$state/setup.done" ] || rm -rf "$state/pg"
if [ ! -d "$state/pg" ]; then
    initdb -D "$state/pg" -U postgres --auth=trust --encoding=UTF8 --no-locale >/dev/null
    openssl rand -hex 32 >"$state/main_key"
fi

# Reached through its socket in a folder of ours alone, not over the network.
postgres -D "$state/pg" -k "$PGHOST" -c listen_addresses='' -c log_min_messages=warning &
servers+=($!)
wait_for PostgreSQL pg_isready -q

if [ ! -f "$state/setup.done" ]; then
    psql -qv ON_ERROR_STOP=1 -d postgres <<'SQL'
CREATE ROLE kernoid_owner LOGIN;
CREATE ROLE kernoid_app LOGIN;
CREATE ROLE sanatorium LOGIN;
CREATE DATABASE kernoid OWNER kernoid_owner;
CREATE DATABASE sanatorium OWNER sanatorium;
REVOKE ALL ON DATABASE kernoid, sanatorium FROM PUBLIC;
GRANT CONNECT ON DATABASE kernoid TO kernoid_app;
SQL
fi

# Identity alone: people, roles and logins. Files come with phase 2.
cat >"$config" <<TOML
roles = ["api", "worker"]

[services]
mail = false
calendars = false
files = false

[http]
listen = "127.0.0.1:$KERNOID_PORT"
public_scheme = "http"
public_port = $KERNOID_PORT

[database]
url = "postgres://kernoid_app@localhost/kernoid?host=$PGHOST"
migrate_url = "postgres://kernoid_owner@localhost/kernoid?host=$PGHOST"

[blob]
kind = "database"

[encryption]
main_key = "$(cat "$state/main_key")"

# The Sanatorium is on this machine: kernoid tells it there when someone's login ends.
[outbound]
allow_private_networks = true

[log]
filter = "warn"
TOML

# The program itself works with few rights: it can add to the log, and never change it (migrations/).
psql -qv ON_ERROR_STOP=1 -d sanatorium <<'SQL'
SELECT 'CREATE ROLE sanatorium_app LOGIN' WHERE NOT EXISTS (SELECT FROM pg_roles WHERE rolname = 'sanatorium_app') \gexec
GRANT CONNECT ON DATABASE sanatorium TO sanatorium_app;
SQL
export SANATORIUM_OWNER_URL="postgres://sanatorium@localhost/sanatorium?host=$PGHOST"

kernoid --config "$config" migrate >/dev/null
kernoid --config "$config" serve &
servers+=($!)
wait_for kernoid curl -fsS "http://127.0.0.1:$KERNOID_PORT/readyz"

if [ ! -f "$state/setup.done" ]; then
    "$here/setup.sh"
    touch "$state/setup.done"
fi
# Phase 1: a second ward needs a second nurse.
[ -f "$state/house.toml" ] || "$here/setup-wards.sh"
# Phase C: whoever is switched off in kernoid, or loses their role, loses their security key and login.
grep -qs '^project' "$state/directory.toml" || "$here/setup-directory.sh"

"$program" migrate
"$program" house "$state/house.toml"
# Phase C: one staff computer, for trying out what happens when all of this here is down (staff-computer.sh).
if [ "$edition" = hospital ] && [ ! -f "$state/staff-computer/token" ]; then
    mkdir -p "$state/staff-computer"
    "$program" computer "Moonflower desk" Moonflower >"$state/staff-computer/token.new"
    mv "$state/staff-computer/token.new" "$state/staff-computer/token"
fi

cat >"$state/sanatorium.toml" <<TOML
listen = "127.0.0.1:$SANATORIUM_PORT"
database_url = "postgres://sanatorium_app@localhost/sanatorium?host=$PGHOST"
edition = "$edition"
staff_computer_port = $staff_computer_port

$(cat "$state/login.toml")

$(cat "$state/directory.toml")
every_seconds = ${SANATORIUM_DIRECTORY_EVERY:-30}
TOML
env -u SANATORIUM_OWNER_URL "$program" serve "$state/sanatorium.toml" &
servers+=($!)
wait_for "the Sanatorium" curl -fsS "http://127.0.0.1:$SANATORIUM_PORT/readyz"
echo "🌷 $SANATORIUM_URL ($edition edition). Who can log in: $state/staff.txt"

wait -n "${servers[@]}" || true
echo "One of the three has ended, so the others end too." >&2
exit 1
