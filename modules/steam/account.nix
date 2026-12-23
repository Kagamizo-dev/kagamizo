# Steam: the owner's account (steam-mirazo), its free plan, its Proton Pass
# login item, and the one governed action the VM launcher exposes (sign-in).
# The account predates this declaration; `signup` is therefore null and the
# account is active.
{
  accounts = {
    capabilities.steam = {
      steamworks = "flag";
      familySharing = "flag";
    };

    plans.steam.free = {
      billing = {
        value = "free";
        source = "https://store.steampowered.com/join/";
      };
      checked = "2026-11-04";
      capabilities = {
        # Steamworks (an app id, builds, store pages) needs the Steam Direct
        # fee, 100 US dollars a product: not part of a free account.
        steamworks = {
          value = false;
          source = "https://partner.steamgames.com/steamdirect";
        };
        familySharing = {
          value = true;
          source = "https://store.steampowered.com/steam_family_sharing";
        };
      };
    };

    held.steam-mirazo = {
      provider = "steam";
      plan = "free";
      owner = "mirazo";
      status = "active";
      login = {
        item = "Steam";
        email = "zach@mirazo.org";
      };
    };
  };

  governance.actions.steam.sign-in = {
    effect = "session";
    description = "Sign the Steam profile VM in as steam-mirazo with the login from its Proton Pass item";
    command = "steam-vm";
  };
}
