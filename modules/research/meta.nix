# The research module's identity in the module registry (modules/core): the
# base type every module inherits (modules/_template/meta.nix).
{ ... }:
{
  module.entries.research = {
    kind = "app";
    title = "TradingAgents research loops on open models";
  };
}
