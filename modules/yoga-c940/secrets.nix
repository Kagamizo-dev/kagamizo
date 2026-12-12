# The one key the agent on the installer stick holds (./_installer.nix,
# choice 6): the fleet's OpenRouter key, and nothing else of the fleet's.
let
  secret = import ../_lib/secret.nix;
in
{
  secrets.profiles.stick = {
    defaults.providers = [ "agents" ];
    OPENROUTER_API_KEY = secret {
      kind = "api-token";
      issuer = "automation:openrouter";
      description = "OpenRouter key for the agent on the Yoga's installer stick";
      item = "openrouter-api-key";
    };
  };
}
