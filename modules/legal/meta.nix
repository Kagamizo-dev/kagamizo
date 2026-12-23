# The legal module's identity in the module registry (modules/core): the
# base type every module inherits (modules/_template/meta.nix).
{ ... }:
{
  module.entries.legal = {
    kind = "app";
    title = "legal";
  };
}
