# The shop module's identity in the module registry (modules/core): the
# base type every module inherits (modules/_template/meta.nix).
{ ... }:
{
  module.entries.shop = {
    kind = "app";
    title = "Reliability before price, proved in paper: a typed buyer's harness from an intent to a delivered thing";
  };
}
