# The perf module's identity in the module registry (modules/core): the
# base type every module inherits (modules/_template/meta.nix).
{ ... }:
{
  module.entries.perf = {
    kind = "framework";
    title = "every module's performance record, held in CI";
  };
}
