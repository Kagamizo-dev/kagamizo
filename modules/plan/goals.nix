# The plan's goals and tracks: the shared taxonomy every item names. Each
# module declares its own items and owner decisions in modules/<m>/plan.nix
# (plan.items / plan.decisions), which this module aggregates.
{
  plan = {
    goals = {
      carried = {
        title = "A researcher's whole stack, carried";
        why = "Everything in the pockets and sleeves of two outfits rotated and washed, offline-first, the phone the screen and the Pi the machine (2026-11-07).";
      };
      base = {
        title = "One base image on every device";
        why = "Our own Nix-wrapped, Rust-based image on Linux, GrapheneOS and the browser, with the shell's horizontal tiling and launchers; tested on every target; no iOS (2026-11-07).";
      };
      teams = {
        title = "Every app a module, every module a team";
        why = "Modules are app launchers whose settings are set through their CLIs; each has a team acting as a scoped user (its vault, address, Cedar principal, room), and the owner is root admin who approves what spends or needs more (2026-11-07).";
      };
      accountless = {
        title = "Data first, accounts only as providers";
        why = "APIs, CLIs, open data and OSINT before anything else; Proton Pass holds identity and TOTP; no provider whose 2FA needs a phone number; human-verification walls are deprioritised, never bypassed (2026-11-07).";
      };
      bank = {
        title = "Our own bank";
        why = "Legal and tax identity bound to every source of revenue: one app wrapping Mercury, Public and IBKR, trading paper and live, the registered agent, the IRS and the states, every flow in and out (foreign accounts included) and every loan between entities and services, with its own lawyers and accountants as its teams (2026-11-07).";
      };
      income = {
        title = "Income that runs by itself";
        why = "Algorithmic trading and published research, paper before money (2026-10-31, 2026-11-04).";
      };
      make = {
        title = "From a specification to a delivered thing";
        why = "Marketplaces, shipping, lockers and suppliers as data; digital twins of what we need, quoted on materials and machine time; our own storefront; the two outfits (2026-11-07).";
      };
      commerce = {
        title = "Commerce that runs itself";
        why = "A typed buyer's harness: describe a thing, see every eligible offer with its landed cost and reliability, and buy the most reliable one inside a bound; the owner is the first customer, and the business wrapper follows only once every happy and sad path is proved in paper mode (2026-12-23).";
      };
    };

    tracks = {
      plan = {
        title = "Plan";
        goal = "teams";
        team = "upkeep";
      };
      os = {
        title = "Base images and device tests";
        goal = "base";
        team = "upkeep";
      };
      shell = {
        title = "Shell and launchers";
        goal = "base";
        team = "design";
      };
      apps = {
        title = "Modules as apps, a team for each";
        goal = "teams";
        team = "upkeep";
      };
      identity = {
        title = "Identity, accounts and logins";
        goal = "accountless";
        team = "upkeep";
      };
      infra = {
        title = "Infrastructure";
        goal = "base";
        team = "upkeep";
      };
      agents = {
        title = "Agents, credit and chat";
        goal = "teams";
        team = "upkeep";
      };
      trading = {
        title = "Trading";
        goal = "bank";
        team = "research-jingzo";
      };
      research = {
        title = "Research and publishing";
        goal = "income";
        team = "research-jingzo";
      };
      bank = {
        title = "The bank: legal, tax, treasury and its flows";
        goal = "bank";
        team = "accounting-jingzo";
      };
      data = {
        title = "Marketplaces, shipping and translation";
        goal = "make";
        team = "upkeep";
      };
      shop = {
        title = "Shopping, orders and commerce";
        goal = "commerce";
        team = "upkeep";
      };
      make = {
        title = "Twins, quotes, storefront and outfits";
        goal = "make";
        team = "twin";
      };
      kit = {
        title = "The carried kit";
        goal = "carried";
        team = "twin";
      };
      media = {
        title = "Media and multimodal";
        goal = "carried";
        team = "upkeep";
      };
      security = {
        title = "Security";
        goal = "base";
        team = "security";
      };
      reverse = {
        title = "Reverse engineering";
        goal = "make";
        team = "reverse-engineering";
      };
      repo = {
        title = "Repository, papers and languages";
        goal = "base";
        team = "upkeep";
      };
      migration = {
        title = "Leaving providers";
        goal = "accountless";
        team = "upkeep";
      };
    };

  };
}
