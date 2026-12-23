# The media-stream module's identity in the module registry (modules/core): the
# base type every module inherits (modules/_template/meta.nix).
{ ... }:
{
  module.entries.media-stream = {
    kind = "app";
    title = "A local streaming and review boundary: HLS packaging, safe HTTP serving, camera and phone inputs, and open-in-player";
  };
}
