# The lightpanda module's identity in the module registry (modules/core): the
# base type every module inherits (modules/_template/meta.nix).
{ ... }:
{
  module.entries.lightpanda = {
    kind = "app";
    title = "A headless browser for agents behind a host-bounded, typed flow boundary";
  };
}
