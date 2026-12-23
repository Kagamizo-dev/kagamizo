# The bank module's plan items and owner decisions; modules/plan aggregates
# them (plan.items, plan.decisions) and checks.plan proves the whole coherent.
{ ... }:
{
  plan.items = {
    "bank/account-hub" = {
      track = "bank";
      order = 42;
      title = "Public kept as the trading account (the owner's choice, 2026-11-08); IBKR held as the LLC's, unused for now";
      status = "done";
      decision = "account-hub";
    };
    "bank/aggregator-coverage" = {
      track = "bank";
      order = 23;
      title = "Each bank-link provider's coverage of Chase, Capital One, Credit One, Discover and PayPal, card transactions included, verified from its own institution search before one is chosen";
      status = "active";
    };
    "bank/app" = {
      track = "bank";
      order = 1;
      title = "The bank app: one module wrapping Mercury, Public and IBKR, paper and live trading, legal and tax, its lawyers and accountants as its teams";
      status = "done";
    };
    "bank/authorities" = {
      track = "bank";
      order = 11;
      title = "Every authority typed with its interfaces (IRS, Treasury, FinCEN, SEC, FINRA, CFTC, Wyoming, the rules' text)";
      status = "done";
    };
    "bank/bank-links" = {
      track = "bank";
      order = 24;
      title = "The kept cards (Capital One; Discover and PayPal if kept) read daily through the chosen provider, after the audit and the closures (one sign-in each, through Proton Pass)";
      dependsOn = [
        "bank/aggregator-coverage"
        "bank/transaction-audit"
      ];
    };
    "bank/cancellation-notices" = {
      track = "bank";
      order = 32;
      title = "A written cancellation notice to every recurring charge not kept, sent through Bridge after one approval, kept as evidence";
      dependsOn = [ "bank/subscription-tally" ];
    };
    "bank/cards" = {
      track = "bank";
      order = 51;
      title = "Mint the remaining declared Mercury cards after the tally";
      blocked = "owner-action";
      dependsOn = [ "migration/easy-switch" ];
    };
    "bank/daylight" = {
      track = "bank";
      order = 40;
      title = "Venue sessions in their exchanges' own time zones, turned into UTC by each daylight-saving rule, checked over seven reference weeks";
      status = "done";
    };
    "bank/documents" = {
      track = "bank";
      order = 8;
      title = "Every legal and tax record in the app: formation, EIN letters, statements, filings, kept in Proton Drive";
      dependsOn = [ "bank/app" ];
    };
    "bank/estimated-tax" = {
      track = "bank";
      order = 12;
      title = "2026's estimated tax: not owed, the W-2 withholding covers it";
      status = "done";
    };
    "bank/flows" = {
      track = "bank";
      order = 3;
      title = "Loans and contributions between entities and to services, each a typed flow the owner approves";
      dependsOn = [ "bank/ledger" ];
    };
    "bank/foreign" = {
      track = "bank";
      order = 9;
      title = "Foreign accounts and currencies (Brazil's real first): typed, with their reporting (FBAR, FATCA)";
      dependsOn = [ "bank/ledger" ];
    };
    "bank/holidays" = {
      track = "bank";
      order = 43;
      title = "Federal holidays in due dates (MLK Day falls on January 15 in 2029)";
    };
    "bank/irs" = {
      track = "bank";
      order = 5;
      title = "IRS obligations typed: EINs, returns, estimated tax dates, the 475(f) election, each with its deadline";
      dependsOn = [ "bank/app" ];
    };
    "bank/jingzo-record" = {
      track = "bank";
      order = 50;
      title = "Jingzo's state, formation date and EIN; legal-sync and cards discover";
      blocked = "owner-action";
    };
    "bank/kagamizo" = {
      track = "bank";
      order = 49;
      title = "What Kagamizo becomes";
      blocked = "owner-decision";
      decision = "kagamizo-purpose";
    };
    "bank/ledger" = {
      track = "bank";
      order = 2;
      title = "One double-entry ledger of every flow in and out: accounts, cards, trades, entities, loans";
      dependsOn = [ "bank/app" ];
    };
    "bank/legal-calendar" = {
      track = "bank";
      order = 53;
      title = "The legal calendar in Catala: the 475(f) election, the Wyoming report, estimated tax";
    };
    "bank/legal-record" = {
      track = "bank";
      order = 54;
      title = "Deterministic legal-record renders";
      backlog = "upkeep/deterministic-legal-record";
    };
    "bank/mark-to-market" = {
      track = "bank";
      order = 14;
      title = "Elect section 475(f) for 2027 or not, by 2027-04-15 (it cannot be made late)";
      blocked = "owner-decision";
      decision = "mtm-election";
    };
    "bank/page" = {
      track = "bank";
      order = 45;
      title = "The bank's page and view: balances, obligations due, what waits on the owner";
      dependsOn = [
        "bank/ledger"
        "bank/irs"
      ];
    };
    "bank/pass-collapse" = {
      track = "bank";
      order = 26;
      title = "Mirazo-Root collapsed into its generating set (102 items to about 85 cards): the owner's keep, merge or delete";
      blocked = "owner-action";
      dependsOn = [ "bank/wallet-cards" ];
    };
    "bank/presentation" = {
      track = "bank";
      order = 44;
      title = "A small design group for the bank deciding how its data is shown on the desktop and in the browser, from the shell's templates";
      dependsOn = [ "shell/templates" ];
    };
    "bank/records" = {
      track = "bank";
      order = 55;
      title = "Where formation documents and statements are kept";
    };
    "bank/residence" = {
      track = "bank";
      order = 13;
      title = "Texas declared as the state of residence";
      status = "done";
      decision = "residence-state";
    };
    "bank/state" = {
      track = "bank";
      order = 6;
      title = "State obligations typed: the Wyoming annual report and its tax, the registered agent's renewals";
      dependsOn = [ "bank/app" ];
    };
    "bank/statements-by-mail" = {
      track = "bank";
      order = 21;
      title = "Chase, the cards and PayPal wired by their mailed statements and alerts";
      dependsOn = [ "identity/mail-agents" ];
    };
    "bank/status" = {
      track = "bank";
      order = 10;
      title = "Each obligation's status (filed, paid, not owed, extended) with its evidence; past due flagged";
      status = "done";
    };
    "bank/subscription-tally" = {
      track = "bank";
      order = 22;
      title = "Every recurring charge read off the migrated mail (receipts, renewals, bills): `mailbox recurring`, the tally kept private";
      status = "active";
    };
    "bank/tax-forms" = {
      track = "bank";
      order = 20;
      title = "The year's 1099s fetched by hand: no provider offers them by API";
      blocked = "owner-action";
    };
    "bank/tax-history" = {
      track = "bank";
      order = 52;
      title = "Public's history in the tax report";
    };
    "bank/terms" = {
      track = "bank";
      order = 4;
      title = "Each provider's terms typed and checked: automated trading, data use, an LLC's account (Public first)";
      status = "done";
      dependsOn = [ "bank/app" ];
    };
    "bank/transaction-audit" = {
      track = "bank";
      order = 30;
      title = "Audit transaction history across every account (`bank-audit`): what recurs, where it rests, duplicates, fees, what moves before Chase and Credit One close";
      status = "active";
    };
    "bank/venues" = {
      track = "bank";
      order = 36;
      title = "Every venue typed with its classes, weekly sessions in UTC and tax treatment; the hours of the week covered, proved";
      status = "done";
    };
    "bank/w2-intake" = {
      track = "bank";
      order = 34;
      title = "W-2s read from email into the return's inputs and into Proton";
      dependsOn = [ "identity/mail-agents" ];
    };
    "bank/wallet-cards" = {
      track = "bank";
      order = 25;
      title = "Every Pass reference a typed wallet card (checks.bank-wallet): 48 cards, none uncovered";
      status = "done";
    };
    "bank/wallet-holders" = {
      track = "bank";
      order = 27;
      title = "Agents hold cards: grants become card holders, Cedar generated from them";
      status = "done";
      dependsOn = [ "bank/wallet-cards" ];
    };
    "bank/wallet-passes" = {
      track = "bank";
      order = 29;
      title = "Cards as Google Wallet passes (demo mode, the owner's issuer signup), then Apple (the owner's decision: $99/yr)";
      dependsOn = [ "bank/wallet-view" ];
    };
    "bank/wallet-view" = {
      track = "bank";
      order = 28;
      title = "The Bank app becomes the Wallet: a stacked, folding card view in the shell (native and web)";
      dependsOn = [ "bank/wallet-cards" ];
    };
    "bank/wyoming-report" = {
      track = "bank";
      order = 35;
      title = "Wyoming's annual report kept up (owed even with no revenue): Jingzo's formation month recorded";
      blocked = "owner-action";
      dependsOn = [ "bank/jingzo-record" ];
    };
  };
}
