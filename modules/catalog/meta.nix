# The catalog module's identity in the module registry (modules/core): the
# base type every module inherits (modules/_template/meta.nix).
{ ... }:
{
  module.entries.catalog = {
    kind = "framework";
    title = "the pinned catalogs of every tool's and provider's commands";
  };
}
