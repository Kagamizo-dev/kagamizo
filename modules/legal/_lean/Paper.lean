/-
The legal module's paper: every entity's legal record as typed declarations,
the private values kept in Proton Pass, Typst documents rendered from the
record, Northwest's read-only view projected into the repository, and the
Lean rule that a record is complete for its standing.
Checked by checks.paper-legal (../../repo/papers.nix).
-/
open Kagamizo.Paper

def paper : Paper := {
  module := "legal",
  title := "The legal record as typed declarations: documents from the record, private identifiers in Proton Pass, and a Lean completeness rule",
  abstract := "A company's formation facts, EIN, owners, registered agent and papers live across state portals, the IRS and a registered agent, and a bank or broker asks for them in letters and forms that must agree. This module types every entity's legal record, names where each private value lives in Proton Pass rather than storing it in the public repository, renders fact sheets, KYC letters, W-9 prefills and operating-agreement summaries from that record with Typst, prepares the missing Pass items, projects Northwest's read-only answers, and has Lean decide that every declared record is complete for its standing.",
  authors := ["upkeep"],
  date := "2026-12-23",
  sections := [
    { kind := .purpose,
      body := "Opening a bank, broker or merchant account asks the same facts again and again: legal name, state and date of formation, filing number, EIN, owners and shares, registered agent and the papers that prove them. Kept in scattered portals and inboxes, those answers drift between documents, and a public repository cannot hold the identifiers themselves. The module answers with one typed record per entity, holding the public facts directly and naming the Proton Pass item that holds each private identifier, so every letter or form is generated from a single declaration and the values are read only at render time.",
      cites := ["nix", "proton-pass"] },
    { kind := .lifecycle,
      body := "Declared in legal.records.<entity>: purpose, organization (management, members with percents summing to 100, managers exactly when manager-managed), formation state and item, EIN item, registered agent account, addresses, tax classification inherited from money.tax, and documents with kind, title, vault and item. Evaluation asserts the rules and builds legal.checked with legalName, kind, status and domains. Built: the legal-render wrapper over Typst and jq, legal-documents under secretspec profile legal, legal-prepare over pass-cli, and legal-sync over northwest. Run: prepare fills missing Pass items, documents renders one PDF from the record, sync writes the projected view. Changed: a declaration change and a rebuild; retired: remove the entity's record and its prepared items.",
      cites := ["nix", "typst"] },
    { kind := .pipeline,
      body := "checks.legal-record renders the declared records as Lean facts after Record.lean, has Lean decide that all_complete holds, and then renders every template for every entity with placeholder values, checking each PDF is non-empty; the renders are discarded because a PDF embeds its creation time. checks.paper-legal holds this paper to the module, while languages, languages-ratchet, paths, paths-scan, plan and secretspec-toml hold the tree, the paths, the plan and the secret declarations. legal-prepare, legal-documents, legal-render and legal-sync are packages in the flake. Nothing runs against live Northwest or Proton Pass in CI: legal-sync needs a Northwest session and legal-documents needs the owner's Pass key provider, so both are run by hand on the owner's machine.",
      cites := ["lean", "typst", "nix"] },
    { kind := .agents,
      body := "upkeep owns the declarations, the Lean model and the renderers, and review holds the templates and the completeness rule because a wrong share or missing formation paper surfaces only when a bank asks. security reviews the boundary because the EIN, filing number and formation date are console credentials: they live in Proton Pass items in the entity's own vault, are declared as secrets with issuer human:console-credential, and never enter the Nix store. legal-jingzo and legal-mirazo read the rendered documents and own filings and account agreements in their charters, while the owner is the only one who pastes a private value into Proton Pass and signs a filing. No agent may write an identifier into the repository.",
      cites := ["proton-pass", "typst"] },
    { kind := .tools,
      body := "legal-prepare plan lists every item the record names and whether it exists; apply creates the missing custom API-credential items (EIN in Secret, formation filing number in Secret and US-XX YYYY-MM-DD in Permissions) and one note per declared document, idempotently. legal-documents list prints the catalog; render <entity> <doc> OUT.pdf runs under secretspec profile legal and calls legal-render, which validates the document name, copies the Typst templates into a mode-700 temporary directory, merges the public record with values read from the environment inside jq, compiles one PDF, and removes the directory. legal-sync calls five read-only Northwest tools per company and writes a projected JSON file. None prints a private value.",
      cites := ["typst", "w9", "proton-pass"] },
    { kind := .data,
      body := "The declaration is the data: three entities today, QSearch LLC (jingzo, active) with its purpose, single-member organization, formation item, EIN item and formation documents; Kagamizo LLC (kagamizo, planned) with its purpose and member-managed organization; and the owner (mirazo, natural person) with passport, resume, education and W-2 documents. Public outputs are legal.public as JSON, the document catalog, and legal-sync's modules/legal/_json/<entity>.json, a closed set of keys with anything shaped like an EIN or SSN redacted. Private inputs arrive only as environment variables EIN_*, FILING_NUMBER_* and FORMED_* from the legal secrets profile; the repository stores no identifier, no PDF and no private address.",
      cites := ["w9", "sha256", "proton-pass"] },
    { kind := .design,
      body := "Three layers. Lean's Record.lean models Status, Management, Member, DocumentKind, Document and Record, with organized, holds, stateKnown, plannedComplete, formedComplete, activeComplete and completeFor; a person needs nothing, a planned or forming company states purpose, a valid organization and a known state (declared or in its formation item), and an active or dissolved company adds the formation item, EIN item, registered agent and formation document. Nix types the declaration, enforces the same invariants at evaluation and renders the records as Lean facts. Typst templates read one JSON value from sys.inputs.data; the renderer keeps private values in a mode-700 temporary directory and passes them through jq from the environment, never on a command line or in the store.",
      cites := ["lean", "nix", "typst"] },
    { kind := .guarantees,
      body := "active_complete_planned: a record complete for active is complete for planned, so forming a company never loses what the plan required. organized_sum: an organized record's member shares sum to exactly 100. planned_state_known: a complete plan knows its state either as a public declaration or through its formation item. active_holds_formation: an active record holds a formation document. The check also decides all_complete over the rendered declarations, and Nix evaluation separately asserts that an organization has a member, percents sum to 100, entities are unique, managers are set exactly when manager-managed, a planned entity has no formation item, and the registered agent exists in accounts.held. A violation fails evaluation or the build, never a bank letter.",
      cites := ["lean", "nix"] },
    { kind := .performance,
      body := "One perf target is declared: legal-record, kind build, attribute checks.x86_64-linux.legal-record. Its method is Lean deciding each record complete for its status, plus eleven Typst renders with placeholder values (four documents each for the two companies and three for the person). The cost moves with the number of entities and templates, not with private data or a network call, and is small: three records, ten document kinds and four templates. The backlog records a known flaw: Typst embeds a creation timestamp and document ID, so rebuilding the check differed in the cache workflow; the plan pins both from the declarations and moves the render into a Rust builder, which also closes the shell language exception.",
      cites := ["lean", "typst"] },
    { kind := .priorWork,
      body := "The module applies the repository's declaration-and-render pattern, drawing on Nix's purely functional deployment model so the same typed record yields the same documents and the store holds no private value. Typst is the typesetting system chosen for its programmable templates and JSON inputs, and its command-line compile step reads the record as one file. The W-9 prefill follows the IRS Form W-9 revision of March 2024 rather than reproducing the form, and the private identifiers live in Proton Pass items as the repository's secret discipline requires. Lean 4 supplies the small kernel-checked model of standing and completeness, following the same shape as the other module papers in this repository.",
      cites := ["nix", "typst", "w9", "lean", "proton-pass"] },
    { kind := .gaps,
      body := "Four gaps remain. First, legal-record is not deterministic: Typst writes a creation timestamp and document ID, so the cache workflow's rebuild fails; the backlog item upkeep/deterministic-legal-record pins both and moves the render into a Rust builder. Second, legal-sync has not been run against live Northwest because no Northwest session is stored yet, and its five tools return arguments-taking calls that answer nothing until mapped. Third, sending documents by mail is not available: agents cannot send mail yet, so rendered PDFs go to Proton Drive or a Matrix room by hand. Fourth, the plan's legal-twin (goods rules, eCFR and tariff corpus) and the LLC comparison remain future work, and the private addresses and identity numbers are never rendered into the repository.",
      cites := ["typst", "sha256", "proton-pass"] }
  ],
  citations := [
    { key := "lean", title := "The Lean 4 Theorem Prover and Programming Language", authors := ["Leonardo de Moura", "Sebastian Ullrich"], year := 2021, source := .doi "10.1007/978-3-030-79876-5_37" },
    { key := "nix", title := "The Purely Functional Software Deployment Model", authors := ["Eelco Dolstra"], year := 2006, source := .url "https://edolstra.github.io/pubs/phd-thesis.pdf" },
    { key := "typst", title := "Typst documentation", authors := ["Typst GmbH"], year := 2026, source := .url "https://typst.app/docs/" },
    { key := "w9", title := "About Form W-9, Request for Taxpayer Identification Number and Certification", authors := ["Internal Revenue Service"], year := 2024, source := .url "https://www.irs.gov/forms-pubs/about-form-w-9" },
    { key := "proton-pass", title := "Proton Pass documentation", authors := ["Proton AG"], year := 2026, source := .url "https://proton.me/support/pass" },
    { key := "sha256", title := "FIPS PUB 180-4: Secure Hash Standard (SHS)", authors := ["National Institute of Standards and Technology"], year := 2015, source := .doi "10.6028/NIST.FIPS.180-4" }
  ],
  theorems := ["active_complete_planned", "organized_sum", "planned_state_known", "active_holds_formation"],
  perf := ["legal-record"],
  checks := ["legal-record", "paper-legal", "languages", "languages-ratchet", "paths", "paths-scan", "plan", "secretspec-toml"],
  packages := ["legal-documents", "legal-prepare", "legal-render", "legal-sync"],
  agents := ["upkeep", "review", "security", "legal-jingzo", "legal-mirazo"]
}
