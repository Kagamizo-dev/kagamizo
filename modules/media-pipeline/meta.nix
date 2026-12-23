# The media-pipeline module's identity in the module registry (modules/core): the
# base type every module inherits (modules/_template/meta.nix).
{ ... }:
{
  module.entries.media-pipeline = {
    kind = "app";
    title = "A Kling-shaped video flow on OpenRouter's best open-weights video model, and the split rule that makes chunking honest";
  };
}
