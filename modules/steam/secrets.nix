# The Steam profile's secretspec mapping: the two fields of the owner's
# Proton Pass Login item `Steam` in the Mirazo-Prod vault (mirazo-logins).
# The launcher runs under this profile; values never enter the Nix store or
# a terminal.
let
  secret = import ../_lib/secret.nix;
in
{
  secrets.profiles.steam = {
    defaults.providers = [ "mirazo-logins" ];
    STEAM_ACCOUNT = secret {
      kind = "identifier";
      issuer = "human:console-credential";
      description = "steam-mirazo's sign-in address, from its Proton Pass Login item Steam";
      item = "Steam";
      template = "login";
      field = "email";
    };
    STEAM_PASSWORD = secret {
      kind = "api-token";
      issuer = "human:console-credential";
      description = "steam-mirazo's Steam password, from its Proton Pass Login item Steam";
      item = "Steam";
      template = "login";
      field = "password";
    };
  };
}
