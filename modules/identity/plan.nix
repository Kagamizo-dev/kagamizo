# The identity module's plan items and owner decisions; modules/plan aggregates
# them (plan.items, plan.decisions) and checks.plan proves the whole coherent.
{ ... }:
{
  plan.items = {
    "identity/account-dossiers" = {
      track = "identity";
      order = 1;
      title = "Every account a typed Proton Pass item holding every field its provider asks for (identity, address, tax ids, documents by reference), prepared by the agents through pass-cli; only the password or passkey, second factors and liveness left to the owner";
      status = "active";
    };
    "identity/footprint" = {
      track = "identity";
      order = 3;
      title = "The owner's whole digital identity mapped onto the apps: documents, the professional and academic record, accounts, domains, public profiles; every value in Proton";
    };
    "identity/logins-on-domains" = {
      track = "identity";
      order = 10;
      title = "Every login on its owner's domain (Northwest, Public, Cloudflare, Experian, IBKR, GitHub)";
      blocked = "owner-action";
    };
    "identity/personal-docs" = {
      track = "identity";
      order = 4;
      title = "The personal documents' Pass items made: passport, resume, degrees, W-2s";
      blocked = "owner-action";
    };
    "identity/sign-in-types" = {
      track = "identity";
      order = 6;
      title = "Each account's sign-in and second factors typed";
    };
    "identity/sms-gate" = {
      track = "identity";
      order = 7;
      title = "Lean refuses a provider whose only second factor is SMS; audit what we hold";
      dependsOn = [ "identity/sign-in-types" ];
    };
  };
}
