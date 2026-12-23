# The browser module's identity in the module registry (modules/core): the
# base type every module inherits (modules/_template/meta.nix).
{ ... }:
{
  module.entries.browser = {
    kind = "app";
    title = "Typed browser flows for providers with no API, each governed by Cedar";
  };
}
