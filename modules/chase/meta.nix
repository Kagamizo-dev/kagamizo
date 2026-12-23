# The chase module's identity in the module registry (modules/core): the
# base type every module inherits (modules/_template/meta.nix).
{ ... }:
{
  module.entries.chase = {
    kind = "app";
    title = "chase";
  };
}
