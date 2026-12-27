# The Linux helper: a small Linux computer inside this Mac that builds the image for staff computers (plan/IMAGE.md).
let
  # The nixpkgs of the project itself.
  locked = (builtins.fromJSON (builtins.readFile ../../devenv.lock)).nodes.nixpkgs-src.locked;
  nixpkgs = builtins.fetchTree { inherit (locked) type owner repo rev narHash; };
  pkgs = import nixpkgs { system = "aarch64-darwin"; config = { }; overlays = [ ]; };
in
pkgs.darwin.linux-builder-vz.override (old: {
  modules = old.modules ++ [
    {
      # It may use this much of the Mac, and no more.
      virtualisation.darwin-builder.diskSize = 18 * 1024;
      virtualisation.darwin-builder.memorySize = 8 * 1024; # Half of it is too little for packing the image.
      virtualisation.cores = 6;
      # Lets it run NixOS's automatic tests, which start computers of their own.
      virtualisation.vz.nestedVirtualization = true;
    }
  ];
})
