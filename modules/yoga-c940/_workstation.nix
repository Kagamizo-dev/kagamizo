# The Yoga as a workstation, installed on its own drive (the owner's
# decision, 2026-12-04: erase Windows, encrypt the drive, no greeter to
# break, most work in the terminal, one browser).
#
#   the drive      one NVMe: a boot partition, and the rest encrypted (LUKS),
#                  opened with a passphrase at power-on. That passphrase is
#                  the only lock: the session then starts by itself.
#   the session    greetd starts niri for `user` with no prompt (../desktop);
#                  if the session ends, a plain text greeter offers it again.
#                  The second console (Ctrl-Alt-F2) is always a terminal,
#                  signed in, for when the desktop does not come up.
#   updates        the laptop follows the repository as the host does: daily
#                  it switches to the configuration the followed branch
#                  declares, downloading what CI built from our own cache.
#                  It never reboots by itself.
#   the tools      tmux on Ctrl-a (../tmux), Neovim as the editor, Firefox
#                  stripped of its services and opening the shell's site,
#                  Proton's VPN, pass-cli and secretspec for every secret,
#                  and OpenCode as the agent harness.
{
  cache, # { host; publicKey; }
  flake, # the flake followed, "github:owner/repo/branch"
  opencodeConfig, # ../openrouter/opencode.nix
  secretspec,
}:
{ pkgs, ... }:
{
  disko.devices.disk.main = {
    type = "disk";
    device = "/dev/nvme0n1";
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
      efi.canTouchEfiVariables = true;
    };
    initrd.availableKernelModules = [
      "nvme"
      "xhci_pci"
      "usb_storage"
      "sd_mod"
    ];
    kernelModules = [ "kvm-intel" ];
  };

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
    flake = "${flake}#yoga";
    dates = "daily";
    allowReboot = false;
  };

  # The second console is a terminal, signed in: the way in when the desktop
  # does not start.
  services.getty.autologinUser = "user";

  programs = {
    neovim = {
      enable = true;
      defaultEditor = true;
      viAlias = true;
      vimAlias = true;
    };
    firefox.policies = {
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
      secretspec
      pkgs.ripgrep
      pkgs.fd
      pkgs.jq
      pkgs.gh
      pkgs.unzip
      pkgs.wl-clipboard
    ];
  };
}
