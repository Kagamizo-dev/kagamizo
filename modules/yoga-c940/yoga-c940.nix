# Lenovo Yoga C940-14IIL, three ways:
#
#   nixosConfigurations.yoga-c940   the live USB: a hybrid UEFI ISO with the
#       niri desktop, root in RAM (./_live.nix). The yoga-c940 workflow
#       builds it, boots it under QEMU and publishes it.
#       nix build .#yoga-c940-iso  ->  result/iso/*.iso
#   nixosConfigurations.yoga        the workstation, installed on the laptop's
#       own encrypted drive (./_workstation.nix): terminal, editor, browser,
#       Proton, the agent harness. It follows the repository from our cache.
#   nixosConfigurations.yoga-installer   a small stick that installs it
#       (./_installer.nix, ./_install): it erases the internal drive, asks
#       for the drive's passphrase, and installs `yoga` from the cache.
#       nix build .#yoga-installer-iso
{
  inputs,
  self,
  config,
  withSystem,
  ...
}:
let
  top = config;
  workstation = self.nixosConfigurations.yoga.config;
  portable = self.nixosConfigurations.yoga-portable.config;
  # The workstation (./_workstation.nix) on one drive.
  workstationOn =
    name: drive:
    inputs.nixpkgs.lib.nixosSystem {
      modules = [
        inputs.disko.nixosModules.disko
        ./_nixos.nix
        (withSystem "x86_64-linux" (
          { config, ... }:
          import ./_workstation.nix {
            cache = { inherit (top.cache) host publicKey; };
            inherit (top.hetzner.host) flake;
            opencodeConfig = config.packages.opencode-config;
            inherit (config.packages) secretspec;
            inherit name drive;
          }
        ))
      ]
      ++ (with self.nixosModules; [
        tools
        tmux
      ]);
    };
in
{
  flake.nixosConfigurations = {
    yoga-c940 = inputs.nixpkgs.lib.nixosSystem {
      modules = [
        ./_nixos.nix
        ./_live.nix
        # The Kagamizo shell is the session (modules/shell).
        (withSystem "x86_64-linux" (
          { config, ... }:
          import ../shell/_nixos.nix {
            shell = config.packages.kagamizo-shell;
            target = "yoga-c940";
          }
        ))
        # The logistics CLI on the PATH (modules/logistics).
        (withSystem "x86_64-linux" (
          { config, ... }:
          {
            environment.systemPackages = [ config.packages.logistics ];
          }
        ))
        # Its runtimes: Windows and aarch64 programs (modules/shell).
        (config.shell.runtimeModule "yoga-c940")
        # Its reverse-engineering workbench (modules/rea).
        (config.rea.workbenchModule "yoga-c940")
        # Its scanners, for our own surfaces (modules/security).
        (config.security.toolsModule "yoga-c940")
      ]
      ++ (with self.nixosModules; [
        tools
        tmux
        desktop
        welcome
        setup
      ]);
    };

    yoga = workstationOn "yoga" {
      name = "main";
      device = "/dev/nvme0n1";
      portable = false;
    };
    # The same system on a drive that travels. The installer points
    # /dev/yoga-target at the drive chosen, which is never the laptop's own.
    yoga-portable = workstationOn "yoga-portable" {
      name = "portable";
      device = "/dev/yoga-target";
      portable = true;
    };
    yoga-installer = inputs.nixpkgs.lib.nixosSystem {
      modules = [
        ./_nixos.nix
        (withSystem "x86_64-linux" (
          { config, ... }:
          import ./_installer.nix {
            plan = config.packages.yoga-install.YOGA_INSTALL;
            install = config.packages.yoga-install;
            layout = workstation.system.build.diskoScript;
            portableLayout = portable.system.build.diskoScript;
          }
        ))
      ];
    };

  };

  perSystem =
    { pkgs, ... }:
    {
      packages = {
        yoga-c940-iso = self.nixosConfigurations.yoga-c940.config.system.build.isoImage;
        yoga-installer-iso = self.nixosConfigurations.yoga-installer.config.system.build.isoImage;
        yoga-install = pkgs.rustPlatform.buildRustPackage {
          pname = "yoga-install";
          version = "0.1.0";
          src = ./_install;
          cargoLock.lockFile = ./_install/Cargo.lock;
          # The system is named by its store path only: the stick does not
          # carry it, the cache does.
          YOGA_INSTALL = pkgs.writeText "yoga-install.json" (
            builtins.toJSON {
              disk = workstation.disko.devices.disk.main.device;
              layout = "${workstation.system.build.diskoScript}";
              system = builtins.unsafeDiscardStringContext "${workstation.system.build.toplevel}";
              # The same system for a drive that travels: its layout is
              # written to wherever `target` points.
              portable = {
                target = portable.disko.devices.disk.portable.device;
                layout = "${portable.system.build.diskoScript}";
                system = builtins.unsafeDiscardStringContext "${portable.system.build.toplevel}";
              };
              substituter = "https://${top.cache.host}";
              key = top.cache.publicKey;
              inherit (top.cache) host;
            }
          );
          meta.mainProgram = "yoga-install";
        };
      };
    };
}
