# The mercury module's identity in the module registry (modules/core): the
# base type every module inherits (modules/_template/meta.nix).
{ ... }:
{
  module.entries.mercury = {
    kind = "app";
    title = "mercury";
  };
}
