# The flights module's identity in the module registry (modules/core): the
# base type every module inherits (modules/_template/meta.nix).
{ ... }:
{
  module.entries.flights = {
    kind = "app";
    title = "Fares as a grid, and the boundary where open flight data stops being open";
  };
}
