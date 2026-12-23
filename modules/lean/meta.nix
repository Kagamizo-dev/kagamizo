# The lean module's identity in the module registry (modules/core): the
# base type every module inherits (modules/_template/meta.nix).
{ ... }:
{
  module.entries.lean = {
    kind = "framework";
    title = "the Lean typing layer for every API";
  };
}
