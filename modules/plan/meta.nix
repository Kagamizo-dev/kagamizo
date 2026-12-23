# The plan module's identity in the module registry (modules/core): the
# base type every module inherits (modules/_template/meta.nix).
{ ... }:
{
  module.entries.plan = {
    kind = "framework";
    title = "One plan as a typed value: goals, tracks, items and the owner's decisions, proved coherent";
  };
}
