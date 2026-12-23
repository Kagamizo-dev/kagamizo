# modules/steam in the shell's library (../shell): a card on the play shelf
# for the Steam client, and a Settings row under System.
{
  shell.base."steam" = {
    section = "system";
    why = "Steam client and Linux performance tuning";
  };

  shell.apps."steam" = {
    name = "Steam";
    category = "play";
    kind = "native";
    module = "steam";
    command = "steam";
    targets = [ "yoga-c940" ];
    description = "Valve's game client, with gamescope, mangohud and gamemode";
  };
}
