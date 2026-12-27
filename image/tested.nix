# The image as test.py tries it: the same system, plus a way in for the test and a server that only pretends.
{ modulesPath, pkgs, ... }:
{
  imports = [ "${modulesPath}/testing/test-instrumentation.nix" ];

  sanatorium.server = "http://sanatorium.localhost:8181";
  sanatorium.login = "http://login.sanatorium.localhost:8180";

  systemd.services.pretend-server = {
    wantedBy = [ "multi-user.target" ];
    serviceConfig.ExecStart = "${(pkgs.callPackage ./program.nix { }).pretend}/bin/pretend-server 127.0.0.1:8181";
  };
  environment.systemPackages = [ pkgs.curl pkgs.cryptsetup pkgs.chromium ];
}
