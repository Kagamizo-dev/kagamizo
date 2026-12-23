# The ibkr module's identity in the module registry (modules/core): the
# base type every module inherits (modules/_template/meta.nix).
{ ... }:
{
  module.entries.ibkr = {
    kind = "app";
    title = "ibkr";
  };
}
