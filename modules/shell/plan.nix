# The shell module's plan items and owner decisions; modules/plan aggregates
# them (plan.items, plan.decisions) and checks.plan proves the whole coherent.
{ ... }:
{
  plan.items = {
    "apps/cli-settings" = {
      track = "apps";
      order = 8;
      title = "Every app's settings declared and set through its CLI";
      dependsOn = [ "apps/restructure" ];
    };
    "apps/domains" = {
      track = "apps";
      order = 7;
      title = "Every app its own page as well as its card, at its own domain (<app>.jingzo.org by default)";
      dependsOn = [ "apps/restructure" ];
    };
    "apps/library-rule" = {
      track = "apps";
      order = 2;
      title = "Lean: every module is an app with a team";
      dependsOn = [ "apps/restructure" ];
    };
    "apps/restructure" = {
      track = "apps";
      order = 1;
      title = "Regroup the 64 modules: apps, providers inside apps, the OS, Settings and build tooling";
    };
    "shell/account-dashboards" = {
      track = "shell";
      order = 11;
      title = "A page per account, with its live numbers";
      blocked = "credit";
      backlog = "design/account-dashboards";
    };
    "shell/app-views" = {
      track = "shell";
      order = 8;
      title = "Every app draws its own view, live data included";
    };
    "shell/home-subdomain" = {
      track = "shell";
      order = 13;
      title = "The homepage at home.jingzo.org";
      dependsOn = [ "shell/os-web" ];
    };
    "shell/horizontal" = {
      track = "shell";
      order = 3;
      title = "Horizontal tiling: apps as columns swiped left and right, a workspace per mode";
    };
    "shell/launchers" = {
      track = "shell";
      order = 4;
      title = "Launchers: a card that opens its own library of titles, with artwork";
      dependsOn = [ "shell/horizontal" ];
    };
    "shell/os-web" = {
      track = "shell";
      order = 7;
      title = "Serve the shell at os.jingzo.org behind Access";
      status = "done";
      backlog = "upkeep/shell-web";
    };
    "shell/settings-layout" = {
      track = "shell";
      order = 10;
      title = "The status page laid out as settings";
      blocked = "credit";
      backlog = "design/settings-layout";
    };
    "shell/status-overflow" = {
      track = "shell";
      order = 12;
      title = "Fix the status page's horizontal overflow at 390 px";
    };
    "shell/templates" = {
      track = "shell";
      order = 2;
      title = "Views from existing open-source templates and kits (pixel art, game UI, dashboards), never drawn from scratch; game-like ease: save states, nothing lost, always a way back";
      dependsOn = [ "shell/theme" ];
    };
    "shell/theme" = {
      track = "shell";
      order = 1;
      title = "The theme: retro pixel art with depth, academic type, a gaming and media feel; fonts, palette, sprites and icons for the shell and every app";
    };
    "shell/trading-launcher" = {
      track = "shell";
      order = 6;
      title = "The trading launcher over Public, Mercury and NautilusTrader";
      dependsOn = [
        "shell/launchers"
        "trading/nautilus-rust"
      ];
    };
    "shell/web-offline" = {
      track = "shell";
      order = 14;
      title = "The installed web app working offline, without JavaScript of ours";
      blocked = "upstream";
    };
    "shell/web-perf" = {
      track = "shell";
      order = 5;
      title = "A perf target for the web build";
      dependsOn = [ "shell/launchers" ];
    };
    "shell/where-local" = {
      track = "shell";
      order = 9;
      title = "Cards resolve to the Pi when it is reachable, to the host otherwise";
    };
  };
  plan.decisions = {
    "modules-are-apps" = {
      question = "Are there base modules beside the apps?";
      answer = "No (2026-11-07): modules are app launchers; programs such as tmux are dependencies inside the module that uses them; accounts are providers inside apps.";
    };
    "theme" = {
      question = "What is the look of the base image and every app?";
      answer = "Retro and a little academic, with a gaming and media feel: 2D pixel art drawn with depth, like a pixelated game seen in three dimensions; professional type for reading (2026-11-07). The design team owns it.";
    };
  };
}
