# The accounts module's plan items and owner decisions; modules/plan aggregates
# them (plan.items, plan.decisions) and checks.plan proves the whole coherent.
{ ... }:
{
  plan.items = {
    "identity/signup-flows" = {
      track = "identity";
      order = 2;
      title = "Sign-ups driven by the agents from the account's Pass item: by API or CLI where offered, a governed browser flow otherwise, stopping for the owner's authentication and approval of the submission";
      dependsOn = [
        "identity/account-dossiers"
        "agents/browser"
      ];
    };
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
    "bank/credit-file" = {
      track = "bank";
      order = 33;
      title = "The credit file read from Experian: every line, its limit and status, every inquiry";
    };
    "identity/credit-bureaus" = {
      track = "identity";
      order = 18;
      title = "Experian's email, alerts and freezes at the three bureaus";
      blocked = "owner-action";
    };
  };
  plan.decisions = {
    "ibkr-gateway" = {
      question = "Run IBKR's Gateway on the host for futures across time zones (CME, Eurex, ICE Europe, Osaka, ASX) and forex: it signs in daily with the LLC's authenticator code, which would be held in Proton Pass for it. Allow that daily sign-in?";
    };
    "agents-sign-in" = {
      question = "Do agents sign up or sign in to third-party accounts?";
      answer = "Revised 2026-11-08: every account is a typed vault item in Proton Pass, prepared by the agents through pass-cli with every field the provider asks for, mapped from the owner's Proton identity; the agents drive the sign-up (API, CLI, or a governed browser flow) and leave the owner only what is truly human: the password or passkey, second factors, a liveness check, and approving the final submission (its terms and attestations). They never hold the owner's sign-in. (Before: 2026-11-07, agents only sent links.)";
    };
    "verification-walls" = {
      question = "What happens with a provider behind a human-verification wall?";
      answer = "Deprioritised in favour of APIs, CLIs and open data, never bypassed (2026-11-07).";
    };
  };
}
