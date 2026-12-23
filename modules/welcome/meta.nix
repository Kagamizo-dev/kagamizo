# The welcome module's identity in the module registry (modules/core): the
# base type every module inherits (modules/_template/meta.nix).
{ ... }:
{
  module.entries.welcome = {
    kind = "app";
    title = "the welcome screen on an image's first terminal";
  };
}
