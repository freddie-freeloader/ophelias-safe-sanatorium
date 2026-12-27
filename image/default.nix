# The image for staff computers, for this Mac's kind of processor (`mac`) and for ordinary PCs (`pc`). Built in the Linux
# helper: `dev/linux-helper/build.sh --file image mac.trial`. Tried on this Mac with `image/test.sh`.
let
  # The nixpkgs of the project itself.
  locked = (builtins.fromJSON (builtins.readFile ../devenv.lock)).nodes.nixpkgs-src.locked;
  nixpkgs = builtins.fetchTree { inherit (locked) type owner repo rev narHash; };

  for =
    system:
    let
      pkgs = import nixpkgs { inherit system; config = { }; overlays = [ ]; };
      image = module: (import "${nixpkgs}/nixos/lib/eval-config.nix" {
        inherit system;
        modules = [ ./staff-computer.nix { nixpkgs.hostPlatform = system; } module ]
          ++ pkgs.lib.optional pkgs.stdenv.hostPlatform.isx86_64 ./pc.nix;
      }).config.system.build.image;
    in
    {
      program = pkgs.callPackage ./program.nix { };
      # What test.sh tries.
      tested = image ./tested.nix;
      # For trying it in a window: the Sanatorium of the Mac around it is its server.
      trial = image ./trial.nix;
    };

  here = import nixpkgs { system = "aarch64-darwin"; config = { }; overlays = [ ]; };
in
{
  # What test.sh needs on the Mac itself.
  tools = here.symlinkJoin {
    name = "image-test-tools";
    paths = [ (here.qemu.override { hostCpuOnly = true; }) here.swtpm here.nixos-test-driver here.mtools here.dosfstools ];
  };
  mac = for "aarch64-linux";
  pc = for "x86_64-linux";
}
