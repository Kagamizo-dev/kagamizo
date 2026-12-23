# The openrouter module's plan items and owner decisions; modules/plan aggregates
# them (plan.items, plan.decisions) and checks.plan proves the whole coherent.
{ ... }:
{
  plan.items = {
    "agents/credit" = {
      track = "agents";
      order = 3;
      title = "OpenRouter credit for the teams, pinned to the cheap providers";
      blocked = "owner-decision";
      decision = "openrouter-credit";
    };
    "agents/spend-tiles" = {
      track = "agents";
      order = 10;
      title = "Spend per team on the homepage";
    };
    "agents/topup-flow" = {
      track = "agents";
      order = 4;
      title = "The OpenRouter top-up as a flow within the card's limit";
      blocked = "credit";
      dependsOn = [ "agents/browser" ];
      backlog = "upkeep/openrouter-topup-flow";
    };
    "apps/models" = {
      track = "apps";
      order = 10;
      title = "A model per task from Hugging Face: the cheapest that meets its measured score";
      blocked = "credit";
      backlog = "reverse-engineering/model-registry";
    };
    "apps/trained-models" = {
      track = "apps";
      order = 11;
      title = "Models trained for a team's own function";
      blocked = "owner-decision";
      decision = "gpu";
      dependsOn = [ "apps/models" ];
    };
  };
  plan.decisions = {
    "openrouter-credit" = {
      question = "Top up OpenRouter or raise the fleet key (spent at $25), and pin agents to the cheap providers?";
      recommended = "Raise within the card's limit; keep the guardrail.";
    };
  };
}
