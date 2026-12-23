# The rea module's identity in the module registry (modules/core): the
# base type every module inherits (modules/_template/meta.nix).
{ ... }:
{
  module.entries.rea = {
    kind = "app";
    title = "REA and the workbench: the owner's programs and devices mapped into typed catalogs";
  };
}
