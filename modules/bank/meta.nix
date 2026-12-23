# The bank module's identity in the module registry (modules/core): the
# base type every module inherits (modules/_template/meta.nix).
{ ... }:
{
  module.entries.bank = {
    kind = "app";
    title = "A personal bank as one typed app: legal and tax identity bound to every source of revenue";
  };
}
