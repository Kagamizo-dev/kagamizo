# Shop: the buyer's harness. Describe a thing as a typed intent, see every
# eligible offer with its landed cost and its reliability, and buy the most
# reliable one inside a bound (the owner's rule, 2026-11-08, and the
# commerce goal, 2026-12-23). The first week is a customer week: the owner
# is the buyer, every order waits on their approval of the payment, and
# nothing is autonomous until the hardening gate passes.
#
# The first increment is the paper world (the owner's direction,
# 2026-12-23: "a full paper trading-esque simulation"): deterministic
# merchants, carriers, cards, landed rates and one scenario per happy and
# sad path, replayed by `shop paper`. Lean proves the policy over the same
# fixtures the Rust simulation runs, so the paper run and the proof cannot
# drift apart.
#
#   shop.owner              the entity that buys; Mirazo for now
#   shop.policy             owner approval or a bounded card, and the floor
#   shop.intents.<i>        a typed intent: quantity, landed cap, deadline,
#                           reliability floor, seller gates, destination
#   shop.merchants.<m>      a declared offer: price, stock, handling, p90
#                           transit, seller metrics, origin and HS code
#   shop.landed.<d>         the destination's duty, VAT, handling and reliefs
#   shop.cards.<c>          a bounded, merchant-locked card and its tier
#   shop.tiers.<t>          what a merchant's trust tier may spend
#   shop.scenarios.<s>      one paper path: its intent, merchant, card,
#                           perturbation and the terminal state expected
#
#   packages.shop-book      every declaration above as JSON
#   packages.shop           the CLI: intents, offers, scenarios, paper
#   checks.shop             Lean (./_lean/Shop.lean): the reliability-first
#                           choice, the landed bound, the order bound and
#                           every declared scenario
{ lib, config, ... }:
let
  inherit (lib) mkOption types;
  cfg = config.shop;
  q = builtins.toJSON;
  slug = types.strMatching "[a-z][a-z0-9-]*";
  url = types.strMatching "https://.+";
  date = types.strMatching "[0-9]{4}-[0-9]{2}-[0-9]{2}";
  cents = types.ints.unsigned;
  bp = types.ints.between 0 10000;

  merchant = types.submodule {
    options = {
      channel = mkOption {
        type = types.enum [
          "shopify-ucp"
          "woocommerce"
          "ebay-browse"
          "keepa"
          "mercado-libre"
        ];
        description = "The keyless search protocol the offer came from.";
      };
      priceCents = mkOption { type = cents; };
      shipCents = mkOption { type = cents; };
      feedback = mkOption { type = types.ints.unsigned; };
      positiveBp = mkOption { type = bp; };
      defectBp = mkOption { type = bp; };
      ageDays = mkOption { type = types.ints.unsigned; };
      authorized = mkOption {
        type = types.bool;
        default = false;
        description = "An authorized reseller or brand-registered seller.";
      };
      protection = mkOption {
        type = types.bool;
        default = true;
        description = "Buyer protection, escrow or a chargeback right.";
      };
      qty = mkOption { type = types.ints.unsigned; };
      handlingDays = mkOption {
        type = types.ints.unsigned;
        default = 1;
      };
      p50Days = mkOption {
        type = types.ints.unsigned;
        default = 4;
      };
      p90Days = mkOption {
        type = types.ints.unsigned;
        default = 6;
      };
      carrierBp = mkOption {
        type = bp;
        default = 9600;
      };
      origin = mkOption {
        type = types.strMatching "[A-Z]{2}";
        default = "CN";
      };
      hs = mkOption {
        type = types.strMatching "[0-9]{4}(\\.[0-9]{2})?";
        default = "6103.42";
      };
    };
  };

  intent = types.submodule {
    options = {
      category = mkOption { type = types.str; };
      quantity = mkOption {
        type = types.ints.positive;
        default = 1;
      };
      maxLandedCents = mkOption {
        type = cents;
        description = "All-in: item, shipping, duty, VAT, handling, less reliefs.";
      };
      deadlineDays = mkOption { type = types.ints.positive; };
      floorBp = mkOption { type = bp; };
      minFeedback = mkOption {
        type = types.ints.unsigned;
        default = 0;
      };
      maxDefectBp = mkOption {
        type = bp;
        default = 10000;
      };
      minAgeDays = mkOption {
        type = types.ints.unsigned;
        default = 0;
      };
      authorizedOnly = mkOption {
        type = types.bool;
        default = false;
      };
      protectionRequired = mkOption {
        type = types.bool;
        default = true;
      };
      destination = mkOption { type = types.enum (lib.attrNames cfg.landed); };
      delivery = mkOption {
        type = types.enum [
          "home"
          "locker"
          "hold"
        ];
        default = "locker";
      };
    };
  };

  landed = types.submodule {
    options = {
      dutyBp = mkOption { type = bp; };
      vatBp = mkOption {
        type = bp;
        default = 0;
      };
      handlingCents = mkOption {
        type = cents;
        default = 0;
      };
      brokerCents = mkOption {
        type = cents;
        default = 0;
      };
      reliefCents = mkOption {
        type = cents;
        default = 0;
      };
      source = mkOption { type = url; };
      checked = mkOption { type = date; };
    };
  };

  card = types.submodule {
    options = {
      limitCents = mkOption { type = cents; };
      merchantLock = mkOption { type = types.enum (lib.attrNames cfg.merchants); };
      tier = mkOption { type = types.enum (lib.attrNames cfg.tiers); };
      account = mkOption {
        type = types.enum (lib.attrNames config.accounts.held);
        default = "mercury-jingzo";
      };
    };
  };

  tier = types.submodule {
    options = {
      capCents = mkOption { type = cents; };
      minDelivered = mkOption {
        type = types.ints.unsigned;
        default = 0;
      };
    };
  };

  scenario = types.submodule {
    options = {
      intent = mkOption { type = types.enum (lib.attrNames cfg.intents); };
      merchant = mkOption { type = types.enum (lib.attrNames cfg.merchants); };
      card = mkOption { type = types.enum (lib.attrNames cfg.cards); };
      terminal = mkOption {
        type = types.enum [
          "delivered"
          "collected"
          "refunded"
          "cancelled"
          "failed"
        ];
      };
      inventoryBefore = mkOption { type = types.ints.unsigned; };
      inventoryAfter = mkOption { type = types.ints.unsigned; };
      stock = mkOption {
        type = types.nullOr types.ints.unsigned;
        default = null;
        description = "Override the merchant's stock: 0 for out of stock.";
      };
      driftBp = mkOption {
        type = bp;
        default = 0;
        description = "A price rise between search and checkout.";
      };
      dutyExtraBp = mkOption {
        type = bp;
        default = 0;
        description = "A customs charge the landed model did not see.";
      };
      confirmation = mkOption {
        type = types.enum [
          "on-time"
          "late"
          "missing"
        ];
        default = "on-time";
      };
      cardState = mkOption {
        type = types.enum [
          "ok"
          "declined"
        ];
        default = "ok";
      };
      locker = mkOption {
        type = types.enum [
          "ok"
          "full"
        ];
        default = "ok";
      };
      approval = mkOption {
        type = types.enum [
          "owner"
          "auto"
        ];
        default = "owner";
      };
      returned = mkOption {
        type = types.bool;
        default = false;
      };
      duplicate = mkOption {
        type = types.bool;
        default = false;
      };
      expectEligible = mkOption {
        type = types.bool;
        default = true;
        description = "False only when the path starts from an ineligible offer.";
      };
    };
  };

  book = {
    owner = cfg.owner;
    policy = cfg.policy;
    inherit (cfg)
      intents
      merchants
      landed
      cards
      tiers
      scenarios
      ;
  };

  bool = lib.boolToString;

  facts = ''

    namespace Kagamizo.Shop

    def merchants : List Merchant := [${
      lib.concatStringsSep ",\n  " (
        lib.mapAttrsToList (
          n: m:
          "{ name := ${q n}, channel := ${q m.channel}, priceCents := ${toString m.priceCents}, shipCents := ${toString m.shipCents}, feedback := ${toString m.feedback}, positiveBp := ${toString m.positiveBp}, defectBp := ${toString m.defectBp}, ageDays := ${toString m.ageDays}, authorized := ${bool m.authorized}, protection := ${bool m.protection}, qty := ${toString m.qty}, handlingDays := ${toString m.handlingDays}, p50Days := ${toString m.p50Days}, p90Days := ${toString m.p90Days}, carrierBp := ${toString m.carrierBp}, origin := ${q m.origin}, hs := ${q m.hs} }"
        ) cfg.merchants
      )
    }]

    def intents : List Intent := [${
      lib.concatStringsSep ",\n  " (
        lib.mapAttrsToList (
          n: i:
          "{ name := ${q n}, category := ${q i.category}, quantity := ${toString i.quantity}, maxLandedCents := ${toString i.maxLandedCents}, deadlineDays := ${toString i.deadlineDays}, floorBp := ${toString i.floorBp}, minFeedback := ${toString i.minFeedback}, maxDefectBp := ${toString i.maxDefectBp}, minAgeDays := ${toString i.minAgeDays}, authorizedOnly := ${bool i.authorizedOnly}, protectionRequired := ${bool i.protectionRequired}, destination := ${q i.destination}, delivery := ${q i.delivery} }"
        ) cfg.intents
      )
    }]

    def landed : List Landed := [${
      lib.concatStringsSep ",\n  " (
        lib.mapAttrsToList (
          n: l:
          "{ destination := ${q n}, dutyBp := ${toString l.dutyBp}, vatBp := ${toString l.vatBp}, handlingCents := ${toString l.handlingCents}, brokerCents := ${toString l.brokerCents}, reliefCents := ${toString l.reliefCents} }"
        ) cfg.landed
      )
    }]

    def cards : List Card := [${
      lib.concatStringsSep ",\n  " (
        lib.mapAttrsToList (
          n: c:
          "{ name := ${q n}, limitCents := ${toString c.limitCents}, merchantLock := ${q c.merchantLock}, tier := ${q c.tier} }"
        ) cfg.cards
      )
    }]

    def tiers : List Tier := [${
      lib.concatStringsSep ",\n  " (
        lib.mapAttrsToList (
          n: t:
          "{ name := ${q n}, capCents := ${toString t.capCents}, minDelivered := ${toString t.minDelivered} }"
        ) cfg.tiers
      )
    }]

    def scenarios : List Scenario := [${
      lib.concatStringsSep ",\n  " (
        lib.mapAttrsToList (
          n: s:
          "{ name := ${q n}, intent := ${q s.intent}, merchant := ${q s.merchant}, card := ${q s.card}, terminal := ${q s.terminal}, inventoryBefore := ${toString s.inventoryBefore}, inventoryAfter := ${toString s.inventoryAfter}, expectEligible := ${bool s.expectEligible} }"
        ) cfg.scenarios
      )
    }]

    theorem paper_sound : paperSound merchants intents landed cards tiers scenarios = true := by
      decide +kernel

    end Kagamizo.Shop
  '';
