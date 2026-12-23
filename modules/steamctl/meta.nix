# The steamctl module's identity in the module registry (modules/core): the
# base type every module inherits (modules/_template/meta.nix).
{ ... }:
{
  module.entries.steamctl = {
    kind = "app";
    title = "The Steam lifecycle as one typed CLI: store, deals, library and profile as a stable JSON surface an agent can index";
  };
}
