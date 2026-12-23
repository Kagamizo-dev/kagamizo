# The media-models module's identity in the module registry (modules/core): the
# base type every module inherits (modules/_template/meta.nix).
{ ... }:
{
  module.entries.media-models = {
    kind = "app";
    title = "An open-weights-only media model catalog, and the coverage rule that keeps a task off a closed model";
  };
}
