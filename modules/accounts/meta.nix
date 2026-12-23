# The accounts module's identity in the module registry (modules/core): the
# base type every module inherits (modules/_template/meta.nix).
{ ... }:
{
  module.entries.accounts = {
    kind = "framework";
    title = "every account typed on a plan, with its capabilities and the sign-up tooling";
  };
}
