# The cache module's identity in the module registry (modules/core): the
# base type every module inherits (modules/_template/meta.nix).
{ ... }:
{
  module.entries.cache = {
    kind = "app";
    title = "the Nix binary cache on R2";
  };
}
