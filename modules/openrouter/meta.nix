# The openrouter module's identity in the module registry (modules/core): the
# base type every module inherits (modules/_template/meta.nix).
{ ... }:
{
  module.entries.openrouter = {
    kind = "app";
    title = "OpenRouter: models, keys, caps and routing";
  };
}
