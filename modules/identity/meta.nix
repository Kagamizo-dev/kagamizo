# The identity module's identity in the module registry (modules/core): the
# base type every module inherits (modules/_template/meta.nix).
{ ... }:
{
  module.entries.identity = {
    kind = "framework";
    title = "the people and companies, their legal records and their logins";
  };
}
