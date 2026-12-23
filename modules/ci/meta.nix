# The ci module's identity in the module registry (modules/core): the
# base type every module inherits (modules/_template/meta.nix).
{ ... }:
{
  module.entries.ci = {
    kind = "framework";
    title = "CI declared once, rendered for each code host";
  };
}
