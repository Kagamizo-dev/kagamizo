# The lightpanda module's plan items and owner decisions; modules/plan aggregates
# them (plan.items, plan.decisions) and checks.plan proves the whole coherent.
{ ... }:
{
  plan.items = {
    "agents/browser" = {
      track = "agents";
      order = 1;
      title = "Agents' own browsers: a headless engine per team (Lightpanda for speed, Chromium for full pages), Rust over CDP, every flow typed and governed by Cedar";
      backlog = "browser/engine-and-aliases";
    };
  };
}
