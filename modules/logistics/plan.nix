# The logistics module's plan items and owner decisions; modules/plan aggregates
# them (plan.items, plan.decisions) and checks.plan proves the whole coherent.
{ ... }:
{
  plan.items = {
    "data/correios" = {
      track = "data";
      order = 15;
      title = "Correios for Brazil";
    };
    "data/courier-accounts" = {
      track = "data";
      order = 3;
      title = "One courier account, only when an order needs a pickup (second factor not a phone number)";
      blocked = "owner-action";
      dependsOn = [ "data/logistics-book" ];
    };
    "data/keyless-sources" = {
      track = "data";
      order = 4;
      title = "The keyless sources typed as channels: catalogs, lockers, rates, standards, routes, tariffs, wages";
      status = "done";
    };
    "data/keyless-verify" = {
      track = "data";
      order = 5;
      title = "One live call to each keyless source (allowlist), recording what it really returns";
      dependsOn = [ "data/keyless-sources" ];
    };
    "data/live-quotes" = {
      track = "data";
      order = 10;
      title = "Quotes into `logistics rank`: keyless rate tables first, a courier's API once its account exists";
      dependsOn = [ "data/usps-tables" ];
    };
    "data/lockers" = {
      track = "data";
      order = 16;
      title = "Lockers and pickup points from each carrier";
    };
    "data/lockers-osm" = {
      track = "data";
      order = 7;
      title = "Lockers and post offices from Geofabrik extracts for every hub";
      dependsOn = [ "data/keyless-verify" ];
    };
    "data/logistics-book" = {
      track = "data";
      order = 2;
      title = "The logistics module: channels typed by operation, hubs, routes ranked by reliability first";
      status = "done";
    };
    "data/logistics-team" = {
      track = "data";
      order = 1;
      title = "Charter a logistics team: suppliers, carriers, lockers, customs";
    };
    "data/mercado-livre" = {
      track = "data";
      order = 12;
      title = "Mercado Livre's API: catalog, prices and stock in Brazil";
    };
    "data/open-data" = {
      track = "data";
      order = 19;
      title = "Open data as typed sources: OpenStreetMap, Open-Meteo, Open Food Facts, libraries";
    };
    "data/provider-pages" = {
      track = "data";
      order = 9;
      title = "Read every channel's developer pages whole (allowlist), moving evidence from snippet to page";
      dependsOn = [ "data/logistics-book" ];
    };
    "data/shipping" = {
      track = "data";
      order = 14;
      title = "A multi-carrier shipping API: rates, transit times, tracking";
    };
    "data/translation" = {
      track = "data";
      order = 18;
      title = "Local translation (NLLB): Portuguese, Spanish, Mandarin, English";
    };
    "data/trip-query" = {
      track = "data";
      order = 17;
      title = "Where a package can meet a trip: stock, transit and lockers joined";
      dependsOn = [
        "data/mercado-livre"
        "data/shipping"
        "data/lockers"
      ];
    };
    "data/usps-tables" = {
      track = "data";
      order = 8;
      title = "USPS prices, service standards and on-time reports as typed tables; reliability priors from them";
      dependsOn = [ "data/keyless-verify" ];
    };
  };
  plan.decisions = {
    "buyer-entity" = {
      question = "Which entity buys, sources and ships (logistics.owner)?";
      answer = "Mirazo, the owner himself (2026-11-08): Kagamizo is a name and a domain, not yet an LLC; it is formed only once a comparison shows its value (make/llc-comparison).";
    };
    "data-access" = {
      question = "How is product, inventory and logistics data reached: accounts, or open data?";
      answer = "Keyless first (2026-11-08): OSINT, open and government data and sanctioned keyless channels (Shopify's catalog, WooCommerce's Store API, OpenStreetMap, satellite and public APIs), read by our own Rust CLI and typed in Lean; storefront pages only where their robots rules allow, never where terms forbid; no tie to Amazon. An account only where a payment or a dispatch needs one, and only if its second factor is not a phone number; agents pilot it through a Proton alias (agents-sign-in).";
    };
    "hubs" = {
      question = "Which hubs: the Texas airport, and the European and Asian hubs, picked by direct flights, price and transit?";
      answer = "Partly (2026-11-08): Texas is home (family), Brazil is South America's; most continents supported, heaviest in Europe, Asia and the US; each hub chosen by its airport's direct flights and travel. The cities wait on flight data (data/flight-data).";
    };
    "order-approval" = {
      question = "May the logistics agents buy on their own, or does every order wait on the owner?";
      answer = "Every order waits on the owner's approval of the payment in the customer lane (2026-11-08; restated 2026-12-23). After the shop's hardening gate, the owner authorizes a bounded, merchant-locked card limit instead of each order, and Lean proves no order exceeds it; nothing autonomous runs before that gate.";
    };
    "supplier-channel" = {
      question = "How do requests for quotes reach suppliers and makers?";
      answer = "Through each supplier's own channel (2026-11-08): its quoting API where it has one, otherwise email; every request carries our bill of materials, machine time and labour (the should-cost) and an inspection plan, and is negotiated against it, China and Shopify stores alike.";
    };
  };
}
