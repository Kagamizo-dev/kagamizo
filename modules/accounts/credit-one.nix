# The credit-one account, collapsed into modules/accounts (was modules/credit-one):
# its declaration and its shell registration, declared once here.
{ ... }:
{
  accounts = {
    roles.credit-one = [ "credit" ];

    capabilities.credit-one = {
      consumerApi = "flag";
    };

    plans.credit-one.consumer = {
      # annual fees are per card: money.creditLines
      billing = {
        value = "free";
        source = "https://www.creditonebank.com/credit-cards";
      };
      checked = "2026-11-01";
      capabilities = {
        # no consumer API
        consumerApi = {
          value = false;
          source = "https://www.creditonebank.com/";
        };
      };
    };

    # Its login moves onto finance@mirazo.org (Roadmap epic 5); identity-audit shows it
    # until it has.
    held.credit-one-mirazo = {
      provider = "credit-one";
      plan = "consumer";
      owner = "mirazo";
      status = "active";
      login = {
        item = "creditonebank.com";
        email = "finance@mirazo.org";
      };
    };
  };
  shell.services."credit-one".app = "bank";
}
