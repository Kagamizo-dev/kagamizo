/-
The accounts module's paper: every account typed on a plan, with its
capabilities and evidence, held accounts with owners, logins and payments,
sign-up dossiers and the signup CLI. Checked by checks.paper-accounts
(../../repo/papers.nix).
-/
open Kagamizo.Paper

def paper : Paper := {
  module := "accounts",
  title := "Every account typed on a plan: capabilities with evidence, held accounts with logins and payments, and sign-up dossiers prepared in Proton Pass",
  abstract := "The repository depends on dozens of third-party accounts, yet what each plan allows, who owns it, which address signs in, and what pays for it were assumptions scattered through prose. This module turns every account into a typed declaration: per-provider capability sets, dated plans with sources, held accounts with owners, logins, payments, passkeys and sign-ups, plus dossiers that map each sign-up field to its source or to the owner alone. Checked at evaluation time, it also builds the signup tool that prepares Proton Pass items before the owner authenticates.",
  authors := ["upkeep"],
  date := "2026-12-23",
  sections := [
    { kind := .purpose,
      body := "The repository acts on many third-party accounts: bank, credit card, brokerage, shopping, mail, research, platform and device providers. Without one typed place to say what each plan actually allows, whether a consumer API exists, how many domains or mailboxes are included, who owns the account, which address signs in and what pays for it, every module would guess differently and a wrong guess would fail only at run time. This module declares providers, plans and held accounts whole: each capability carries its value, the provider page that states it and the date last read, and each demand the rest of the repository makes is checked against the plan of the account that must satisfy it. It also declares the sign-up dossier fields and the signup CLI that prepares a Proton Pass item before the owner authenticates.",
      cites := ["nix", "nist-63b"] },
    { kind := .lifecycle,
      body := "Declared: options.nix defines the accounts options; provider files (amazon, chase, experian, google, ibkr, microsoft, paypal and others) declare their closed capability sets, dated plans with sources and held accounts; dossier.nix declares the field catalogue and the dossier rule; plan.nix adds plan items and owner decisions; signup.nix declares the signup command. Built: the signup shell application wraps jq and pass-cli and builds only while accounts.checked succeeds. Run: signup plan prints planned accounts with their findings and whether a vault item exists; signup prepare creates the login item in the owner's Proton Pass vault with a generated password when the account has its own login. Changed: a capability, plan, account or demand is a Nix edit and a rebuild. Retired: an account moves to status retiring with a migration source and is removed once closed.",
      cites := ["nix", "protonpass"] },
    { kind := .pipeline,
      body := "The module has no check of its own; its enforcement is evaluation. accounts.checked is readOnly and either returns the held accounts enriched with their plans' capability values or throws a list of problems, so any module reading it fails to evaluate when a plan lacks a capability, a demand exceeds a limit, a paid account has no payment, a login leaves its owner's domains or two accounts share a login. The dossier rule appends to governance.problems, which checks.governance-cedar decides. checks.module-contract holds the module's meta.nix identity, checks.plan validates its plan items and decisions, checks.papers holds this paper to the module, and checks.secretspec-toml holds the secret profile shape. The signup package is built in the same per-system output as the rest of the flake.",
      cites := ["cedar", "nix"] },
    { kind := .agents,
      body := "upkeep owns the module: the option types, the provider declarations, the dossier catalogue and the signup tool. accounting-mirazo holds the bank, credit, brokerage and payment declarations because a wrong owner, card or billing value is an accounting error, and the payment rules enforce that a non-free plan names exactly one payer whose card belongs to the account's owner unless a between declaration says otherwise. security reviews the login and credential declarations because they name Proton Pass items, passkeys and the addresses that sign in, and because the signup tool writes to the owner's vault. review holds the evaluation rules and the plan items. The owner is involved only for what is truly human: the password or passkey, second factors, a liveness check and approving the final submission.",
      cites := ["nist-63b", "protonpass"] },
    { kind := .tools,
      body := "signup plan lists every planned account that has a signup, showing provider, plan, handle, email, form URL, credential mode, whether the vault item exists and the recorded findings with their sources and dates. signup prepare creates the login item in the owner's Proton Pass vault through pass-cli, with the email, handle and URL, generating a password when the credential mode is password and skipping the item when it already exists. accounts.checked exposes the checked held accounts to the rest of the repository; governance-authorize later confirms the login item's address and the credential item's field names and kinds before any action. The shell library exposes accounts as a Settings row, and the option types are the schema every provider module writes against.",
      cites := ["protonpass", "nix"] },
    { kind := .data,
      body := "The data is declarations, never secrets. Each provider declares a closed capability set of flags or limits; each plan states every capability with a value, a source URL and a checked date, plus billing free, subscription or usage with its source. Held accounts carry provider, plan, owner entity, status active, planned or retiring, payment (a Mercury card, an owner card, a waiver, an account balance or pending), optional signup with URL, handle, declared email, credential mode and findings, optional products enabled by hand with evidence, optional API credential item and template, and login item, address, passkey relying party and dated exception. The dossier catalogue names 29 fields marked person, entity, account or human, each with where it comes from; the dossiers table is empty today. Addresses and item titles are stored; passwords, tokens and second-factor seeds stay in Proton Pass.",
      cites := ["protonpass", "nist-63b"] },
    { kind := .design,
      body := "The design is a Nix module built from submodules and closed enums. Capability values are oneOf unsigned integer, the string unlimited or boolean, and fits rejects a boolean for a limit or a number for a flag. planProblems checks each plan against its provider's closed capability set, so a plan can neither omit a capability nor invent one. paymentProblems enforces exactly one payment source on a paid plan and checks card ownership; loginProblems enforces owner-domain addresses, uniqueness of provider plus email and a migration source for retiring accounts; signupProblems ties parent to credential parent; productProblems and demand checking enforce hand-enabled products; the dossier rule rejects a field whose of kind differs from the account kind. accounts.checked throws on any problem instead of exposing partial data.",
      cites := ["nix", "cedar"] },
    { kind := .guarantees,
      body := "The module states no Lean theorems; its guarantees are evaluation-time. A plan missing a capability, inventing one or giving it the wrong kind fails evaluation. A demand for a flag or count that the held account's plan does not cover fails with the capability, the plan value and the source URL. A non-free plan without a payment, or with two payment sources, fails; a card owned by another entity fails unless declared between them. A non-retiring account without an address on its owner's domains fails, as does any two accounts sharing a provider and login. A retiring account without migration.sources fails. A signup with credential parent exactly when parent is set is enforced. A product demand fails until the product is declared on the account. A dossier field of the wrong kind is a governance problem. The signup package cannot build unless accounts.checked succeeds.",
      cites := ["nix", "nist-63b"] },
    { kind := .performance,
      body := "No perf target is declared. Everything here is Nix evaluation and shell tooling: checking a few dozen accounts, plans, capabilities and demands takes milliseconds inside flake evaluation, and the signup package is a small writeShellApplication around jq and pass-cli. There is no runtime measurement because there is no service; the cost that matters is human, and the signup plan output exists to shorten it by showing what each account claims, which findings were recorded and whether its vault item is ready. The plan items track the larger flows, including agent-driven signups and IBKR Gateway, as future work rather than measured builds.",
      cites := ["nix", "protonpass"] },
    { kind := .priorWork,
      body := "The module follows Dolstra's purely functional deployment model: an account's plan and owner are declared once, and every consumer reads the evaluated declaration rather than repeating a fact. NIST SP 800-63B supplies the vocabulary for authenticators and assurance that the login declarations reflect: passwords, passkeys, second factors and the owner's human steps. WebAuthn is the standard behind the declared passkeys, with relying party ids and the two storage modes, engine-held or saved in the login item. Proton Pass is the vault whose items the signup tool creates and whose addresses governance-authorize later checks. Cedar is the policy language that consumes the governance actions and problems the module contributes, and the Nix module system is the type system that makes the declarations closed and checkable.",
      cites := ["nix", "nist-63b", "webauthn", "protonpass", "cedar"] },
    { kind := .gaps,
      body := "Several gaps remain. First, the module has no Lean model: its rules are Nix evaluation checks, so they are enforced when the flake evaluates rather than proved once in the kernel, and there is no module-specific Lean check. Second, accounts.dossiers is empty today and the dossier catalogue is a declaration plus a governance problem rule; the identity/account-dossiers and identity/signup-flows plan items still have to wire dossiers into agent-driven signups. Third, signup prepare only creates the vault item; filling and submitting the provider's form still needs the browser flow work. Fourth, IBKR Gateway is blocked on an owner decision and the credit bureau items wait on owner action. Fifth, some held accounts are still on old addresses or retiring, tracked by login exceptions and identity-audit rather than closed here.",
      cites := ["protonpass", "nist-63b"] }
  ],
  citations := [
    { key := "nix", title := "The Purely Functional Software Deployment Model", authors := ["Eelco Dolstra"], year := 2006, source := .url "https://edolstra.github.io/pubs/phd-thesis.pdf" },
    { key := "nist-63b", title := "Digital Identity Guidelines: Authentication and Lifecycle Management", authors := ["Paul A. Grassi", "Michael E. Garcia", "James L. Fenton"], year := 2017, source := .url "https://pages.nist.gov/800-63-3/sp800-63b.html" },
    { key := "webauthn", title := "Web Authentication: An API for accessing Public Key Credentials Level 2", authors := ["W3C Web Authentication Working Group"], year := 2021, source := .url "https://www.w3.org/TR/webauthn-2/" },
    { key := "protonpass", title := "Proton Pass documentation", authors := ["Proton AG"], year := 2026, source := .url "https://proton.me/support/pass" },
    { key := "cedar", title := "Cedar Policy Language documentation", authors := ["Cedar Project"], year := 2026, source := .url "https://www.cedarpolicy.com/" }
  ],
  theorems := [],
  perf := [],
  checks := ["module-contract", "plan", "governance-cedar", "papers"],
  packages := [],
  agents := ["upkeep", "accounting-mirazo", "security", "review"]
}
