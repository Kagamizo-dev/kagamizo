# Steam: Valve's game client, the Linux gaming tuning (_nixos.nix), and a
# standalone optimized NixOS profile (_profile.nix) with a fast VM variant.
#
#   nixosConfigurations.steam-profile   the profile (X11 + LightDM straight
#                                       into Steam Big Picture), with the
#                                       optimized VM as its vmVariant
#   nix run .#steam-vm                  boot that VM in a QEMU window from
#                                       this terminal: KVM, direct kernel boot,
#                                       root in RAM, host store over 9p,
#                                       virtio-gl with a virtio-vga fallback;
#                                       under the steam secretspec profile,
#                                       so it opens on the owner's Steam login
#   nix run .#steam-vm-boot             the same headless boot test, printing
#                                       the milliseconds to graphical.target
#   checks.steam-profile                Lean decides the profile is tuned and
#                                       the VM fast
#   checks.steam-vm                     the launcher crate's tests
{
  lib,
  config,
  self,
  inputs,
  withSystem,
  ...
}:
let
  inherit (lib) mkOption types;
  cfg = config.steam;
  top = config;
  b = lib.boolToString;
in
{
  options.steam.vm = {
    memoryMb = mkOption {
      type = types.ints.between 2048 32768;
      default = 8192;
      description = "Guest memory in MB for the Steam profile VM.";
    };
    cores = mkOption {
      type = types.ints.between 1 16;
      default = 4;
      description = "Virtual CPUs for the Steam profile VM.";
    };
    gpu = mkOption {
      type = types.enum [
        "virtio-gl"
        "virtio"
      ];
      default = "virtio-gl";
      description = "QEMU GPU device; virtio-gl falls back to virtio if the windowed launch cannot use OpenGL.";
    };
    homeGb = mkOption {
      type = types.ints.between 4 512;
      default = 32;
      description = "Size of the sparse ext4 home disk (GB) holding Steam's data directory across VM boots.";
    };
  };

  config = {
    flake.nixosModules.steam = ./_nixos.nix;

    flake.nixosConfigurations.steam-profile = inputs.nixpkgs.lib.nixosSystem {
      modules = [
        (withSystem "x86_64-linux" (
          { config, ... }:
          import ./_profile.nix {
            steamSession = config.packages.steam-session;
          }
        ))
        (withSystem "x86_64-linux" (
          { config, ... }:
          {
            # The VM variant: the profile itself is the same system, only the
            # storage and devices differ. `nixos-rebuild build-vm` works on the
            # profile too, while `steam-vm` boots it directly without the
            # generated shell script.
            virtualisation.vmVariant = {
              virtualisation = {
                memorySize = cfg.vm.memoryMb;
                cores = cfg.vm.cores;
                graphics = true;
                # /home is a real ext4 disk image on the host (mounted as
                # virtio-steam-home), not 9p or tmpfs: Steam's update and
                # steamwebhelper need fast POSIX file semantics and its
                # bubblewrap hides /tmp behind a private tmpfs.
                fileSystems.${top.paths.runState.steam-home.path} = lib.mkForce {
                  device = top.paths.runState.steam-home-device.path;
                  fsType = "ext4";
                  neededForBoot = true;
                  options = [ "rw" ];
                };
                resolution = {
                  x = 1920;
                  y = 1080;
                };
                useBootLoader = false;
                directBoot.enable = true;
                diskImage = null;
                useDefaultFilesystems = true;
                mountHostNixStore = true;
                writableStore = false;
                msize = 65536;
                nixStore9pCache = "loose";
                qemu.forceAccel = true;
                qemu.guestAgent.enable = false;
              };
              networking.hostName = lib.mkForce "steam-vm";
              systemd.services.NetworkManager-wait-online.enable = false;
              services.udisks2.enable = lib.mkForce false;
              services.fwupd.enable = lib.mkForce false;
              boot.kernelParams = [ "loglevel=3" ];
            };
          }
        ))
      ];
    };

    perSystem =
      { pkgs, config, ... }:
      let
        profile = self.nixosConfigurations.steam-profile.config;
        vm = profile.virtualisation.vmVariant;
        vmToplevel = vm.system.build.toplevel;
        regInfo = pkgs.closureInfo { rootPaths = [ vmToplevel ]; };
        initrd = "${vm.system.build.initialRamdisk}/${vm.system.boot.loader.initrdFile}";
        # The crate builds three binaries from one source; every derivation
        # gets the same baked constants so each compiles the whole crate.
        common = {
          STEAM_CLIENT = "${profile.programs.steam.package}/bin/steam";
          STEAM_LOGIN_DIR = top.paths.runState.steam-guest-login.path;
          STEAM_KVM = top.paths.runState.kvm.path;
          STEAM_GOVERNANCE = "${config.packages.governance-authorize}/bin/governance-authorize";
          STEAM_SECRETSPEC = "${config.packages.secretspec}/bin/secretspec";
          STEAM_SPEC = "${config.packages.secretspec-toml}";
          STEAM_SECRET_PROFILE = "steam";
          STEAM_ACCOUNT = "steam-mirazo";
        };
        hasPkg =
          c: name:
          lib.any (p: lib.getName p == name) (c.environment.systemPackages ++ c.programs.steam.extraPackages);
        launcher =
          (pkgs.rustPlatform.buildRustPackage (
            {
              pname = "steam-profile";
              version = "0.1.0";
              src = ./_src;
              cargoLock.lockFile = ./_src/Cargo.lock;
              STEAM_VM_QEMU = "${pkgs.qemu_kvm}/bin/qemu-system-x86_64";
              STEAM_VM_TOPLEVEL = "${vmToplevel}";
              STEAM_VM_INITRD = initrd;
              STEAM_VM_REGINFO = "${regInfo}";
              STEAM_VM_NAME = vm.system.name;
              STEAM_VM_MEMORY_MB = toString cfg.vm.memoryMb;
              STEAM_VM_CORES = toString cfg.vm.cores;
              STEAM_VM_GPU = cfg.vm.gpu;
              STEAM_VM_HOME_GB = toString cfg.vm.homeGb;
              STEAM_VM_MKFS_EXT4 = "${pkgs.e2fsprogs}/bin/mkfs.ext4";
              STEAM_VM_STATE_DIR = top.paths.runState.steam-state.path;
              STEAM_VM_HOME_IMAGE = top.paths.runState.steam-home-image.path;
              STEAM_VM_WORK_DIR = top.paths.runState.steam-work.path;
              STEAM_VM_XCHG_DIR = top.paths.runState.steam-guest-xchg.path;
              STEAM_VM_SHARED_DIR = top.paths.runState.steam-guest-shared.path;
              STEAM_KVM = top.paths.runState.kvm.path;
              STEAM_LOGIN_DIR = top.paths.runState.steam-guest-login.path;
              STEAM_VM_SECRETSPEC = "${config.packages.secretspec}/bin/secretspec";
              STEAM_VM_SPEC = "${config.packages.secretspec-toml}";
              STEAM_VM_GOVERNANCE = "${config.packages.governance-authorize}/bin/governance-authorize";
              STEAM_VM_SECRET_PROFILE = "steam";
              STEAM_VM_ACCOUNT = "steam-mirazo";
              # The crate's unit tests are checks.steam-vm.
              doCheck = false;
            }
            // common
          )).overrideAttrs
            (old: {
              meta = (old.meta or { }) // {
                mainProgram = "steam-vm";
                description = "Launcher and boot benchmark for the optimized Steam NixOS VM";
              };
            });
        steamSession =
          (pkgs.rustPlatform.buildRustPackage (
            {
              pname = "steam-session";
              version = "0.1.0";
              src = ./_src;
              cargoLock.lockFile = ./_src/Cargo.lock;
              STEAM_LOGIN_DIR = top.paths.runState.steam-guest-login.path;
              doCheck = false;
            }
            // common
          )).overrideAttrs
            (old: {
              meta = (old.meta or { }) // {
                mainProgram = "steam-session";
                description = "Guest session wrapper for the Steam profile";
              };
            });
        # Steam as an app on a host that imports modules/steam: the same login
        # flow as the VM, no QEMU and no passthrough.
        hostApp =
          (pkgs.rustPlatform.buildRustPackage (
            {
              pname = "steam-host";
              version = "0.1.0";
              src = ./_src;
              cargoLock.lockFile = ./_src/Cargo.lock;
              STEAM_CLIENT = "${profile.programs.steam.package}/bin/steam";
              STEAM_LOGIN_DIR = top.paths.runState.steam-guest-login.path;
              STEAM_GOVERNANCE = "${config.packages.governance-authorize}/bin/governance-authorize";
              STEAM_SECRETSPEC = "${config.packages.secretspec}/bin/secretspec";
              STEAM_SPEC = "${config.packages.secretspec-toml}";
              STEAM_SECRET_PROFILE = "steam";
              STEAM_ACCOUNT = "steam-mirazo";
              doCheck = false;
            }
            // common
          )).overrideAttrs
            (old: {
              meta = (old.meta or { }) // {
                mainProgram = "steam";
                description = "Steam as an app on the host, signed in from Proton Pass";
              };
            });
      in
      {
        packages.steam-vm = launcher;
        packages.steam-session = steamSession;
        packages.steam = hostApp;

        apps = {
          steam = {
            type = "app";
            program = "${hostApp}/bin/steam";
          };
          steam-vm = {
            type = "app";
            program = "${launcher}/bin/steam-vm";
          };
          steam-vm-boot = {
            type = "app";
            program = "${launcher}/bin/steam-vm-boot";
          };
        };

        checks = {
          steam-vm =
            (launcher.overrideAttrs (_: {
              doCheck = true;
            })).overrideAttrs
              {
                pname = "steam-profile-tests";
              };

          steam-profile = config.kagamizo.leanCheck {
            name = "steam-profile";
            source = ./_lean/Steam.lean;
            facts = ''

              namespace Kagamizo.Steam

              def profile : Tuning := {
                steam := ${b profile.programs.steam.enable},
                gamescope := ${b profile.programs.steam.gamescopeSession.enable},
                gamemode := ${b profile.programs.gamemode.enable},
                mangohud := ${b (hasPkg profile "mangohud")},
                protontricks := ${b (hasPkg profile "protontricks")},
                graphics32 := ${b (profile.hardware.graphics.enable && profile.hardware.graphics.enable32Bit)},
                bigPicture := ${b (profile.services.displayManager.defaultSession == "steam-bigpicture")},
                swappiness := ${toString profile.boot.kernel.sysctl."vm.swappiness"},
                maxMapCount := ${toString profile.boot.kernel.sysctl."vm.max_map_count"},
                splitLockOff := ${b (builtins.elem "split_lock_detect=off" profile.boot.kernelParams)}
              }

              def vm : Vm := {
                directBoot := ${b vm.virtualisation.directBoot.enable},
                hostStore := ${b vm.virtualisation.mountHostNixStore},
                rootTmpfs := ${b (vm.virtualisation.diskImage == null)},
                writableStore := ${b vm.virtualisation.writableStore},
                forceAccel := ${b vm.virtualisation.qemu.forceAccel},
                guestAgent := ${b vm.virtualisation.qemu.guestAgent.enable},
                memoryMb := ${toString vm.virtualisation.memorySize},
                cores := ${toString vm.virtualisation.cores},
                graphics := ${b vm.virtualisation.graphics}
              }

              theorem profile_tuned : Tuning.complete profile = true := by decide +kernel
              theorem vm_fast : Vm.fast vm = true := by decide +kernel

              end Kagamizo.Steam
            '';
          };
        };
      };
  };
}
