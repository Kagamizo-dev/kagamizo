# The public module's plan items and owner decisions; modules/plan aggregates
# them (plan.items, plan.decisions) and checks.plan proves the whole coherent.
{ ... }:
{
  plan.items = {
    "bank/around-the-clock" = {
      track = "bank";
      order = 41;
      title = "Require every hour of the week covered: Public's crypto with Kalshi gives 168 of 168";
      dependsOn = [ "bank/public-crypto" ];
    };
    "bank/public-crypto" = {
      track = "bank";
      order = 39;
      title = "Crypto on Public in our client and its paper days: with Kalshi, all 168 hours of the week on the one account (the daily pause confirmed first)";
      status = "active";
    };
    "bank/public-orders" = {
      track = "bank";
      order = 18;
      title = "Public's newer order fields: brackets, trailing stops, on-close, 24-hour sessions, tax-lot matching";
    };
    "bank/public-overnight" = {
      track = "bank";
      order = 38;
      title = "Public's 24-hour weekday session in our order types";
      dependsOn = [ "bank/public-orders" ];
    };
    "identity/public-login" = {
      track = "identity";
      order = 11;
      title = "Public's sign-in moved onto its declared address before its exception ends on 2026-11-30";
      blocked = "owner-action";
      decision = "public-login";
    };
    "trading/entity" = {
      track = "trading";
      order = 30;
      title = "The personal account trades for now (public-mirazo)";
      status = "done";
      decision = "trading-entity";
    };
    "trading/event-contracts" = {
      track = "trading";
      order = 29;
      title = "Confirm event contracts are on for Public's account";
      blocked = "owner-action";
    };
    "trading/options-level" = {
      track = "trading";
      order = 28;
      title = "Raise Public's options level for the multi-leg strategies";
      blocked = "owner-action";
      dependsOn = [ "trading/options-level-read" ];
    };
    "trading/options-level-read" = {
      track = "trading";
      order = 27;
      title = "Read the options level from Public's API on the host (recorded: 1, on 2026-11-04; weather-rules needs none, spy-agents needs 2)";
    };
    "trading/public-rust" = {
      track = "trading";
      order = 1;
      title = "Public's client in Rust";
      status = "done";
      backlog = "upkeep/trading-public-rust";
    };
    "trading/seed" = {
      track = "trading";
      order = 26;
      title = "Deposit the seed into Public once paper is validated";
      blocked = "owner-action";
      dependsOn = [ "trading/live-gate" ];
    };
  };
  plan.decisions = {
    "public-login" = {
      question = "Move Public's sign-in to finance@mirazo.org, or change the declaration, before the exception ends on 2026-11-30?";
      answer = "Settle it (2026-11-07): move the sign-in onto its declared address before 2026-11-30; the owner approves the sign-in.";
    };
  };
}
