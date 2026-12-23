# The shell module's identity in the module registry (modules/core): the
# base type every module inherits (modules/_template/meta.nix).
{ ... }:
{
  module.entries.shell = {
    kind = "framework";
    title = "One declared shell for every target: a vertical column of apps, a generated settings app, and proofs of what ships where";
  };
}
