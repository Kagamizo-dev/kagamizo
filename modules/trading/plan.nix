# The trading module's plan items and owner decisions; modules/plan aggregates
# them (plan.items, plan.decisions) and checks.plan proves the whole coherent.
{ ... }:
{
  plan.items = {
    "trading/agent-paper" = {
      track = "trading";
      order = 23;
      title = "Agent-driven paper days and research runs on the host";
      blocked = "credit";
      dependsOn = [ "agents/runner-on" ];
    };
    "trading/approval-link" = {
      track = "trading";
      order = 15;
      title = "Each live order approved by the owner through a Proton Pass link in #owner";
      dependsOn = [ "identity/account-links" ];
    };
    "trading/canary" = {
      track = "trading";
      order = 16;
      title = "One canary order: placed far from the market, read back, cancelled; place, read-back and cancel meet the real backend";
      blocked = "owner-decision";
      decision = "canary";
      dependsOn = [ "trading/paper-days" ];
    };
    "trading/cheap-dry-run" = {
      track = "trading";
      order = 9;
      title = "The dry run on the cheapest OpenRouter model (deepseek-v4.1-flash) on the host's own $5 key: mint it with `openrouter apply`";
      blocked = "owner-action";
    };
    "trading/dry-run" = {
      track = "trading";
      order = 8;
      title = "The agents' strategy dry-run daily at no cost: TradingAgents on the host's small quantized model, then its paper day and rehearsal";
      status = "done";
    };
    "trading/event-backtest" = {
      track = "trading";
      order = 24;
      title = "A backtest over settled event contracts, then the commodity options leg";
    };
    "trading/grounded-sources" = {
      track = "trading";
      order = 21;
      title = "Every signal and settlement from a declared source";
      backlog = "research-jingzo/grounded-sources";
    };
    "trading/lean-counters" = {
      track = "trading";
      order = 32;
      title = "The backtest's counters decided from an external source";
    };
    "trading/live-gate" = {
      track = "trading";
      order = 25;
      title = "Five paper days, P&L at least 0, drawdown at most 20%, then the owner's dated promotion";
      blocked = "owner-decision";
      decision = "trading-limits";
      dependsOn = [ "trading/paper-days" ];
    };
    "trading/measured-costs" = {
      track = "trading";
      order = 13;
      title = "Latency, spread and fees measured from Public into the sandbox's models; implementation shortfall on every order";
      dependsOn = [ "trading/nautilus-strategies" ];
    };
    "trading/nautilus-adapter" = {
      track = "trading";
      order = 10;
      title = "Public as a NautilusTrader adapter (data and execution clients); paper on Nautilus's sandbox, live on ours, the same node: a crypto round trip proved both ways";
      status = "done";
    };
    "trading/nautilus-map" = {
      track = "trading";
      order = 3;
      title = "NautilusTrader's Rust crates mapped";
      status = "done";
      backlog = "reverse-engineering/nautilus-rust";
    };
    "trading/nautilus-rust" = {
      track = "trading";
      order = 19;
      title = "Backtest and paper on NautilusTrader's Rust crates; the trading Python deleted";
      dependsOn = [ "trading/nautilus-map" ];
      backlog = "upkeep/trading-nautilus-rust";
    };
    "trading/nautilus-strategies" = {
      track = "trading";
      order = 12;
      title = "Every strategy a Nautilus strategy with its close: event-rule maker-only to settlement, agent-option sell to close, baselines beside them; the hand-rolled ledger and read-back deleted";
      dependsOn = [ "trading/nautilus-adapter" ];
    };
    "trading/options-settle" = {
      track = "trading";
      order = 22;
      title = "Options settlement in paper-settle";
    };
    "trading/paper" = {
      track = "trading";
      order = 4;
      title = "The trading paper";
      status = "done";
      backlog = "research-jingzo/trading-paper";
    };
    "trading/paper-days" = {
      track = "trading";
      order = 17;
      title = "Check the host's first paper days and the ledger";
      dependsOn = [ "trading/paper-visible" ];
    };
    "trading/paper-evidence" = {
      track = "trading";
      order = 18;
      title = "The paper ledger copied into the repository as the promotion's evidence";
      dependsOn = [ "trading/paper-days" ];
    };
    "trading/paper-visible" = {
      track = "trading";
      order = 5;
      title = "The paper days on the host's console every hour (live after the 04:40 switch)";
      status = "active";
    };
    "trading/readiness" = {
      track = "trading";
      order = 7;
      title = "Every step of the live lifecycle typed with what exercises it; Lean keeps every strategy short of live until each has met the real backend";
      status = "done";
    };
    "trading/reconcile" = {
      track = "trading";
      order = 11;
      title = "Reconcile the day's positions against Public's portfolio";
      status = "active";
    };
    "trading/rehearsal" = {
      track = "trading";
      order = 6;
      title = "Every paper day rehearses the live path up to placing; an order still working is cancelled; only a fill opens a position";
      status = "done";
    };
    "trading/trade-rust" = {
      track = "trading";
      order = 2;
      title = "trade in Rust";
      status = "done";
      backlog = "upkeep/trading-trade-rust";
    };
    "trading/validity-gates" = {
      track = "trading";
      order = 14;
      title = "Live gated on forward paper days after the model's cutoff, deflated Sharpe, PBO over logged variants and beating the baseline (Lean)";
      dependsOn = [ "trading/measured-costs" ];
    };
    "trading/weather-backtest" = {
      track = "trading";
      order = 20;
      title = "The weather backtest on live sources, and its first real result";
      status = "active";
      backlog = "research-jingzo/weather-backtest";
    };
  };
  plan.decisions = {
    "account-hub" = {
      question = "Consolidate the bank's markets on as few accounts as possible: IBKR (the LLC's, already open: stocks and options here and abroad, futures on about 150 venues, forex, spot crypto, ForecastTrader event contracts, about 27 currencies in one account) plus Kraken for round-the-clock crypto and perpetuals, with Public kept only while its paper days run? It means trading through the LLC (still on your 1040, as QSearch is disregarded) and IBKR's daily Gateway sign-in.";
      recommended = "Yes, after Kraken's paper days: two accounts reach almost every market. No exchange membership or registration of our own adds anything at our scale: a clearing firm is still required, and trading our own money needs no broker-dealer registration.";
      answer = "Keep Public as it is (2026-11-08): it stays the trading account; no consolidation onto IBKR.";
    };
    "canary" = {
      question = "Place one real canary order to prove the live path end to end: an event contract limit far from the market (it should not fill), read back, then cancelled within the minute? Without it, place, read-back and cancel are proved only against the stub.";
      recommended = "Yes, once five paper days are in: a $0 expected cost, the owner approving it like any order.";
    };
    "crypto-venue" = {
      question = "Open a crypto account for trading around the clock: Kraken (passkey or authenticator, keys that trade without withdrawals, a stable NautilusTrader adapter) or Coinbase? It is your sign-up; nothing is deposited until its paper days hold.";
      recommended = "Kraken.";
      answer = "Public's own crypto (2026-11-08): with Kalshi it covers every hour on the account already held; Kraken (chosen earlier the same day) is not needed for now, only for lower crypto fees or perpetual futures.";
    };
    "mtm-election" = {
      question = "Elect section 475(f) mark-to-market for 2027 (trader tax status), or not? The statement is due by 2027-04-15 and cannot be made late.";
      recommended = "Decide with the accountants once paper and live results show trading volume.";
    };
    "trading-entity" = {
      question = "Trade on the personal account or the LLC's?";
      answer = "The personal account (public-mirazo) for now (2026-11-07); the trader's tax status is the bank's to settle.";
    };
    "trading-limits" = {
      question = "Trading limits beyond the paper gate: seed, risk, margin, options level?";
    };
  };
}
