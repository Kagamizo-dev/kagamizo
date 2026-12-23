# The claude module's identity in the module registry (modules/core): the
# base type every module inherits (modules/_template/meta.nix).
{ ... }:
{
  module.entries.claude = {
    kind = "app";
    title = "the cloud sessions' tools and their network allowlist";
  };
}
