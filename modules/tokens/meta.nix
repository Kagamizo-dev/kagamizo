# The tokens module's identity in the module registry (modules/core): the
# base type every module inherits (modules/_template/meta.nix).
{ ... }:
{
  module.entries.tokens = {
    kind = "framework";
    title = "the credential graph: what each token reaches";
  };
}
