# A staff computer: starts straight into the Sanatorium and opens nothing else (plan/IMAGE.md).
{ config, lib, pkgs, modulesPath, ... }:
let
  cfg = config.sanatorium;
  program = pkgs.callPackage ./program.nix { };
  # Leads from the browser's error page to the emergency copy.
  wayBack = pkgs.runCommand "way-back" { nativeBuildInputs = [ pkgs.python3 pkgs.openssl ]; } ''
    python3 ${./pack-extension.py} ${./extension} $out ${lib.escapeShellArgs [ cfg.server cfg.login "http://localhost:8182" ]}
  '';
  # What `staff-computer` keeps: the token, the sealed copy and the looks still to hand over.
  kept = "/kept";

  settings = (pkgs.formats.toml { }).generate "staff-computer.toml" {
    listen = "127.0.0.1:8182";
    server = cfg.server;
    token_file = "/run/credentials/staff-computer.service/token";
    folder = "${kept}/staff-computer";
    time_zone = cfg.timeZone;
  };

  # Whether the running system lies on the USB device with this path in /sys: such a drive has to stay on.
  ownDrive = pkgs.writeShellScript "own-drive" ''
    for name in /sys/block/dm-*/dm/name; do
      read -r mapped < "$name"
      [ "$mapped" = usr ] || continue
      for part in "''${name%/dm/name}"/slaves/*; do
        case "$(${pkgs.coreutils}/bin/readlink -f "$part")" in "$1"/*) exit 0 ;; esac
      done
    done
    exit 1
  '';

  browser = pkgs.writeShellScript "sanatorium-browser" ''
    exec ${lib.getExe pkgs.chromium} --kiosk --ozone-platform=wayland --no-first-run --disable-pinch \
      http://localhost:8182/start
  '';
in
{
  imports = [
    "${modulesPath}/image/repart.nix"
    "${modulesPath}/profiles/image-based-appliance.nix"
  ];

  options.sanatorium = {
    server = lib.mkOption {
      type = lib.types.str;
      example = "https://sanatorium.example";
      description = "Where the Sanatorium is.";
    };
    login = lib.mkOption {
      type = lib.types.str;
      example = "https://login.sanatorium.example";
      description = "Where its login page is (kernoid).";
    };
    timeZone = lib.mkOption {
      type = lib.types.str;
      default = "Europe/Berlin";
    };
    keyboard = lib.mkOption {
      type = lib.types.str;
      default = "de";
      description = "The keyboard's layout, as XKB names it.";
    };
  };

  config = {
    system.stateVersion = "27.05";
    system.image.id = "staff-computer";
    networking.hostName = lib.mkDefault "staff-computer";
    time.timeZone = cfg.timeZone;
    documentation.enable = false;
    fonts.packages = [ pkgs.dejavu_fonts pkgs.noto-fonts-color-emoji ];

    # ---- One program on the whole screen ----

    services.cage.enable = true;
    services.cage.user = "staff";
    services.cage.program = browser;
    services.cage.environment.XKB_DEFAULT_LAYOUT = cfg.keyboard;
    # Closed or crashed: it comes back.
    systemd.services.cage-tty1 = {
      serviceConfig.Restart = "always";
      serviceConfig.RestartSec = 1;
      unitConfig.StartLimitIntervalSec = 0;
    };
    # Its home is in memory: gone after a restart.
    users.users.staff.isNormalUser = true;

    # Only the Sanatorium's own pages, and only our own extension.
    environment.etc."chromium/policies/managed/way-back.json".source = "${wayBack}/rules.json";
    programs.chromium.enable = true;
    programs.chromium.extraOpts = {
      DeveloperToolsAvailability = 2;
      RemoteDebuggingAllowed = false;
      TaskManagerEndProcessEnabled = false;
      EditBookmarksEnabled = false;
      BookmarkBarEnabled = false;
      # Until the ward's printer comes.
      PrintingEnabled = false;
      DownloadRestrictions = 3;
      AllowFileSelectionDialogs = false;
      IncognitoModeAvailability = 1;
      BrowserGuestModeEnabled = false;
      BrowserAddPersonEnabled = false;
      BrowserSignin = 0;
      SyncDisabled = true;
      PasswordManagerEnabled = false;
      AutofillAddressEnabled = false;
      AutofillCreditCardEnabled = false;
      SearchSuggestEnabled = false;
      TranslateEnabled = false;
      SpellCheckServiceEnabled = false;
      BackgroundModeEnabled = false;
      MetricsReportingEnabled = false;
      ComponentUpdatesEnabled = false;
      DefaultNotificationsSetting = 2;
      DefaultGeolocationSetting = 2;
      AudioCaptureAllowed = false;
      VideoCaptureAllowed = false;
      ScreenCaptureAllowed = false;
    };

    # ---- No way beside it ----

    # Nobody logs in to the system itself: there are no passwords, consoles or remote logins.
    users.allowNoPasswordLogin = true;
    systemd.services."getty@".enable = false;
    systemd.services."autovt@".enable = false;
    systemd.services."serial-getty@".enable = lib.mkDefault false;
    services.logind.settings.Login.NAutoVTs = 0;
    services.logind.settings.Login.ReserveVT = 0;
    systemd.enableEmergencyMode = false;
    systemd.ctrlAltDelUnit = "systemd-reboot.service";
    boot.kernel.sysctl."kernel.sysrq" = 0;
    security.sudo.enable = false;
    # USB sticks and disks are switched off as soon as they are plugged in, except for the setup below and for the drive that
    # this system itself was started from.
    services.udev.extraRules = ''
      ACTION=="add", SUBSYSTEM=="usb", ENV{DEVTYPE}=="usb_interface", ATTR{bInterfaceClass}=="08", TEST!="/run/setup-stick-wanted", PROGRAM!="${ownDrive} /sys%p", ATTR{authorized}="0"
    '';
    services.udisks2.enable = false;

    # ---- Our own program ----

    users.users.keeper = { isSystemUser = true; group = "keeper"; };
    users.groups.keeper = { };
    systemd.services.staff-computer = {
      description = "Keeps the ward's emergency copy";
      wantedBy = [ "multi-user.target" ];
      requires = [ "staff-computer-setup.service" ];
      after = [ "staff-computer-setup.service" ];
      unitConfig.StartLimitIntervalSec = 0;
      serviceConfig = {
        ExecStart = "${lib.getExe program} ${settings}";
        LoadCredential = "token:${kept}/token";
        User = "keeper";
        Restart = "always";
        RestartSec = 1;
        ReadWritePaths = [ "${kept}/staff-computer" ];
        ProtectSystem = "strict";
        ProtectHome = true;
        PrivateTmp = true;
        PrivateDevices = true;
        ProtectKernelModules = true;
        ProtectKernelTunables = true;
        ProtectControlGroups = true;
        RestrictAddressFamilies = [ "AF_INET" "AF_INET6" "AF_UNIX" ];
        SystemCallFilter = [ "@system-service" ];
        CapabilityBoundingSet = "";
        MemoryDenyWriteExecute = true;
        UMask = "0077";
      };
    };

    # A new computer waits for its setup stick: a USB stick named SANATORIUM with one file, `token`, as made by
    # `sanatorium computer <name> <ward>`. Afterwards it ignores sticks.
    systemd.services.staff-computer-setup = {
      description = "Takes the computer's token from the setup stick, once";
      unitConfig.RequiresMountsFor = kept;
      path = [ pkgs.util-linux ];
      serviceConfig.Type = "oneshot";
      serviceConfig.RemainAfterExit = true;
      serviceConfig.TimeoutStartSec = "infinity";
      script = ''
        install -d -m 0700 -o keeper -g keeper ${kept}/staff-computer
        [ -s ${kept}/token ] && exit 0
        sticks() {
          for class in /sys/bus/usb/devices/*/bInterfaceClass; do
            [ "$(cat "$class")" = 08 ] || continue
            ${ownDrive} "$(readlink -f "''${class%/*}")" && continue
            echo "$1" > "''${class%/*}/authorized"
            [ "$1" = 0 ] || basename "''${class%/*}" > /sys/bus/usb/drivers_probe
          done
        }
        touch /run/setup-stick-wanted
        # Perhaps it is plugged in already.
        sticks 1
        stick=/dev/disk/by-label/SANATORIUM
        echo "waiting for the setup stick"
        until [ -e "$stick" ]; do sleep 1; done
        mkdir -p /run/stick
        mount -t vfat -o ro,nosuid,nodev,noexec "$stick" /run/stick
        install -m 0600 /run/stick/token ${kept}/token.new
        sync -f ${kept}
        mv ${kept}/token.new ${kept}/token
        umount /run/stick
        rm /run/setup-stick-wanted
        sticks 0
        echo "this computer is set up"
      '';
    };

    # ---- The disk ----

    # It may be a USB drive.
    boot.initrd.availableKernelModules = [ "usb_storage" "uas" ];

    # The system cannot be changed: it checks itself (dm-verity), and the rest is in memory.
    fileSystems."/" = { fsType = "tmpfs"; options = [ "mode=0755" ]; };
    boot.loader.grub.enable = false;
    system.activationScripts.usrbinenv = lib.mkForce "";
    image.repart = {
      enable = true;
      name = "staff-computer";
      mkfsOptions.erofs = [ "-zlz4hc" "-C65536" ];
      verityStore.enable = true;
      verityStore.ukiPath = "/EFI/BOOT/BOOT${lib.toUpper config.nixpkgs.hostPlatform.efiArch}.EFI";
      partitions.${config.image.repart.verityStore.partitionIds.esp}.repartConfig = {
        Type = "esp";
        Format = "vfat";
        SizeMinBytes = "256M";
      };
    };

    # What is kept: made at the first start, and opened by this computer's own chip (TPM) alone.
    systemd.repart.enable = true;
    systemd.repart.partitions."50-kept" = {
      Type = "linux-generic";
      Label = "kept";
      Format = "ext4";
      Encrypt = "tpm2";
      SizeMinBytes = "256M";
      SizeMaxBytes = "1G";
    };
    systemd.services.systemd-repart.path = [ pkgs.e2fsprogs ];
    environment.etc.crypttab.text = ''
      kept /dev/disk/by-partlabel/kept - tpm2-device=auto,headless=true
    '';
    fileSystems.${kept} = {
      device = "/dev/mapper/kept";
      fsType = "ext4";
      options = [ "nofail" "nosuid" "nodev" "noexec" ];
    };
  };
}
