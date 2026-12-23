# The agents module's identity in the module registry (modules/core): the
# base type every module inherits (modules/_template/meta.nix).
{ ... }:
{
  module.entries.agents = {
    kind = "framework";
    title = "the teams: charters, backlog, tiers and the runner";
  };
}
