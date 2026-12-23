# modules/shop in the shell's library (../shell): a card on the work shelf,
# opening the module's page. Its view is generated from the declarations, so
# what the owner sees is the same book Lean decides and Rust replays: the
# intents, every merchant's eligibility and reliability, the landed model,
# the bounded card, and every paper path with the state it must reach.
{ lib, config, ... }:
let
  cfg = config.shop;
  intentRows = lib.mapAttrsToList (n: i: {
    title = "${n}: ${i.category}";
    detail = "at most ${toString i.maxLandedCents} cents landed, within ${toString i.deadlineDays} days, floor ${toString i.floorBp} bp; ${toString i.quantity} unit(s) to ${i.destination} by ${i.delivery}";
  }) cfg.intents;
  merchantRows = lib.mapAttrsToList (n: m: {
    title = "${n} (${m.channel})";
    detail = "${toString m.priceCents} + ${toString m.shipCents} cents, ${toString m.qty} in stock, ${toString m.positiveBp} bp positive, ${toString m.defectBp} bp defects, p90 ${toString m.p90Days} days, from ${m.origin}";
  }) cfg.merchants;
  landedRows = lib.mapAttrsToList (n: l: {
    title = "${n}: ${toString l.dutyBp} bp duty, ${toString l.vatBp} bp VAT";
    detail = "${toString l.handlingCents} cents handling, ${toString l.brokerCents} cents broker, ${toString l.reliefCents} cents relief; ${l.source} read ${l.checked}";
  }) cfg.landed;
  cardRows = lib.mapAttrsToList (n: c: {
    title = "${n}: at most ${toString c.limitCents} cents";
    detail = "locked to ${c.merchantLock}, tier ${c.tier}, on ${c.account}";
  }) cfg.cards;
  scenarioRows = lib.mapAttrsToList (n: s: {
    title = "${n}: ${s.terminal}";
    detail = "${s.intent} from ${s.merchant} on ${s.card}; stock ${toString s.inventoryBefore} to ${toString s.inventoryAfter}";
  }) cfg.scenarios;
in
{
  shell.apps.shop = {
    name = "Shop";
    category = "work";
    kind = "module";
    module = "shop";
    description = "A typed buyer's harness: intent, offers ranked by reliability, landed cost, and every paper path";
    view = [
      {
        title = "Intents";
        rows = intentRows;
      }
      {
        title = "Merchants";
        rows = merchantRows;
      }
      {
        title = "Landed cost";
        rows = landedRows;
      }
      {
        title = "Bounded cards";
        rows = cardRows;
      }
      {
        title = "The paper world";
        rows = scenarioRows;
      }
    ];
  };
}
