# The paths module's identity in the module registry (modules/core): the
# base type every module inherits (modules/_template/meta.nix).
{ ... }:
{
  module.entries.paths = {
    kind = "framework";
    title = "Every filesystem path as a typed value: a closed set of roots, no literal and no variable, and a proof that no path can escape";
  };
}
