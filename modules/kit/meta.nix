# The kit module's identity in the module registry (modules/core): the
# base type every module inherits (modules/_template/meta.nix).
{ ... }:
{
  module.entries.kit = {
    kind = "app";
    title = "A researcher's whole stack in their pockets: the carried kit as a typed loadout, proved to fit, to cover and to last";
  };
}
