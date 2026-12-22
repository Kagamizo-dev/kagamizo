# One Cloudflare account token per provider: `cloudflare-root-token` holds
# every permission group the modules use. No per-view tokens are minted.
# Names are permission group names as the API lists them; `bootstrap check`
# fails, naming it, on one Cloudflare does not offer account tokens.
#
# Deliberately absent everywhere: Billing, Account Settings Write,
# Memberships, Zone Write (which can delete the zone) and Registrar. Account
# tokens cannot hold Registrar at all; buying domains takes your own
# `cloudflare-login` session.
{
  cloudflare.requiredGroups = {
    zone = [
      "Zone Read"
      "DNS Read"
      "DNS Write"
      "Zone Settings Read"
      "Zone Settings Write"
      "SSL and Certificates Read"
      "SSL and Certificates Write"
      "Cache Purge"
      "Workers Routes Read"
      "Workers Routes Write"
      "Email Routing Rules Read"
      "Email Routing Rules Write"
    ];
    account = [
      "Account Settings Read"
      "Workers Scripts Read"
      "Workers Scripts Write"
      "Pages Read"
      "Pages Write"
      "Workers KV Storage Read"
      "Workers KV Storage Write"
      "Workers R2 Storage Read"
      "Workers R2 Storage Write"
      "D1 Read"
      "D1 Write"
      "Cloudflare Tunnel Read"
      "Cloudflare Tunnel Write"
      "Access: Apps and Policies Read"
      "Access: Apps and Policies Write"
      "Access: Organizations, Identity Providers, and Groups Read"
      "Access: Organizations, Identity Providers, and Groups Write"
      "Access: Service Tokens Read"
      "Access: Service Tokens Write"
    ];
  };

  # Kept for provenance (the old per-view tokens were minted under these
  # OAuth scopes; the single token is created in the dashboard instead).
  cloudflare.groupScopes = {
    "Zone Read" = "zone.read";
    "DNS Read" = "dns.read";
    "DNS Write" = "dns.write";
    "Zone Settings Read" = "zone-settings.read";
    "Zone Settings Write" = "zone-settings.write";
    "SSL and Certificates Read" = "ssl-and-certificates.read";
    "SSL and Certificates Write" = "ssl-and-certificates.write";
    "Cache Purge" = "cache.purge";
    "Workers Routes Read" = "workers-routes.read";
    "Workers Routes Write" = "workers-routes.write";
    "Email Routing Rules Read" = "email-routing-rule.read";
    "Email Routing Rules Write" = "email-routing-rule.write";
    "Account Settings Read" = "account-settings.read";
    "Workers Scripts Read" = "workers-scripts.read";
    "Workers Scripts Write" = "workers-scripts.write";
    "Pages Read" = "pages:read";
    "Pages Write" = "pages:write";
    "Workers KV Storage Read" = "workers-kv-storage.read";
    "Workers KV Storage Write" = "workers-kv-storage.write";
    "Workers R2 Storage Read" = "workers-r2.read";
    "Workers R2 Storage Write" = "workers-r2.write";
    "D1 Read" = "d1.read";
    "D1 Write" = "d1.write";
    "Cloudflare Tunnel Read" = "argotunnel.read";
    "Cloudflare Tunnel Write" = "argotunnel.write";
    "Access: Apps and Policies Read" = "access.read";
    "Access: Apps and Policies Write" = "access.write";
    "Access: Organizations, Identity Providers, and Groups Read" = "access.read";
    "Access: Organizations, Identity Providers, and Groups Write" = "access.write";
    "Access: Service Tokens Read" = "access.read";
    "Access: Service Tokens Write" = "access.write";
  };
}