in
{
  options.shop = {
    owner = mkOption {
      type = types.enum (lib.attrNames config.identity.checked.entities);
      description = "The entity that buys: whose cards and addresses the orders use.";
    };
    policy = {
      approval = mkOption {
        type = types.enum [
          "owner"
          "bounded-card"
        ];
        description = "owner: every order waits on the owner's payment approval; bounded-card: after the gate, inside a declared limit.";
      };
    };
    intents = mkOption {
      type = types.attrsOf intent;
      default = { };
    };
    merchants = mkOption {
      type = types.attrsOf merchant;
      default = { };
    };
    landed = mkOption {
      type = types.attrsOf landed;
      default = { };
    };
    cards = mkOption {
      type = types.attrsOf card;
      default = { };
    };
    tiers = mkOption {
      type = types.attrsOf tier;
      default = { };
    };
    scenarios = mkOption {
      type = types.attrsOf scenario;
      default = { };
    };
  };

  config = {
    # Mirazo is the buyer for the customer week (plan.decisions.buyer-entity).
    shop.owner = "mirazo";

    shop.policy.approval = "owner";

    # The first intent: the owner's own example, men's joggers in a decent
    # fibre, under twenty dollars landed, reliable before cheap.
    shop.intents.joggers = {
      category = "apparel.trousers.jogger";
      quantity = 1;
      maxLandedCents = 2000;
      deadlineDays = 7;
      floorBp = 9000;
      minFeedback = 500;
      maxDefectBp = 100;
      minAgeDays = 365;
      authorizedOnly = true;
      protectionRequired = true;
      destination = "US";
      delivery = "locker";
    };

    shop.landed.US = {
      dutyBp = 1200;
      vatBp = 0;
      handlingCents = 150;
      brokerCents = 0;
      reliefCents = 0;
      source = "https://hts.usitc.gov/";
      checked = "2026-12-23";
    };

    shop.tiers.first-week = {
      capCents = 10000;
      minDelivered = 0;
    };

    shop.merchants = {
      # The reliable Chinese seller: within the landed cap and the floor.
      shenzhen-threads = {
        channel = "shopify-ucp";
        priceCents = 1200;
        shipCents = 250;
        feedback = 1200;
        positiveBp = 9850;
        defectBp = 40;
        ageDays = 800;
        authorized = true;
        protection = true;
        qty = 50;
        handlingDays = 1;
        p90Days = 6;
        carrierBp = 9600;
        origin = "CN";
        hs = "6103.42";
      };
      # Cheaper, but its reliability (89.2%) is under the 90% floor.
      yiwu-apparel = {
        channel = "woocommerce";
        priceCents = 1100;
        shipCents = 400;
        feedback = 600;
        positiveBp = 9700;
        defectBp = 80;
        ageDays = 500;
        authorized = true;
        protection = true;
        qty = 20;
        handlingDays = 1;
        p90Days = 5;
        carrierBp = 9200;
        origin = "CN";
        hs = "6103.42";
      };
      # Out of stock: no offer at all.
      guangzhou-mills = {
        channel = "ebay-browse";
        priceCents = 1600;
        shipCents = 200;
        feedback = 800;
        positiveBp = 9800;
        defectBp = 60;
        ageDays = 600;
        authorized = true;
        protection = true;
        qty = 0;
        handlingDays = 1;
        p90Days = 5;
        carrierBp = 9500;
        origin = "CN";
        hs = "6103.42";
      };
      # Reliable and fast, but its landed cost (2278) is over the cap.
      texas-brand = {
        channel = "shopify-ucp";
        priceCents = 1900;
        shipCents = 0;
        feedback = 5000;
        positiveBp = 9950;
        defectBp = 10;
        ageDays = 2000;
        authorized = true;
        protection = true;
        qty = 10;
        handlingDays = 1;
        p90Days = 3;
        carrierBp = 9900;
        origin = "US";
        hs = "6103.42";
      };
    };

    shop.cards.shop-shenzhen = {
      limitCents = 5000;
      merchantLock = "shenzhen-threads";
      tier = "first-week";
    };

    shop.scenarios = {
      happy = {
        intent = "joggers";
        merchant = "shenzhen-threads";
        card = "shop-shenzhen";
        terminal = "collected";
        inventoryBefore = 50;
        inventoryAfter = 49;
        locker = "ok";
      };
      out-of-stock = {
        intent = "joggers";
        merchant = "shenzhen-threads";
        card = "shop-shenzhen";
        terminal = "failed";
        inventoryBefore = 50;
        inventoryAfter = 50;
        stock = 0;
        expectEligible = false;
      };
      price-drift = {
        intent = "joggers";
        merchant = "shenzhen-threads";
        card = "shop-shenzhen";
        terminal = "failed";
        inventoryBefore = 50;
        inventoryAfter = 50;
        driftBp = 2500;
      };
      customs-charge = {
        intent = "joggers";
        merchant = "shenzhen-threads";
        card = "shop-shenzhen";
        terminal = "failed";
        inventoryBefore = 50;
        inventoryAfter = 50;
        dutyExtraBp = 3000;
      };
      card-declined = {
        intent = "joggers";
        merchant = "shenzhen-threads";
        card = "shop-shenzhen";
        terminal = "failed";
        inventoryBefore = 50;
        inventoryAfter = 50;
        cardState = "declined";
      };
      no-confirmation = {
        intent = "joggers";
        merchant = "shenzhen-threads";
        card = "shop-shenzhen";
        terminal = "cancelled";
        inventoryBefore = 50;
        inventoryAfter = 50;
        confirmation = "missing";
      };
      late-confirmation = {
        intent = "joggers";
        merchant = "shenzhen-threads";
        card = "shop-shenzhen";
        terminal = "collected";
        inventoryBefore = 50;
        inventoryAfter = 49;
        confirmation = "late";
      };
      locker-full = {
        intent = "joggers";
        merchant = "shenzhen-threads";
        card = "shop-shenzhen";
        terminal = "delivered";
        inventoryBefore = 50;
        inventoryAfter = 49;
        locker = "full";
      };
      return-wrong-size = {
        intent = "joggers";
        merchant = "shenzhen-threads";
        card = "shop-shenzhen";
        terminal = "refunded";
        inventoryBefore = 50;
        inventoryAfter = 50;
        returned = true;
      };
      duplicate = {
        intent = "joggers";
        merchant = "shenzhen-threads";
        card = "shop-shenzhen";
        terminal = "cancelled";
        inventoryBefore = 50;
        inventoryAfter = 50;
        duplicate = true;
      };
      owner-approval = {
        intent = "joggers";
        merchant = "shenzhen-threads";
        card = "shop-shenzhen";
        terminal = "collected";
        inventoryBefore = 50;
        inventoryAfter = 49;
        approval = "owner";
      };
    };

    perSystem =
      { pkgs, config, ... }:
      let
        bookJson = pkgs.writeText "shop-book.json" (q book);
      in
      {
        packages = {
          shop-book = bookJson;
          shop = pkgs.rustPlatform.buildRustPackage {
            pname = "shop";
            version = "0.1.0";
            src = ./_src;
            cargoLock.lockFile = ./_src/Cargo.lock;
            SHOP_BOOK = bookJson;
            meta.mainProgram = "shop";
          };
        };
        checks.shop = config.kagamizo.leanCheck {
          name = "shop";
          source = ./_lean/Shop.lean;
          inherit facts;
        };
      };
  };
}
