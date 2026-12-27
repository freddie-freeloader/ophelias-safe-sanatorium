#!/usr/bin/env bash
# Starts the Linux helper and stays open: Ctrl+C stops it. It needs no password and changes no settings of the Mac.
# The small Linux computer inside wakes up when there is something to build, and stops after 10 quiet minutes.
set -euo pipefail
cd "$(dirname "$0")/../.."
state="$PWD/.devenv/state/linux-helper"
mkdir -p "$state/keys"
chmod 700 "$state"

nix build --file dev/linux-helper/helper.nix --out-link "$state/program"
run_builder=$(grep -o '/nix/store/[^ ]*/bin/run-builder' "$state/program/bin/create-builder")
host_key=$(nix eval --raw --file dev/linux-helper/helper.nix nixosConfig.environment.etc.'"ssh/ssh_host_ed25519_key.pub"'.source)

[ -f "$state/keys/builder_ed25519" ] || ssh-keygen -q -t ed25519 -N '' -C linux-helper -f "$state/keys/builder_ed25519"
echo "linux-helper $(cut -d' ' -f1,2 "$host_key")" > "$state/known_hosts"
cat > "$state/ssh_config" <<END
Host linux-helper
  HostName 127.0.0.1
  Port 31022
  User builder
  HostKeyAlias linux-helper
  IdentityFile "$state/keys/builder_ed25519"
  IdentitiesOnly yes
  UserKnownHostsFile "$state/known_hosts"
  StrictHostKeyChecking yes
END

cd "$state"
export KEYS="$state/keys" VZVM_STATE_DIR="$state"
export NIX_SSL_CERT_FILE="${NIX_SSL_CERT_FILE:-/etc/ssl/certs/ca-certificates.crt}"
exec "$run_builder"
