# The amazon module's identity in the module registry (modules/core): the
# base type every module inherits (modules/_template/meta.nix).
{ ... }:
{
  module.entries.amazon = {
    kind = "app";
    title = "Amazon: shopping and Prime";
  };
}
