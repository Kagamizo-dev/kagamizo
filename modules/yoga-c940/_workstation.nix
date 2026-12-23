# The Yoga as a workstation: one description, installed in two places (the
# owner's decisions, 2026-12-04 and 12-06).
#
#   where          `yoga-portable` on an external drive, beside whatever
#                  the laptop's own drive holds, which it never writes to;
#                  `yoga` on the laptop's own drive, once what was on it has
#                  been saved. They differ only in the drive (./yoga-c940.nix).
#   the drive      a boot partition, and the rest encrypted (LUKS), opened
#                  with a passphrase at power-on. That passphrase is the
#                  only lock.
#   the desktop    GNOME, the most settled desktop there is, so that Wi-Fi,
#                  Bluetooth, displays, sound, power, files and drives are
#                  all done by clicking. GDM, its own login screen, signs
#                  `user` in by itself. A second, tiling session (Hyprland)
#                  is in the login screen's session menu.
#   the account    `user`, whose password starts empty and is set in
#                  Settings; sudo asks for none.
#   the Windows    Files and Disks open an NTFS or BitLocker partition
#   drive          (BitLocker with its recovery key), to copy from it.
#   updates        daily, the configuration the followed branch declares,
#                  from our own cache. It never restarts by itself.
#   the tools      tmux on Ctrl-a (../tmux) with the Pi harness, Neovim,
#                  Firefox stripped of its services and opening the shell's
#                  site, Proton's VPN, pass-cli and secretspec, and OpenCode
#                  as the agent harness.
{
  cache, # { host; publicKey; }
  flake, # the flake followed, "github:owner/repo/branch"
  opencodeConfig, # ../openrouter/opencode.nix
  secretspec,
  name, # the configuration's own name, which it follows
  drive, # { name; device; portable; }: the one drive it lives on
}:
{ pkgs, lib, ... }:
{
  disko.devices.disk.${drive.name} = {
    type = "disk";
    inherit (drive) device;
    content = {
      type = "gpt";
      partitions = {
        esp = {
          size = "1G";
          type = "EF00";
          content = {
            type = "filesystem";
            format = "vfat";
            mountpoint = "/boot";
            mountOptions = [ "umask=0077" ];
          };
        };
        system = {
          size = "100%";
          content = {
            type = "luks";
            name = "system";
            # The passphrase is asked for at install and at every power-on.
            askPassword = true;
            settings.allowDiscards = true;
            content = {
              type = "filesystem";
              format = "ext4";
              mountpoint = "/";
            };
          };
        };
      };
    };
  };

  boot = {
    loader = {
      systemd-boot.enable = true;
      systemd-boot.configurationLimit = 10;
      # A drive that travels starts from the fallback path every firmware
      # looks for, and leaves the laptop's own boot entries alone.
      efi.canTouchEfiVariables = !drive.portable;
    };
    # To start from the laptop's own drive in either firmware mode (VMD),
    # from a drive on USB (uas is the fast way such drives speak), and to
    # take the passphrase from a keyboard on USB as well as the built-in.
    initrd.availableKernelModules = [
      "nvme"
      "vmd"
      "ahci"
      "xhci_pci"
      "thunderbolt"
      "usb_storage"
      "uas"
      "sd_mod"
      "usbhid"
      "hid_generic"
    ];
    kernelModules = [ "kvm-intel" ];
    # A Windows partition can be opened and copied from.
    supportedFilesystems = [ "ntfs" ];
  };

  # GNOME with its own login screen, signed in by itself; Hyprland beside it.
  services = {
    displayManager = {
      gdm.enable = true;
      autoLogin = {
        enable = true;
        user = "user";
      };
    };
    desktopManager.gnome.enable = true;
    # The second console is a terminal, signed in: the way in when the
    # desktop does not start.
    getty.autologinUser = "user";
  };
  # GDM signs in before the first console is its own (nixpkgs' known race).
  systemd.services = {
    "getty@tty1".enable = false;
    "autovt@tty1".enable = false;
  };
  programs.hyprland.enable = true;
  # What GNOME brings that this machine has no use for.
  environment.gnome.excludePackages = [
    pkgs.gnome-tour
    pkgs.gnome-maps
    pkgs.gnome-weather
    pkgs.gnome-contacts
    pkgs.gnome-music
    pkgs.gnome-software
    pkgs.epiphany
    pkgs.geary
    pkgs.totem
    pkgs.yelp
    pkgs.simple-scan
  ];
  # Empty until it is set in Settings; the drive's passphrase is the lock.
  users.users.user.initialHashedPassword = "";
  networking.networkmanager.enable = true;
  # No time zone is assumed: it is set in Settings (or found by itself).
  time.timeZone = lib.mkForce null;

  # Every firmware file the kernel may ask for, not a list of ours.
  hardware = {
    enableRedistributableFirmware = true;
    # Video decoded by the graphics chip, and the screen turning with the lid.
    graphics.extraPackages = [ pkgs.intel-media-driver ];
    sensor.iio.enable = true;
  };
  services.thermald.enable = true;
  services.fwupd.enable = true;
  services.fstrim.enable = true;

  nix.settings = {
    experimental-features = [
      "nix-command"
      "flakes"
    ];
    extra-substituters = [ "https://${cache.host}" ];
    extra-trusted-public-keys = [ cache.publicKey ];
    trusted-users = [ "user" ];
  };
  zramSwap.enable = true;

  system.autoUpgrade = {
    enable = true;
    flake = "${flake}#${name}";
    dates = "daily";
    allowReboot = false;
  };

  programs = {
    neovim = {
      enable = true;
      defaultEditor = true;
      viAlias = true;
      vimAlias = true;
    };
    firefox.enable = true;
    firefox.policies = {
      DisableTelemetry = true;
      DisableFirefoxStudies = true;
      DontCheckDefaultBrowser = true;
      OverrideFirstRunPage = "";
      DisablePocket = true;
      DisableFirefoxAccounts = true;
      DisableFormHistory = true;
      DisableSetDesktopBackground = true;
      DisplayBookmarksToolbar = "never";
      OfferToSaveLogins = false;
      PasswordManagerEnabled = false;
      NoDefaultBookmarks = true;
      SearchSuggestEnabled = false;
      EnableTrackingProtection = {
        Value = true;
        Locked = true;
        Cryptomining = true;
        Fingerprinting = true;
      };
      FirefoxHome = {
        Search = true;
        TopSites = false;
        SponsoredTopSites = false;
        Highlights = false;
        Pocket = false;
        SponsoredPocket = false;
        Snippets = false;
        Locked = true;
      };
      UserMessaging = {
        ExtensionRecommendations = false;
        FeatureRecommendations = false;
        SkipOnboarding = true;
        MoreFromMozilla = false;
      };
      Homepage = {
        URL = "https://os.jingzo.org/next/";
        StartPage = "homepage";
      };
      # The three add-ons, from Mozilla's own listing: the ad blocker and
      # Proton's password manager and VPN.
      ExtensionSettings = {
        "uBlock0@raymondhill.net" = {
          installation_mode = "force_installed";
          install_url = "https://addons.mozilla.org/firefox/downloads/latest/ublock-origin/latest.xpi";
        };
        "78272b6fa58f4a1abaac99321d503a20@proton.me" = {
          installation_mode = "normal_installed";
          install_url = "https://addons.mozilla.org/firefox/downloads/latest/proton-pass/latest.xpi";
        };
        "vpn@proton.ch" = {
          installation_mode = "normal_installed";
          install_url = "https://addons.mozilla.org/firefox/downloads/latest/proton-vpn-firefox-extension/latest.xpi";
        };
      };
    };
  };

  environment = {
    variables.OPENCODE_CONFIG = "${opencodeConfig}";
    systemPackages = [
      pkgs.proton-vpn
      pkgs.opencode
      pkgs.pi-coding-agent
      secretspec
      pkgs.ripgrep
      pkgs.fd
      pkgs.jq
      pkgs.gh
      pkgs.unzip
      pkgs.wl-clipboard
      pkgs.kitty # the tiling session's terminal
      pkgs.ntfs3g
    ];
  };
}
