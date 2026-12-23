# The mailbox module's identity in the module registry (modules/core): the
# base type every module inherits (modules/_template/meta.nix).
{ ... }:
{
  module.entries.mailbox = {
    kind = "app";
    title = "Proton Bridge over IMAP, and the reader for confirmation links";
  };
}
