{ pkgs, inputs, ... }:

let
  kernoid = inputs.kernoid.packages.${pkgs.stdenv.hostPlatform.system}.kernoid;
in
{
  packages = [
    kernoid
    pkgs.postgresql_18
    pkgs.cargo
    pkgs.rustc
    pkgs.clippy
    pkgs.rustfmt
    pkgs.jq
    pkgs.curl
    pkgs.openssl
    pkgs.gitMinimal
    # the browser tests
    pkgs.playwright-test
  ];

  # `devenv up`: PostgreSQL, kernoid and the Sanatorium, started and stopped together.
  processes.sanatorium.exec = ''
    cd "$DEVENV_ROOT"
    cargo build --quiet
    export SANATORIUM_STATE="$DEVENV_STATE/sanatorium"
    exec dev/stack.sh
  '';

  # A staff computer of the ward Moonflower. It goes on when the server is down: `devenv processes stop sanatorium`.
  processes.staff-computer.exec = ''
    cd "$DEVENV_ROOT"
    cargo build --quiet
    export SANATORIUM_STATE="$DEVENV_STATE/sanatorium"
    exec dev/staff-computer.sh
  '';

  # Who can log in to the copy on this machine.
  scripts.staff.exec = ''
    cat "$DEVENV_STATE/sanatorium/staff.txt"
  '';

  # Everything that has to hold before a change is kept.
  scripts.check.exec = ''
    set -e
    cd "$DEVENV_ROOT"
    cargo fmt --check
    cargo clippy --quiet --all-targets -- -D warnings
    cargo build --quiet
    cargo test --quiet --no-run
    # Side by side: none needs the other.
    dev/check-offline.sh journey login & pages=$!
    PORTS=1828 dev/check-offline.sh outage & outage=$!
    failed=0
    dev/with-database.sh cargo test --quiet || failed=1
    wait $pages || failed=1
    wait $outage || failed=1
    exit $failed
  '';

  # The whole history in one file: backup /Volumes/<disk>/<folder>
  scripts.backup.exec = ''
    cd "$DEVENV_ROOT" && exec dev/backup.sh "$@"
  '';
}
