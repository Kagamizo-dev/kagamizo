# The Steam profile: a whole NixOS system whose only session is Steam Big
# Picture, declared by modules/steam/steam.nix as nixosConfigurations.steam-profile.
# Its VM variant (the same profile, booted directly in QEMU by the steam-vm
# launcher) is what the owner tests from a kitty terminal before installing it.
# `steamSession` is the guest wrapper binary: it reads the login fields the
# launcher hands over as fw_cfg system credentials (if any) and starts Steam.
{ steamSession }:
{
  config,
  lib,
  pkgs,
  ...
}:
let
  steam = config.programs.steam.package;
  # LightDM runs this as the X session: no window manager or desktop around
  # Steam, just Big Picture on the full screen.
  steam-bigpicture =
    (pkgs.writeTextDir "share/xsessions/steam-bigpicture.desktop" ''
      [Desktop Entry]
      Name=Steam Big Picture
      Comment=Steam in Big Picture mode
      Exec=${steamSession}/bin/steam-session ${steam}/bin/steam -tenfoot -pipewire-dmabuf
      Type=Application
    '').overrideAttrs
      (_: {
        passthru.providedSessions = [ "steam-bigpicture" ];
      });
in
{
  imports = [ ./_nixos.nix ];

  nixpkgs.hostPlatform = lib.mkDefault "x86_64-linux";
  networking.hostName = lib.mkDefault "steam-profile";
  time.timeZone = "UTC";
  system.stateVersion = "26.05";

  users.users.user = {
    isNormalUser = true;
    extraGroups = [
      "wheel"
      "networkmanager"
      "video"
      "audio"
      "render"
      "input"
    ];
    initialHashedPassword = "";
  };
  security.sudo.wheelNeedsPassword = false;

  hardware = {
    enableRedistributableFirmware = true;
    graphics.enable = true;
    graphics.enable32Bit = true;
  };

  # X11 + LightDM, greeterless, auto-logging `user` straight into Steam Big
  # Picture. The gamescope Wayland session from _nixos.nix stays installed
  # alongside it for a display manager that offers a chooser.
  services = {
    xserver = {
      enable = true;
      videoDrivers = [ "modesetting" ];
      displayManager.lightdm = {
        enable = true;
        greeter.enable = false;
      };
    };
    displayManager = {
      autoLogin = {
        enable = true;
        user = "user";
      };
      defaultSession = "steam-bigpicture";
      sessionPackages = [ steam-bigpicture ];
    };
    getty.autologinUser = "user";
    pipewire = {
      enable = true;
      alsa.enable = true;
      pulse.enable = true;
    };
    # Keep the profile lean and quick to start: no speech or disk daemons.
    speechd.enable = lib.mkForce false;
    fwupd.enable = false;
    udisks2.enable = false;
  };

  networking.networkmanager.enable = true;

  # The host launcher passes the Proton Pass Steam login as QEMU fw_cfg
  # system credentials; this oneshot copies them into a private tmpfs file
  # for the session. Without them (e.g. the CI boot test) it is a no-op and
  # Steam shows its normal sign-in screen.
  systemd.services.steam-profile-login = {
    description = "Hand the Steam login to the Steam session";
    wantedBy = [ "graphical.target" ];
    after = [ "local-fs.target" ];
    before = [
      "display-manager.service"
      "lightdm.service"
    ];
    serviceConfig = {
      Type = "oneshot";
      RemainAfterExit = true;
      User = "user";
      RuntimeDirectory = "steam-login";
      RuntimeDirectoryMode = "0700";
      LoadCredential = [
        "steam-account"
        "steam-password"
      ];
      ExecStart = "${steamSession}/bin/steam-session --store";
    };
  };
  systemd.services.NetworkManager-wait-online.enable = false;

  # Keep the profile lean and quick to start: no docs or channel; the guest
  # agent is off in the VM variant below.
  documentation.nixos.enable = false;
  nix.channel.enable = false;
  nixpkgs.flake = {
    setNixPath = false;
    setFlakeRegistry = false;
  };

  boot.tmp.useTmpfs = true;
  environment.systemPackages = [ pkgs.xrandr ];
}
