# What ordinary PCs need on top.
{ lib, pkgs, ... }:
let
  native = import pkgs.path { system = "aarch64-linux"; config = { }; overlays = [ ]; };
in
{
  # Translated by Rosetta, the tools that pack the image do not work together. So the Linux helper uses those of its own
  # kind of processor. Nothing of them ends up in the image.
  options.image.repart.image = lib.mkOption {
    apply = image: image.override {
      inherit (native) systemd fakeroot util-linux erofs-utils dosfstools mtools e2fsprogs;
    };
  };

  config = {
    # Firmware for their devices, and fixes for their processors.
    hardware.enableRedistributableFirmware = true;
    hardware.cpu.intel.updateMicrocode = true;
    hardware.cpu.amd.updateMicrocode = true;
  };
}
