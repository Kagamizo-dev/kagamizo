# The core module's identity in the module registry (modules/core): the
# base type every module inherits (modules/_template/meta.nix).
{ ... }:
{
  module.entries.core = {
    kind = "framework";
    title = "flake-wide plumbing every module stands on";
  };
}
