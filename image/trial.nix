# In a window on the Mac that runs the Sanatorium (`devenv up`). Seen from inside, the Mac is 10.0.2.2.
{ lib, pkgs, ... }:
{
  sanatorium.server = "http://sanatorium.localhost:8181";
  sanatorium.login = "http://login.sanatorium.localhost:8180";
  # As on the Mac. A PC keeps the German one.
  sanatorium.keyboard = lib.mkIf pkgs.stdenv.hostPlatform.isAarch64 "us";

  systemd.services = lib.genAttrs' [ "8180" "8181" ] (port: lib.nameValuePair "to-the-mac-${port}" {
    wantedBy = [ "multi-user.target" ];
    serviceConfig.ExecStart = "${lib.getExe pkgs.socat} TCP-LISTEN:${port},bind=127.0.0.1,fork,reuseaddr TCP:10.0.2.2:${port}";
    serviceConfig.DynamicUser = true;
    serviceConfig.Restart = "always";
  });
}
