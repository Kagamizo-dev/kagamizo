# Minecraft launcher: Prism Launcher with a Java runtime for current versions.
{ pkgs, ... }:
{
  environment.systemPackages = with pkgs; [
    prismlauncher
    jdk21
  ];
}
