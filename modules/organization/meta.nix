# The organization module's identity in the module registry (modules/core): the
# base type every module inherits (modules/_template/meta.nix).
{ ... }:
{
  module.entries.organization = {
    kind = "app";
    title = "who owns which area of work";
  };
}
