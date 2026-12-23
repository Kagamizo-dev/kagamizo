# The mercury module's plan items and owner decisions; modules/plan aggregates
# them (plan.items, plan.decisions) and checks.plan proves the whole coherent.
{ ... }:
{
  plan.items = {
    "bank/bills-on-mercury" = {
      track = "bank";
      order = 31;
      title = "Every kept bill on its own Mercury card; nothing kept on Chase (Lean over the tally's decisions)";
      dependsOn = [ "bank/subscription-tally" ];
    };
    "bank/floor" = {
      track = "bank";
      order = 46;
      title = "Set the Mercury floor";
      blocked = "owner-action";
    };
    "bank/mercury-events" = {
      track = "bank";
      order = 15;
      title = "Mercury's webhook events, signature checked, as the ledger's feed";
      dependsOn = [ "bank/app" ];
    };
    "bank/mercury-gaps" = {
      track = "bank";
      order = 17;
      title = "Mercury's uncatalogued endpoints: credit statements, account cards, transfer approvals, auto-transfer rules, merchants, receipts, budgets";
    };
    "bank/mercury-token" = {
      track = "bank";
      order = 16;
      title = "Mercury's token types typed, and a keep-alive inside its 45 days";
    };
    "bank/owed" = {
      track = "bank";
      order = 48;
      title = "Costs one entity pays for another";
      blocked = "owner-decision";
      decision = "owed-costs";
    };
    "bank/wiring" = {
      track = "bank";
      order = 47;
      title = "The money wiring between Mercury and Public";
      blocked = "owner-decision";
      decision = "wiring";
    };
    "identity/mercury-cli" = {
      track = "identity";
      order = 23;
      title = "One Rust program for mercury and cards; its login as a flow";
    };
  };
  plan.decisions = {
    "owed-costs" = {
      question = "When one entity pays another's costs (OpenRouter), record it as owed, or wait?";
    };
    "wiring" = {
      question = "Money wiring: which Mercury account funds Public, sweeps with a tap or by hand?";
    };
  };
}
