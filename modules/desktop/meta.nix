# The desktop module's identity in the module registry (modules/core): the
# base type every module inherits (modules/_template/meta.nix).
{ ... }:
{
  module.entries.desktop = {
    kind = "app";
    title = "the niri desktop: compositor, bar and wallpaper";
  };
}
