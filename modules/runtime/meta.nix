# The runtime module's identity in the module registry (modules/core): the
# base type every module inherits (modules/_template/meta.nix).
{ ... }:
{
  module.entries.runtime = {
    kind = "app";
    title = "the clean environment every wrapper runs in";
  };
}
