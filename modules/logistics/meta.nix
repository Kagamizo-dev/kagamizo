# The logistics module's identity in the module registry (modules/core): the
# base type every module inherits (modules/_template/meta.nix).
{ ... }:
{
  module.entries.logistics = {
    kind = "app";
    title = "Reliability before price: a typed path from a specification to a thing in the owner's hands, anywhere";
  };
}
