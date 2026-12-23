# The cloudflare module's identity in the module registry (modules/core): the
# base type every module inherits (modules/_template/meta.nix).
{ ... }:
{
  module.entries.cloudflare = {
    kind = "app";
    title = "Cloudflare as code: zones, Access, the tunnel, the registrar";
  };
}
