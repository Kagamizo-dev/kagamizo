# The shop module's plan items and owner decisions; modules/plan aggregates
# them (plan.items, plan.decisions) and checks.plan proves the whole coherent.
{ ... }:
{
  plan.items = {
    "data/developer-keys" = {
      track = "data";
      order = 20;
      title = "eBay's and Best Buy's developer keys";
      blocked = "owner-action";
    };
    "make/storefront" = {
      track = "make";
      order = 5;
      title = "Our own open-source storefront: a specification typed in the browser becomes quotes";
      dependsOn = [ "make/quotes" ];
    };
    "shop/accounts" = {
      track = "shop";
      order = 6;
      title = "eBay keys, Keepa, Stripe test and a Shopify development store, typed as accounts with their demands";
      dependsOn = [ "shop/types" ];
    };
    "shop/business-wrapper" = {
      track = "shop";
      order = 11;
      title = "The business wrapper: entity, Stripe live, Shopify/eBay/Amazon selling and automated customer service";
      dependsOn = [ "shop/gate" ];
    };
    "shop/erp" = {
      track = "shop";
      order = 12;
      title = "Double-entry ERP: chart of accounts, journal, inventory, COGS, Stripe-to-Mercury reconciliation";
      dependsOn = [ "shop/gate" ];
    };
    "shop/first-order" = {
      track = "shop";
      order = 8;
      title = "One real owner-approved order end to end: plan, pay, track, confirm, return";
      blocked = "owner-action";
      dependsOn = [
        "shop/search-keyless"
        "shop/landed"
        "shop/mail"
      ];
    };
    "shop/gate" = {
      track = "shop";
      order = 10;
      title = "The hardening gate: every scenario green, one real order and one return, before any business wrapper";
      dependsOn = [ "shop/sad-paths" ];
    };
    "shop/landed" = {
      track = "shop";
      order = 4;
      title = "Landed cost for the US, EU and Brazil: duty, VAT, handling, reliefs, each sourced and dated";
      dependsOn = [ "shop/types" ];
    };
    "shop/legal-forms" = {
      track = "shop";
      order = 13;
      title = "Northwest's forms typed, pre-filled from the record, rendered, stored and indexed with their due dates";
      dependsOn = [ "shop/types" ];
    };
    "shop/lockers" = {
      track = "shop";
      order = 5;
      title = "Lockers and pickup points at run time: OSM plus UPS Access Point, InPost and Cainiao";
      dependsOn = [ "shop/landed" ];
    };
    "shop/mail" = {
      track = "shop";
      order = 7;
      title = "A Proton alias per merchant, the shop mailbox card, and confirmation matching into the order state";
      dependsOn = [ "shop/accounts" ];
    };
    "shop/paper-world" = {
      track = "shop";
      order = 1;
      title = "The paper world: deterministic merchants, carriers, cards, landed rates and every happy and sad scenario, replayed by `shop paper`";
      status = "active";
    };
    "shop/perf" = {
      track = "shop";
      order = 16;
      title = "Perf targets: a search across the declared channels and a full paper run, measured on every CI run";
      dependsOn = [ "shop/paper-world" ];
    };
    "shop/records-index" = {
      track = "shop";
      order = 14;
      title = "Every document checksummed and indexed from typed metadata in Proton Pass and Drive";
      dependsOn = [ "shop/legal-forms" ];
    };
    "shop/sad-paths" = {
      track = "shop";
      order = 9;
      title = "Every sad path a scenario and a test: stock, drift, decline, 3DS, no confirmation, locker full, return, customs, duplicate";
      dependsOn = [ "shop/first-order" ];
    };
    "shop/search-keyless" = {
      track = "shop";
      order = 3;
      title = "One typed search over Shopify UCP, WooCommerce, eBay Browse, Keepa and Mercado Libre, deduped by GTIN";
      dependsOn = [ "shop/types" ];
    };
    "shop/team" = {
      track = "shop";
      order = 15;
      title = "Charter the shop team: the buyer harness, its adapters and its hardening gate";
      dependsOn = [ "shop/gate" ];
    };
    "shop/types" = {
      track = "shop";
      order = 2;
      title = "Intent, offer, landed cost and order types, with Lean proving the bounds and the reliability-first choice";
      dependsOn = [ "shop/paper-world" ];
    };
  };
  plan.decisions = {
    "first-order" = {
      question = "What is the first order, built end to end?";
      answer = "The wearable kit (2026-11-08): a vest with many pockets, modular arm sleeves, a cloak over it all and quick-release carabiners; everything worn, never a backpack.";
    };
    "shop-china-rails" = {
      question = "How are Chinese suppliers paid from a US entity?";
      answer = "Mercury international wire and Alibaba Trade Assurance first, with a sourcing agent or forwarder for 1688 and Alipay-only sellers, who pays in CNY and invoices USD (2026-12-23); no Chinese bank account, no Alipay account of our own, and no supplier paid before its should-cost, inspection plan and deposit terms are declared.";
    };
    "shop-erp" = {
      question = "Where do the books live: extend money and bank, or a new erp module?";
      answer = "A new erp module with double-entry from the first sale (2026-12-23), consuming Mercury, Stripe and the shop's orders; money keeps the tax treatment and bank keeps the legal and treasury layer.";
    };
    "shop-gate" = {
      question = "What must pass before the business wrapper?";
      answer = "The paper world's every scenario green, one real owner-approved order placed, tracked, confirmed and returned, and the sad-path matrix proved (2026-12-23); only then do Stripe live, a selling store and autonomous customer service start.";
    };
    "shop-legal-forms" = {
      question = "How are Northwest's forms filled and kept?";
      answer = "Each filing is a typed form pre-filled from the legal record and Northwest's MCP reads, rendered and stored as a checksummed PDF beside its Pass item; the owner signs or submits what only a person may (2026-12-23), and a form due soon with no draft is a check failure, not a reminder.";
    };
    "shop-marketplaces" = {
      question = "Which sales channels, in what order?";
      answer = "Shopify, then eBay, then Amazon seller (2026-12-23); Meta is out for now, since its verification and review are the slowest and least predictable onboarding. Each is added only when its API, terms and tests are typed.";
    };
    "shop-sources" = {
      question = "Where does a dropshipping order buy from?";
      answer = "Factories, wholesalers and authorized distributors only (2026-12-23). Amazon and eBay retail are never a fulfilment source for another channel's order: their seller policies forbid it, and the shop refuses a channel whose terms do. Amazon is a sales channel with its own seller account, not a source.";
    };
    "shop-test-accounts" = {
      question = "What are test accounts?";
      answer = "Sandbox accounts only (Stripe test mode, a Shopify Partner development store, eBay sandbox) plus a Proton alias per merchant (2026-12-23); never a fake account on a real retailer. Every alias, card and sandbox store is declared with its cleanup date.";
    };
  };
}
