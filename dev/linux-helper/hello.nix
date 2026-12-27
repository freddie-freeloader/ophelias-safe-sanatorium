# Does the Linux helper build for this kind of processor? It downloads nothing: the tools are the helper's own, and the
# program for ordinary PCs (x86_64) is 200 bytes made by hand that say hello.
{ system }:
let
  locked = (builtins.fromJSON (builtins.readFile ../../devenv.lock)).nodes.nixpkgs-src.locked;
  nixpkgs = builtins.fetchTree { inherit (locked) type owner repo rev narHash; };
  own = import nixpkgs { system = "aarch64-linux"; config = { }; overlays = [ ]; };
  forPCs = "f0VMRgIBAQAAAAAAAAAAAAIAPgABAAAAeABAAAAAAABAAAAAAAAAAAAAAAAAAAAAAAAAAEAAOAABAAAAAAAAAAEAAAAFAAAAAAAAAAAAAAAAAEAAAAAAAAAAQAAAAAAAwwAAAAAAAADDAAAAAAAAAAAQAAAAAAAAuAEAAAC/AQAAAEi+nABAAAAAAAC6JwAAAA8FuDwAAAAx/w8FSGVsbG8gZnJvbSBhbiBvcmRpbmFyeSBQQydzIExpbnV4IPCfjLgK";
in
derivation {
  name = "hello-from-the-helper";
  inherit system;
  builder = "${own.bash}/bin/bash";
  PATH = "${own.coreutils}/bin";
  args = [
    "-euc"
    (
      if system == "x86_64-linux" then
        "echo ${forPCs} | base64 -d > hello; chmod +x hello; ./hello > $out"
      else
        "echo 'Hello from Linux 🌸' > $out; uname -m >> $out"
    )
  ];
}
