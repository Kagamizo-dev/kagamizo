# The site module's identity in the module registry (modules/core): the
# base type every module inherits (modules/_template/meta.nix).
{ ... }:
{
  module.entries.site = {
    kind = "app";
    title = "CI, pipelines, teams, money and records, generated from the repository";
  };
}
