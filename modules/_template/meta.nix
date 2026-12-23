# The example module's identity in the module registry (modules/core): the
# base type every module inherits. Copy with the module's own name.
{ ... }:
{
  module.entries.example = {
    kind = "app"; # app | provider | tool | framework
    title = "One line: what this module is";
    # team = "upkeep"; # the chartered team that owns it, when one is declared
  };
}
