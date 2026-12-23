# The proton module's identity in the module registry (modules/core): the
# base type every module inherits (modules/_template/meta.nix).
{ ... }:
{
  module.entries.proton = {
    kind = "app";
    title = "Proton: mail, Pass and its vaults, the agents' tokens and secretspec";
  };
}
