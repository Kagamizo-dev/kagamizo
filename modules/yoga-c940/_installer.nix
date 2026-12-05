# The stick that installs the workstation (./_workstation.nix) on the Yoga's
# own drive. It is small: it carries the installer and the layout script,
# not the system, which it fetches from our cache by its pinned store path.
#
# On its first console `yoga-install` (./_install) starts by itself: it
# finds the drive, waits for the network (opening the Wi-Fi chooser), asks
# for the word ERASE, lays the drive out (asking for its passphrase),
# installs, and restarts. The second console is a signed-in terminal.
{
  plan, # the installer's plan, as a file (yoga-c940.nix)
  install, # yoga-install
  layout, # disko's script for the workstation's declared drive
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

  networking = {
    hostName = "yoga-installer";
    # One way to join a network, the chooser the installer opens.
    wireless.enable = lib.mkForce false;
    networkmanager.enable = true;
  };
  # The declared drive is ext4, vfat and LUKS: no ZFS in the image.
  boot.supportedFilesystems.zfs = lib.mkForce false;
  isoImage.edition = lib.mkForce "yoga-inst";
  image.baseName = lib.mkForce "yoga-installer";
  environment.etc = {
    "yoga-install.json".source = plan;
    "yoga-layout".source = layout;
  };

  environment.systemPackages = [
    install
    config.system.build.nixos-install
    pkgs.cryptsetup
  ];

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
    ];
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
