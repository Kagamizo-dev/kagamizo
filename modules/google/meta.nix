# The google module's identity in the module registry (modules/core): the
# base type every module inherits (modules/_template/meta.nix).
{ ... }:
{
  module.entries.google = {
    kind = "app";
    title = "Google, being left";
  };
}
