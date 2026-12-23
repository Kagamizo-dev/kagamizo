# The repo module's identity in the module registry (modules/core): the
# base type every module inherits (modules/_template/meta.nix).
{ ... }:
{
  module.entries.repo = {
    kind = "framework";
    title = "Holding a repository to its languages, its proofs and its papers";
  };
}
