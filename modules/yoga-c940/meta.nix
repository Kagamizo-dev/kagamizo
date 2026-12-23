# The yoga-c940 module's identity in the module registry (modules/core): the
# base type every module inherits (modules/_template/meta.nix).
{ ... }:
{
  module.entries.yoga-c940 = {
    kind = "app";
    title = "the Yoga C940's live USB image, root in RAM";
  };
}
