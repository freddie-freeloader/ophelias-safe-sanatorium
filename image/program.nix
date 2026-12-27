# Our own program for staff computers, and for the tests a server that only pretends (`pretend`).
{ lib, rustPlatform }:
rustPlatform.buildRustPackage {
  pname = "staff-computer";
  version = "0.1.0";
  src = lib.fileset.toSource {
    root = ../.;
    fileset = lib.fileset.unions [ ../Cargo.toml ../Cargo.lock ../src ../static ../migrations ../examples ];
  };
  cargoLock.lockFile = ../Cargo.lock;
  cargoBuildFlags = [ "--bin" "staff-computer" "--example" "pretend-server" ];
  # The cryptography pinned in Cargo.lock, not the one of nixpkgs.
  preBuild = "unset AWS_LC_SYS_USE_SYSTEM";
  # `devenv shell -- check` has run them.
  doCheck = false;
  outputs = [ "out" "pretend" ];
  postInstall = ''
    install -D "$(find target -path '*release/examples/pretend-server' | head -1)" "$pretend/bin/pretend-server"
  '';
  meta.mainProgram = "staff-computer";
}
