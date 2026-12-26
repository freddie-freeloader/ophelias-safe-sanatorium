#!/usr/bin/env bash
# The whole trial, with the internet blocked (macOS): devenv shell -- trials/offline-login/run.sh
set -euo pipefail
cd "$(dirname "$0")"
export CARGO_TARGET_DIR="$PWD/../../target/trials"
cargo build --quiet
TRIAL_FOLDER=$(mktemp -d /tmp/trial.XXXXXX)
trap 'rm -rf "$TRIAL_FOLDER"' EXIT
export TRIAL_FOLDER TRIAL_PROGRAM="$CARGO_TARGET_DIR/debug/offline-login"
/usr/bin/sandbox-exec -f ../../dev/offline.sb bash -c '
    case $(bash -c ": >/dev/tcp/192.0.2.1/443" 2>&1 || true) in
        *"not permitted"*) echo "🔌 The internet is blocked." ;;
        *) echo "The internet is not blocked." >&2; exit 1 ;;
    esac
    playwright test --workers 1 --timeout 20000 --output "$TRIAL_FOLDER/results" "$@"' bash "$@"
