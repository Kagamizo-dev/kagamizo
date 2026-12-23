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
  };
  plan.decisions = {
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
