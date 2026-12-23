# The minecraft module's identity in the module registry (modules/core): the
# base type every module inherits (modules/_template/meta.nix).
{ ... }:
{
  module.entries.minecraft = {
    kind = "app";
    title = "Minecraft launcher and Java runtime";
  };
}
