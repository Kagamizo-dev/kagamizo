# What makes a machine the installer stick, apart from being an ISO: the
# installer on the first console, the tools it and a terminal use, the
# agent's harness and its way to its key. ./_installer.nix puts this on
# the ISO; ./_test.nix runs the same thing in a virtual machine.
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
  ...
}:
{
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
