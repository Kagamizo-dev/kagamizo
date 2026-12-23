# The statestore module's identity in the module registry (modules/core): the
# base type every module inherits (modules/_template/meta.nix).
{ ... }:
{
  module.entries.statestore = {
    kind = "framework";
    title = "Proton Pass as OpenTofu's state backend";
  };
}
