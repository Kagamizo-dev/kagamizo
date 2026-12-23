# The trading module's team backlog briefs (modules/agents/backlog.nix checks
# them; modules/plan items name the dispatchable ones).
{ ... }:
{
  agents.backlog = {
    "upkeep/trading-trade-rust" = {
      kind = "code";
      status = "done";
      brief = ./_backlog/upkeep-trading-trade-rust.md;
    };
    "reverse-engineering/nautilus-rust" = {
      kind = "reverse-engineering";
      status = "done";
      brief = ./_backlog/reverse-engineering-nautilus-rust.md;
    };
    "research-jingzo/trading-paper" = {
      kind = "strategy";
      status = "done";
      brief = ./_backlog/research-jingzo-trading-paper.md;
    };
    "upkeep/trading-nautilus-rust" = {
      kind = "code";
      brief = ./_backlog/upkeep-trading-nautilus-rust.md;
    };
    "research-jingzo/weather-backtest" = {
      kind = "strategy";
      status = "active";
      brief = ./_backlog/research-jingzo-weather-backtest.md;
    };
    "research-jingzo/grounded-sources" = {
      kind = "strategy";
      brief = ./_backlog/research-jingzo-grounded-sources.md;
    };
  };
}
