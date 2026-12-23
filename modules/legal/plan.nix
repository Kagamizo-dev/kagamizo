# The legal module's plan items and owner decisions; modules/plan aggregates
# them (plan.items, plan.decisions) and checks.plan proves the whole coherent.
{ ... }:
{
  plan.items = {
    "make/legal-twin" = {
      track = "make";
      order = 15;
      title = "The law as typed data: goods rules in compliance, a frozen corpus (eCFR, Federal Register, the tariff schedule, customs rulings), indexed twice and proved to cover each product";
      dependsOn = [ "make/twin-graph" ];
    };
    "make/llc-comparison" = {
      track = "make";
      order = 11;
      title = "Compare forming Kagamizo LLC against buying as Mirazo: cost, liability, tax, revenue";
    };
  };
  plan.decisions = {
    "kagamizo-purpose" = {
      question = "What does Kagamizo become now that consulting is off? Form the LLC only if a comparison shows real value (revenue, a service sold to others) and Northwest's CLI drives the formation end to end.";
    };
    "records" = {
      question = "Where formation documents and statements are kept: Proton Drive or a bucket?";
      answer = "Proton Pass items for the record and Proton Drive for the PDFs, every one checksummed and indexed from typed metadata (2026-12-23); a bucket only for media too large for Drive. Northwest's forms are pre-filled from the legal record and stored beside their filing, never only in the agent's portal.";
    };
    "residence-state" = {
      question = "Which state are you resident in (a comment in the repository says Texas)? It decides whether QSearch owes a franchise report and sales tax on research sold there.";
      answer = "Texas (2026-11-07). QSearch had no revenue, so nothing is owed there now; whether it must register or file Texas's franchise report once it earns is the lawyers' and accountants' question.";
    };
  };
}
