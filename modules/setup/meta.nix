# The setup module's identity in the module registry (modules/core): the
# base type every module inherits (modules/_template/meta.nix).
{ ... }:
{
  module.entries.setup = {
    kind = "app";
    title = "the first-run setup wizard of an image";
  };
}
