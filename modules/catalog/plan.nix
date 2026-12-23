# The catalog module's plan items and owner decisions; modules/plan aggregates
# them (plan.items, plan.decisions) and checks.plan proves the whole coherent.
{ ... }:
{
  plan.items = {
    "data/catalog-reader" = {
      track = "data";
      order = 6;
      title = "Rust readers for Shopify's Global Catalog, store UCP endpoints and WooCommerce's Store API";
      dependsOn = [ "data/keyless-verify" ];
    };
    "data/marketplaces" = {
      track = "data";
      order = 13;
      title = "eBay, AliExpress and Alibaba's open platform as typed sources";
    };
    "make/api-sheets" = {
      track = "make";
      order = 16;
      title = "A sheet per API with its life cycle, from found to retired; each provider's pages read whole from the host";
      dependsOn = [ "make/bounded-steps" ];
    };
  };
}
