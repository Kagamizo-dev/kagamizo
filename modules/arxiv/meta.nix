# The arxiv module's identity in the module registry (modules/core): the
# base type every module inherits (modules/_template/meta.nix).
{ ... }:
{
  module.entries.arxiv = {
    kind = "app";
    title = "arXiv, where the research is published";
  };
}
