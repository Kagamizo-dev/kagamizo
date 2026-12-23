# The media-edit module's identity in the module registry (modules/core): the
# base type every module inherits (modules/_template/meta.nix).
{ ... }:
{
  module.entries.media-edit = {
    kind = "app";
    title = "A non-destructive CapCut-shaped timeline as code, and the render contract behind it";
  };
}
