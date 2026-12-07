# The ephemeral live USB: a hybrid UEFI ISO, root filesystem in RAM, the stick
# only read from. The internal disk is never touched.
{ lib, modulesPath, ... }:
{
  imports = [ (modulesPath + "/installer/cd-dvd/iso-image.nix") ];

  isoImage = {
    edition = "yoga-c940";
    makeEfiBootable = true;
    makeUsbBootable = true;
    appendToMenuLabel = " Yoga C940 (ephemeral)";
  };
  image.baseName = lib.mkForce "yoga-c940-ephemeral";
}
