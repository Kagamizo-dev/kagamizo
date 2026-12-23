# The tools module's identity in the module registry (modules/core): the
# base type every module inherits (modules/_template/meta.nix).
{ ... }:
{
  module.entries.tools = {
    kind = "app";
    title = "the command-line tools every image carries";
  };
}
