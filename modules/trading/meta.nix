# The trading module's identity in the module registry (modules/core): the
# base type every module inherits (modules/_template/meta.nix).
{ ... }:
{
  module.entries.trading = {
    kind = "app";
    title = "Algorithmic trading from grounded forecasts to live markets, governed by Lean proofs";
  };
}
