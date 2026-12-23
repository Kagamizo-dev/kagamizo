# The github module's identity in the module registry (modules/core): the
# base type every module inherits (modules/_template/meta.nix).
{ ... }:
{
  module.entries.github = {
    kind = "app";
    title = "GitHub: the organisations, the repository's settings, rulesets and app";
  };
}
