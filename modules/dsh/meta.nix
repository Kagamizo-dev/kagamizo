# The dsh module's identity in the module registry (modules/core): the
# base type every module inherits (modules/_template/meta.nix).
{ ... }:
{
  module.entries.dsh = {
    kind = "app";
    title = "DeepSeek Harness: the agents' own workbench, which they extend";
  };
}
