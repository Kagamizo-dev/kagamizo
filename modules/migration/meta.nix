# The migration module's identity in the module registry (modules/core): the
# base type every module inherits (modules/_template/meta.nix).
{ ... }:
{
  module.entries.migration = {
    kind = "app";
    title = "leaving providers: sources, exports and their verification";
  };
}
