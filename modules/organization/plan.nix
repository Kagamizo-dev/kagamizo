# The organization module's plan items and owner decisions; modules/plan aggregates
# them (plan.items, plan.decisions) and checks.plan proves the whole coherent.
{ ... }:
{
  plan.items = {
    "make/bom" = {
      track = "make";
      order = 3;
      title = "Every twin's bill of materials, process and tolerances";
      dependsOn = [ "make/cad" ];
    };
    "make/bounded-steps" = {
      track = "make";
      order = 13;
      title = "No unbounded step: every step of a path has a deadline and a breach action, proved (logistics.sla)";
      status = "active";
    };
    "make/cad" = {
      track = "make";
      order = 2;
      title = "CAD as code (build123d, FreeCAD), exported to twins and item models";
    };
    "make/inventory" = {
      track = "make";
      order = 1;
      title = "The inventory as typed items";
      blocked = "owner-decision";
      decision = "inventory";
    };
    "make/quotes" = {
      track = "make";
      order = 4;
      title = "Quotes from suppliers' APIs and translated requests, typed on materials, machine time and labour";
      dependsOn = [
        "make/bom"
        "data/translation"
        "data/logistics-team"
      ];
    };
    "make/rfq-send" = {
      track = "make";
      order = 9;
      title = "Send each request for quotes through the supplier's own channel, from a Proton alias, once the owner approves";
      dependsOn = [ "make/should-cost" ];
    };
    "make/should-cost" = {
      track = "make";
      order = 8;
      title = "Should-costs: bills of materials, machine time and labour, priced from ILOSTAT and suppliers' quotes";
      status = "active";
    };
    "make/spec-previews" = {
      track = "make";
      order = 10;
      title = "Every specification previewed: images through OpenRouter, a 3D model, a Rust viewer to turn it around";
      dependsOn = [ "make/outfit-spec" ];
    };
    "make/twin-graph" = {
      track = "make";
      order = 14;
      title = "The product as a graph of twins (material, part, technique, machine, line, route); its price the sum over the graph, each leaf priced by a source a machine reads";
      dependsOn = [ "make/should-cost" ];
    };
  };
}
