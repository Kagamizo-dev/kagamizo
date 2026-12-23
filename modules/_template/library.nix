# The example module in the shell's library (modules/shell): every module
# registers either a shell.base row (a Settings row), a shell.apps card (a
# page of its own), or shell.services inside another app.
{ ... }:
{
  shell.base."example" = {
    section = "infrastructure"; # system | devices | accounts | identity | governance | infrastructure | repository
    why = "one line on what the module does for the shell";
  };
}
