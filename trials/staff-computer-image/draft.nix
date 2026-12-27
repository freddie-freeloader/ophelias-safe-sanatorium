# A draft of the image for staff computers, made to measure it (plan/IMAGE.md). It was calculated for both kinds of computer,
# never built or started, and our own program is not in it yet. Calculate again, without building or installing anything:
#   nix build --dry-run --no-link --impure --expr '(import ./trials/staff-computer-image/draft.nix { system = "x86_64-linux"; }).image'
{ system }:
let
  # The nixpkgs of the project itself.
  locked = (builtins.fromJSON (builtins.readFile ../../devenv.lock)).nodes.nixpkgs-src.locked;
  nixpkgs = builtins.fetchTree { inherit (locked) type owner repo rev narHash; };

  computer = import "${nixpkgs}/nixos/lib/eval-config.nix" {
    inherit system;
    modules = [
      "${nixpkgs}/nixos/modules/image/repart.nix"
      "${nixpkgs}/nixos/modules/profiles/image-based-appliance.nix"
      (
        { config, lib, pkgs, ... }:
        {
          nixpkgs.hostPlatform = system;
          system.stateVersion = "27.05";
          system.image.id = "staff-computer";
          system.image.version = "1";

          # One program on the whole screen, and nobody can log in to anything else.
          services.cage.enable = true;
          services.cage.user = "staff";
          services.cage.program = "${pkgs.chromium}/bin/chromium";
          users.users.staff.isNormalUser = true;
          users.allowNoPasswordLogin = true;
          programs.chromium.enable = true;
          programs.chromium.extraOpts = {
            URLBlocklist = [ "*" ];
            URLAllowlist = [ "sanatorium.example" "localhost:8182" ];
            DeveloperToolsAvailability = 2;
          };
          services.printing.enable = true;
          # Nearly half of the download. Later only what the chosen computers need.
          hardware.enableRedistributableFirmware = true;
          documentation.enable = false;

          # The system cannot be changed: any change to it is noticed (dm-verity). The rest is gone after a restart.
          fileSystems."/" = { fsType = "tmpfs"; options = [ "mode=0755" ]; };
          boot.loader.grub.enable = false;
          system.activationScripts.usrbinenv = lib.mkForce "";
          image.repart = {
            enable = true;
            name = "staff-computer";
            verityStore.enable = true;
            verityStore.ukiPath = "/EFI/BOOT/BOOT${lib.toUpper config.nixpkgs.hostPlatform.efiArch}.EFI";
            partitions.${config.image.repart.verityStore.partitionIds.esp}.repartConfig = {
              Type = "esp";
              Format = "vfat";
              SizeMinBytes = "256M";
            };
          };
        }
      )
    ];
  };
in
{
  system = computer.config.system.build.toplevel;
  image = computer.config.system.build.finalImage or computer.config.system.build.image;
}
