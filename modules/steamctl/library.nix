# modules/steamctl in the shell's library (../shell): an app card on the play
# shelf for the lifecycle CLI, and a Settings row under System.
{
  shell.apps."steamctl" = {
    name = "Steam lifecycle";
    category = "play";
    kind = "module";
    module = "steamctl";
    description = "Store search, app details, deals, the library and the player profile, as typed JSON";
  };

  shell.base."steamctl" = {
    section = "system";
    why = "the Steam lifecycle as one typed CLI (store, library, deals)";
  };
}
