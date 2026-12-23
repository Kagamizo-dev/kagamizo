# The tmux module's plan items and owner decisions; modules/plan aggregates
# them (plan.items, plan.decisions) and checks.plan proves the whole coherent.
{ ... }:
{
  plan.items = {
    "media/tmux-media" = {
      track = "media";
      order = 9;
      title = "A tmux media studio preset: a named four-pane ingest/analyze/stems/edit workspace";
      status = "done";
    };
  };
}
