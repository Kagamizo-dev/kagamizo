# The hetzner module's identity in the module registry (modules/core): the
# base type every module inherits (modules/_template/meta.nix).
{ ... }:
{
  module.entries.hetzner = {
    kind = "app";
    title = "jingzo-host: the server, its installer and its always-on services";
  };
}
