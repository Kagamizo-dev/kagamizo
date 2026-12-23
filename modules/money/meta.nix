# The money module's identity in the module registry (modules/core): the
# base type every module inherits (modules/_template/meta.nix).
{ ... }:
{
  module.entries.money = {
    kind = "app";
    title = "money";
  };
}
