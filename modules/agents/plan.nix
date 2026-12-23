# The agents module's plan items and owner decisions; modules/plan aggregates
# them (plan.items, plan.decisions) and checks.plan proves the whole coherent.
{ ... }:
{
  plan.items = {
    "agents/matrix-bots" = {
      track = "agents";
      order = 6;
      title = "Matrix bots: a room per team and #owner";
      blocked = "credit";
      backlog = "upkeep/matrix-bots";
    };
    "agents/run-backlog" = {
      track = "agents";
      order = 8;
      title = "Run the backlog in the plan's order once credit returns";
      dependsOn = [ "agents/credit" ];
    };
    "identity/account-links" = {
      track = "identity";
      order = 9;
      title = "Every request to the owner as a Proton Pass link in #owner";
      dependsOn = [ "agents/matrix-bots" ];
      backlog = "upkeep/account-links";
    };
  };
  plan.decisions = {
    "runner" = {
      question = "Turn on the agents' runner on the host (each run spends credit)?";
    };
  };
}
