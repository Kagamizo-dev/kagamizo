# The dji module's identity in the module registry (modules/core): the
# base type every module inherits (modules/_template/meta.nix).
{ ... }:
{
  module.entries.dji = {
    kind = "app";
    title = "DJI, the drone's account";
  };
}
