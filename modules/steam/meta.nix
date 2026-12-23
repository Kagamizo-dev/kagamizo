# The steam module's identity in the module registry (modules/core): the
# base type every module inherits (modules/_template/meta.nix).
{ ... }:
{
  module.entries.steam = {
    kind = "app";
    title = "A Steam profile as a declared NixOS system, proved tuned, booted fast in a VM and signed in from Proton Pass";
  };
}
