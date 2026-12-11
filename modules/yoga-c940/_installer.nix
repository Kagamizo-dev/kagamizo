# The stick that installs the workstation (./_workstation.nix) on the Yoga's
# own drive. It is small: it carries the installer and the layout script,
# not the system, which it fetches from our cache by its pinned store path.
#
# On its first console `yoga-install` (./_install) starts by itself, with a
# choice and no erasing: install on an external drive (the laptop's own is
# not touched), install inside the laptop, or look at the drives. Either
# install waits for the network (opening the Wi-Fi chooser), asks for the
# word ERASE for that drive, lays it out (asking for its passphrase),
# installs, and restarts. It also offers a terminal, and an agent on the
# machine itself (Proton Pass sign-in by a code, then the harness). The
# second console is a signed-in terminal too.
stick:
{
  lib,
  modulesPath,
  ...
}:
{
  imports = [
    (modulesPath + "/installer/cd-dvd/installation-cd-minimal.nix")
    stick
  ];

  # The network is left exactly as NixOS's installer sets it: NetworkManager,
  # which gets its Wi-Fi from the supplicant it switches on itself. Turning
  # that supplicant off here, as this file once did, left the laptop with
  # no Wi-Fi at all (the owner's first run, 2026-12-06).
  networking.hostName = "yoga-installer";
  # The declared drive is ext4, vfat and LUKS: no ZFS in the image.
  boot.supportedFilesystems.zfs = lib.mkForce false;
  isoImage.edition = lib.mkForce "yoga-inst";
  image.baseName = lib.mkForce "yoga-installer";
}
