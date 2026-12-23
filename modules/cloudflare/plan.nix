# The cloudflare module's plan items and owner decisions; modules/plan aggregates
# them (plan.items, plan.decisions) and checks.plan proves the whole coherent.
{ ... }:
{
  plan.items = {
    "identity/registrar" = {
      track = "identity";
      order = 25;
      title = "Registrar prerequisites: payment, contact, agreement";
      blocked = "owner-action";
    };
    "infra/live-tiles" = {
      track = "infra";
      order = 2;
      title = "Live tiles: tunnel, host, spend and balances, from a read-only Worker";
    };
    "infra/pi-access" = {
      track = "infra";
      order = 6;
      title = "Tunnel and Access for the Pi's services; Workers and Pages in the zones";
    };
    "infra/trusted-header" = {
      track = "infra";
      order = 5;
      title = "Trusted-header sign-in for OpenCode and dsh";
      blocked = "upstream";
    };
  };
  plan.decisions = {
    "cloudflare-os" = {
      question = "Apply the Cloudflare plan that serves os.jingzo.org and the testers' Access (re-planned first)?";
      recommended = "Yes, after reading the re-plan.";
      answer = "Applied (2026-11-13), after the owner read the re-plan: os.jingzo.org and files.jingzo.org behind Access, the tunnel's routes to both, and the browser, reverse-engineering and security teams' service tokens.";
    };
  };
}
