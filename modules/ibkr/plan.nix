# The ibkr module's plan items and owner decisions; modules/plan aggregates
# them (plan.items, plan.decisions) and checks.plan proves the whole coherent.
{ ... }:
{
  plan.items = {
    "bank/ibkr-gateway" = {
      track = "bank";
      order = 37;
      title = "IBKR's Gateway on the host: futures across time zones and forex through the LLC's account, on NautilusTrader's adapter";
      blocked = "owner-decision";
      decision = "ibkr-gateway";
      dependsOn = [ "trading/nautilus-rust" ];
    };
    "trading/ibkr" = {
      track = "trading";
      order = 31;
      title = "IBKR as a second backend";
    };
  };
  plan.decisions = {
    "ibkr-gateway" = {
      question = "Run IBKR's Gateway on the host for futures across time zones (CME, Eurex, ICE Europe, Osaka, ASX) and forex: it signs in daily with the LLC's authenticator code, which would be held in Proton Pass for it. Allow that daily sign-in?";
    };
  };
}
