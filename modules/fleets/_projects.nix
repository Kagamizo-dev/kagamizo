# The fleets that exist, by number. fleet-1 is the project the existing host
# lives in (its token is the one already in the Hetzner folder); new fleets are
# created in the Hetzner console, one project and one root token each.
{
  fleets.projects = {
    "1" = {
      tokenItem = "hetzner-project-token";
    };
  };
}
