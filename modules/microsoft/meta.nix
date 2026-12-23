# The microsoft module's identity in the module registry (modules/core): the
# base type every module inherits (modules/_template/meta.nix).
{ ... }:
{
  module.entries.microsoft = {
    kind = "app";
    title = "Outlook mailboxes, being left";
  };
}
