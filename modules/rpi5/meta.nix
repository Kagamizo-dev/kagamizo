# The rpi5 module's identity in the module registry (modules/core): the
# base type every module inherits (modules/_template/meta.nix).
{ ... }:
{
  module.entries.rpi5 = {
    kind = "app";
    title = "the Raspberry Pi 5's SD images, the kit's machine";
  };
}
