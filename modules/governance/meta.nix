# The governance module's identity in the module registry (modules/core): the
# base type every module inherits (modules/_template/meta.nix).
{ ... }:
{
  module.entries.governance = {
    kind = "framework";
    title = "Cedar: every action typed, every agent's grants, the base layer that forbids spending";
  };
}
