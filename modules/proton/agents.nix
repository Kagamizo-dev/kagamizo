# Proton Pass agent tokens are retired: a model-backed agent is a
# parameterization over a provider, model and harness, not a stored key.
# Standing agent tokens (and the per-agent OpenRouter keys) are gone; access to
# Proton Pass is a short-lived, item-scoped PAT minted on demand when needed.
{ lib, ... }:
{
  options.proton.agents = lib.mkOption {
    type = lib.types.attrsOf lib.types.anything;
    default = { };
    description = "Retired: Proton Pass agent tokens. Always empty.";
  };
}
