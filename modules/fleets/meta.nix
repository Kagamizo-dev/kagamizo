# The fleets module's identity in the module registry (modules/core): the
# base type every module inherits (modules/_template/meta.nix).
{ ... }:
{
  module.entries.fleets = {
    kind = "app";
    title = "fleets";
  };
}
