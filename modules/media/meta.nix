# The media module's identity in the module registry (modules/core): the
# base type every module inherits (modules/_template/meta.nix).
{ ... }:
{
  module.entries.media = {
    kind = "app";
    title = "Action-camera clips, indexed and rendered on demand";
  };
}
