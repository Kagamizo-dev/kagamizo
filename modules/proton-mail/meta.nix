# The proton-mail module's identity in the module registry (modules/core): the
# base type every module inherits (modules/_template/meta.nix).
{ ... }:
{
  module.entries.proton-mail = {
    kind = "app";
    title = "mail domains and addresses as code";
  };
}
