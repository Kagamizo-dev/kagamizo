# The Steam Web API key and the account's SteamID64, in the same `steam`
# secretspec profile as the login (../steam/secrets.nix). The key is a console
# credential the owner creates once at steamcommunity.com/dev/apikey; until
# then both are optional and `steamctl library` says so in words.
let
  secret = import ../_lib/secret.nix;
in
{
  secrets.profiles.steam = {
    STEAM_WEB_API_KEY =
      (secret {
        kind = "api-token";
        issuer = "human:console-credential";
        description = "steam-mirazo's Steam Web API key, made once at steamcommunity.com/dev/apikey";
        item = "steam-web-api-key";
        template = "api-credential";
        field = "Secret";
      })
      // {
        required = false;
      };
    STEAM_ID =
      (secret {
        kind = "identifier";
        issuer = "human:console-credential";
        description = "steam-mirazo's SteamID64, pasted into its Steam account item";
        item = "steam-account";
        template = "api-credential";
        field = "Secret";
      })
      // {
        required = false;
      };
  };
}
