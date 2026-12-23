# modules/minecraft in the shell's library (../shell): a card on the play
# shelf for the launcher, and a Settings row under System.
{
  shell.base."minecraft" = {
    section = "system";
    why = "Minecraft launcher and Java runtime";
  };

  shell.apps."minecraft" = {
    name = "Minecraft";
    category = "play";
    kind = "native";
    module = "minecraft";
    command = "prismlauncher";
    targets = [ "yoga-c940" ];
    description = "Minecraft through Prism Launcher";
  };
}
