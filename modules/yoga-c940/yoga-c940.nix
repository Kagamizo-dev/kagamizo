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
#       (./_installer.nix, ./_install; ./secrets.nix is its agent's key): it erases the internal drive, asks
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
  inherit (inputs.nixpkgs) lib;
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
        steam
        minecraft
      ]);
    };
  # The installer stick's own part (./_stick.nix), for the ISO and the test.
  stick =
    config:
    import ./_stick.nix {
      plan = config.packages.yoga-install.YOGA_INSTALL;
      install = config.packages.yoga-install;
      opencodeConfig = config.packages.opencode-config;
      inherit (config.packages) secretspec pass-cli;
      layout = workstation.system.build.diskoScript;
      portableLayout = portable.system.build.diskoScript;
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
        steam
        minecraft
      ]);
    };

    yoga = workstationOn "yoga" {
      name = "main";
      # No name is built in: the installer points this at the internal
      # drive the owner picks. The system then finds it by its labels.
      device = "/dev/yoga-inside";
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
          import ./_installer.nix (stick config)
        ))
        self.nixosModules.tmux
      ];
    };

  };

  perSystem =
    { pkgs, config, ... }:
    let
      # What this laptop's parts ask the kernel's firmware loader for, each
      # verified present in the image on 2026-12-06: Wi-Fi (Intel AX201),
      # Bluetooth, graphics (Ice Lake: display, GuC, HuC), sound (Sound
      # Open Firmware), and the wireless regulatory database.
      asked = [
        "iwlwifi-QuZ-a0-hr-b0-77.ucode"
        "intel/ibt-19-0-4.sfi"
        "intel/ibt-19-0-4.ddc"
        "i915/icl_dmc_ver1_09.bin"
        "i915/icl_guc_70.1.1.bin"
        "i915/icl_huc_9.0.0.bin"
        "intel/sof/sof-icl.ri"
        "intel/sof-tplg/sof-hda-generic-4ch.tplg"
        "regulatory.db"
      ];
      # One image held to what the laptop needs. Evaluation fails, naming
      # the part, if the network or the early-boot drivers are not there;
      # the build fails, naming the file, if a firmware file is not.
      held =
        name: early:
        let
          c = self.nixosConfigurations.${name}.config;
          # The kernel reads usb-storage and usb_storage as one name.
          plain = lib.replaceStrings [ "-" ] [ "_" ];
          present = map plain c.boot.initrd.availableKernelModules;
          has = m: lib.elem (plain m) present;
          suffix =
            {
              zstd = ".zst";
              xz = ".xz";
              none = "";
            }
            .${c.hardware.firmwareCompression};
        in
        assert lib.assertMsg c.networking.networkmanager.enable "${name}: NetworkManager is off";
        assert lib.assertMsg c.networking.wireless.enable
          "${name}: the Wi-Fi supplicant is off, so NetworkManager has no Wi-Fi (the fault of 2026-12-06)";
        assert lib.assertMsg c.hardware.enableRedistributableFirmware
          "${name}: not the complete firmware set";
        assert lib.assertMsg (lib.all has early) "${name}: early boot lacks one of ${toString early}";
        pkgs.concatText "yoga-hardware-${name}" (
          map (f: "${c.hardware.firmware}/lib/firmware/${f}${suffix}") asked
        );
    in
    {
      # The installer and both installs of the workstation carry what the
      # laptop's parts need. A virtual machine has no Wi-Fi card, so the
      # boot test cannot see this; this check can.
      # The whole inside install, on a virtual machine (./_test.nix).
      checks.yoga-install = pkgs.testers.runNixOSTest (
        import ./_test.nix {
          stick = stick config;
          system = workstation.system.build.toplevel;
          inherit (top.cache) host;
        }
      );

      checks.yoga-hardware = pkgs.linkFarm "yoga-hardware" [
        {
          name = "yoga-installer";
          # uas brings usb-storage with it, as the module it builds on.
          path = held "yoga-installer" [
            "nvme"
            "uas"
            "usbhid"
          ];
        }
        {
          name = "yoga-portable";
          path = held "yoga-portable" [
            "nvme"
            "vmd"
            "usb_storage"
            "uas"
            "usbhid"
          ];
        }
        {
          name = "yoga";
          path = held "yoga" [
            "nvme"
            "vmd"
            "usb_storage"
            "uas"
            "usbhid"
          ];
        }
      ];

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
              # Each install: the path its layout writes to, which the
              # installer points at the drive chosen; the layout; the system.
              inside = {
                target = workstation.disko.devices.disk.main.device;
                layout = "${workstation.system.build.diskoScript}";
                system = builtins.unsafeDiscardStringContext "${workstation.system.build.toplevel}";
              };
              portable = {
                target = portable.disko.devices.disk.portable.device;
                layout = "${portable.system.build.diskoScript}";
                system = builtins.unsafeDiscardStringContext "${portable.system.build.toplevel}";
              };
              substituter = "https://${top.cache.host}";
              key = top.cache.publicKey;
              inherit (top.cache) host;
              # The agent on the stick: the harness holding one key, the
              # stick's own profile (./secrets.nix), read from Proton Pass.
              agent = [
                "secretspec"
                "run"
                "--file"
                "${config.packages.secretspec-toml}"
                "--profile"
                "stick"
                "--reason"
                "the agent on the installer stick"
                "--"
                "opencode"
              ];
            }
          );
          meta.mainProgram = "yoga-install";
        };
      };
    };
}
