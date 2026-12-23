# The mailbox module's plan items and owner decisions; modules/plan aggregates
# them (plan.items, plan.decisions) and checks.plan proves the whole coherent.
{ ... }:
{
  plan.items = {
    "apps/agent-mail" = {
      track = "apps";
      order = 6;
      title = "Teams send mail as themselves";
      blocked = "owner-decision";
      decision = "agent-mail";
      dependsOn = [ "apps/team-addresses" ];
    };
  };
  plan.decisions = {
    "agent-mail" = {
      question = "How agents send mail: Proton's business SMTP, or a Cloudflare-routed subdomain?";
    };
  };
}
