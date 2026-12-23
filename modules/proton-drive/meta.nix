# The proton-drive module's identity in the module registry (modules/core): the
# base type every module inherits (modules/_template/meta.nix).
{ ... }:
{
  module.entries.proton-drive = {
    kind = "app";
    title = "proton-drive";
  };
}
