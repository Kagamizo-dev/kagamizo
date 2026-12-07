# The stick that installs the workstation (./_workstation.nix) on the Yoga's
# own drive. It is small: it carries the installer and the layout script,
# not the system, which it fetches from our cache by its pinned store path.
#
# On its first console `yoga-install` (./_install) starts by itself, with a
# choice and no erasing: install on an external drive (the laptop's own is
# not touched), install inside the laptop, or look at the drives. Either
# install waits for the network (opening the Wi-Fi chooser), asks for the
# word ERASE for that drive, lays it out (asking for its passphrase),
# installs, and restarts. It also offers a terminal, and an agent on the
# machine itself (Proton Pass sign-in by a code, then the harness). The
# second console is a signed-in terminal too.
{
  plan, # the installer's plan, as a file (yoga-c940.nix)
  install, # yoga-install
  layout, # disko's script for the workstation's declared drive
  portableLayout, # and for the drive that travels
  opencodeConfig, # ../openrouter/opencode.nix
  secretspec,
  pass-cli,
}:
{
  lib,
  pkgs,
  config,
  modulesPath,
  ...
}:
{
  imports = [ (modulesPath + "/installer/cd-dvd/installation-cd-minimal.nix") ];

  # The network is left exactly as NixOS's installer sets it: NetworkManager,
  # which gets its Wi-Fi from the supplicant it switches on itself. Turning
  # that supplicant off here, as this file once did, left the laptop with
  # no Wi-Fi at all (the owner's first run, 2026-12-06).
  networking.hostName = "yoga-installer";
  # The declared drive is ext4, vfat and LUKS: no ZFS in the image.
  boot.supportedFilesystems.zfs = lib.mkForce false;
  isoImage.edition = lib.mkForce "yoga-inst";
  image.baseName = lib.mkForce "yoga-installer";
  # The agent's harness and its way to its key, and the tools a terminal
  # on a machine that will not install wants: the drives' own health
  # records, and the partition tools.
  environment = {
    etc = {
      "yoga-install.json".source = plan;
      "yoga-layout".source = layout;
      "yoga-portable-layout".source = portableLayout;
    };
    variables = {
      OPENCODE_CONFIG = "${opencodeConfig}";
      PROTON_PASS_KEY_PROVIDER = "fs";
    };
    systemPackages = [
      install
      config.system.build.nixos-install
      pkgs.cryptsetup
      pkgs.opencode
      secretspec
      pass-cli
      pkgs.nvme-cli
      pkgs.smartmontools
      pkgs.gptfdisk
      pkgs.mdadm
      pkgs.pciutils
      pkgs.usbutils
      pkgs.ripgrep
    ];
  };

  systemd.services.yoga-install = {
    description = "Install the Kagamizo workstation on this laptop";
    wantedBy = [ "multi-user.target" ];
    after = [
      "NetworkManager.service"
      "systemd-user-sessions.service"
    ];
    conflicts = [ "getty@tty1.service" ];
    path = [
      config.system.build.nixos-install
      pkgs.networkmanager
      pkgs.cryptsetup
      pkgs.systemd
      pkgs.nix
      pkgs.util-linux
      pkgs.pciutils
      pkgs.usbutils
      pkgs.nvme-cli
      pkgs.kmod
      pkgs.mdadm
      pkgs.bashInteractive
      pkgs.tmux
      pkgs.procps
      pkgs.qrencode
      pkgs.opencode
      secretspec
      pass-cli
      "/run/current-system/sw"
    ];
    environment = {
      HOME = "/root";
      OPENCODE_CONFIG = "${opencodeConfig}";
      PROTON_PASS_KEY_PROVIDER = "fs";
    };
    serviceConfig = {
      Type = "idle";
      ExecStart = lib.getExe install;
      StandardInput = "tty";
      StandardOutput = "tty";
      StandardError = "tty";
      TTYPath = "/dev/tty1";
      TTYReset = true;
      TTYVHangup = true;
    };
  };
}
