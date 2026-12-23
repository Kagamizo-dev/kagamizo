# The apple module's identity in the module registry (modules/core): the
# base type every module inherits (modules/_template/meta.nix).
{ ... }:
{
  module.entries.apple = {
    kind = "app";
    title = "Apple and iCloud, being left";
  };
}
