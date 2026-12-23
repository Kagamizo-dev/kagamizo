# The media-gen module's identity in the module registry (modules/core): the
# base type every module inherits (modules/_template/meta.nix).
{ ... }:
{
  module.entries.media-gen = {
    kind = "app";
    title = "One typed surface for three incompatible media protocols, and the mux contract";
  };
}
