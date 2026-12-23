# The security module's identity in the module registry (modules/core): the
# base type every module inherits (modules/_template/meta.nix).
{ ... }:
{
  module.entries.security = {
    kind = "framework";
    title = "Penetration testing of our own surfaces only: a typed scope, a probe effect in Cedar, and scanners carried in a pocket";
  };
}
