#!/usr/bin/env bash
# Runs a command with an empty PostgreSQL of its own in DATABASE_URL, for the tests: with-database.sh cargo test
set -euo pipefail
state=$(mktemp -d /tmp/sanatorium-db.XXXXXX)
unset PGPORT PGDATABASE
initdb -D "$state/pg" -U postgres --auth=trust --encoding=UTF8 --no-locale >/dev/null
trap 'pg_ctl -D "$state/pg" -m immediate stop >/dev/null 2>&1; rm -rf "$state"' EXIT
pg_ctl -D "$state/pg" -w -l "$state/log" -o "-k $state -c listen_addresses='' -c fsync=off" start >/dev/null
psql -q -h "$state" -U postgres -c 'CREATE ROLE sanatorium_app LOGIN'
DATABASE_URL="postgres://postgres@localhost/postgres?host=$state" "$@"
