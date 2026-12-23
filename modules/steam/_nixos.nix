# Steam and the common Linux gaming-box tuning. Imported by the Yoga image,
# the workstation (../yoga-c940) and the dedicated Steam profile (./_profile.nix).
{ lib, pkgs, ... }:
{
  # Steam's client is unfreeRedistributable in nixpkgs; admit it by name and
  # nothing else.
  nixpkgs.config.allowUnfreePredicate =
    pkg:
    builtins.elem (lib.getName pkg) [
      "steam"
      "steam-unwrapped"
    ];

  programs.steam = {
    enable = true;
    gamescopeSession.enable = true;
    remotePlay.openFirewall = true;
    dedicatedServer.openFirewall = true;
    localNetworkGameTransfers.openFirewall = true;
    # MangoHud inside Steam's runtime too, not only on the host PATH.
    extraPackages = [ pkgs.mangohud ];
  };

  programs.gamemode.enable = true;

  # Some Proton titles need 32-bit Vulkan/GL libraries.
  hardware.graphics.enable = true;
  hardware.graphics.enable32Bit = true;

  environment.systemPackages = with pkgs; [
    gamescope
    mangohud
    protontricks
  ];

  # Keep the kernel from paging game memory out too eagerly, and give Proton
  # titles the high mmap count they expect (the Steam Deck's own value).
  boot.kernel.sysctl = {
    "vm.swappiness" = 10;
    "vm.max_map_count" = 2147483642;
  };

  # split-lock detection causes stutter on some game engines; no watchdog
  # timer is needed on a machine whose time is right at boot.
  boot.kernelParams = [
    "split_lock_detect=off"
    "nowatchdog"
  ];
}
