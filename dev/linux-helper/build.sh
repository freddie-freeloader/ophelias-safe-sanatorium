#!/usr/bin/env bash
# Builds something in the Linux helper, which has to run (start.sh): build.sh <what nix build takes>.
# The Mac only works out what to build. Building, downloads and results stay in the helper.
set -euo pipefail
state="$(cd "$(dirname "$0")/../.." && pwd)/.devenv/state/linux-helper"
nc -z 127.0.0.1 31022 2>/dev/null || { echo "The Linux helper is not running. Start it with dev/linux-helper/start.sh" >&2; exit 1; }
export NIX_SSHOPTS="-F $state/ssh_config"
exec nix build --store ssh-ng://linux-helper --eval-store auto --no-link "$@"
