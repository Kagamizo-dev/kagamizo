# The inside install, whole, on a virtual machine: the same installer, on
# the same first console, with the same plan, layout and system as the
# stick, typed at as the owner types.
#
#   1. a drive that refuses writes is said, in words, and nothing installs
#   2. choice 5 opens the tmux workspace: watch (two panes), terminal,
#      install
#   3. choice 2 installs: the drive is picked by number, ERASE, the
#      passphrase twice; the declared layout, the pinned system and the
#      boot loader are then on the drive
#
# The machine has no internet: our cache's name points at the machine
# itself, where something listens, and the system is already in its store,
# so nothing is fetched. Not covered here: starting the installed system
# from its drive, and choice 6 (it needs the owner's approval in Proton
# Pass).
{
  stick,
  system,
  host,
}:
{
  name = "yoga-install";

  nodes.machine = {
    imports = [
      stick
      ../tmux/_nixos.nix
    ];
    virtualisation = {
      memorySize = 4096;
      cores = 2;
      useEFIBoot = true;
      # The drive to install on, and one too small to be offered.
      emptyDiskImages = [
        130000
        8000
      ];
      additionalPaths = [ system ];
    };
    networking.hosts."127.0.0.1" = [ host ];
    services.nginx = {
      enable = true;
      virtualHosts.${host}.listen = [
        {
          addr = "127.0.0.1";
          port = 443;
        }
      ];
    };
  };

  testScript = ''
    machine.wait_for_unit("multi-user.target")
    machine.wait_for_unit("nginx.service")
    machine.wait_until_tty_matches("1", "Which\\? 1 to 6")

    with subtest("a drive that refuses writes is said, and nothing installs"):
        machine.succeed("blockdev --setro /dev/vdb")
        machine.send_chars("2\n")
        machine.wait_until_tty_matches("1", "Which one\\?")
        machine.send_chars("1\n")
        machine.wait_until_tty_matches("1", "Type ERASE")
        machine.send_chars("ERASE\n")
        machine.wait_until_tty_matches("1", "refused to be written")
        machine.fail("test -e /mnt/nix")
        machine.succeed("blockdev --setrw /dev/vdb")

    with subtest("choice 5 opens the workspace"):
        machine.send_chars("5\n")
        # The client attaches once every window is made; a window whose
        # program ended would be gone two seconds later.
        machine.wait_until_tty_matches("1", "yoga")
        machine.wait_until_succeeds("tmux list-clients -t yoga | grep -q .")
        machine.sleep(2)
        windows = machine.succeed("tmux list-windows -t yoga -F '#{window_name}:#{window_panes}'").split()
        assert windows == ["watch:2", "terminal:1", "install:1"], windows
        machine.succeed("tmux detach-client -s yoga")
        machine.wait_until_tty_matches("1", "Which\\? 1 to 6")

    with subtest("choice 2 installs the workstation on the drive picked"):
        machine.send_chars("2\n")
        machine.wait_until_tty_matches("1", "Which one\\?")
        machine.send_chars("1\n")
        machine.wait_until_tty_matches("1", "Type ERASE")
        machine.send_chars("ERASE\n")
        machine.wait_until_tty_matches("1", "Enter password for")
        machine.send_chars("correct horse battery\n")
        machine.wait_until_tty_matches("1", "again to be safe")
        machine.send_chars("correct horse battery\n")
        machine.wait_until_tty_matches("1", "The workstation is installed", timeout=2400)
        machine.succeed("cryptsetup isLuks /dev/disk/by-partlabel/disk-main-system")
        machine.succeed("test -e /mnt/boot/EFI/systemd/systemd-bootx64.efi")
        machine.succeed("test $(readlink -f /mnt/nix/var/nix/profiles/system) = ${system}")
  '';
}
