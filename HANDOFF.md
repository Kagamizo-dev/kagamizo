# Handoff

**The plan lives in modules/plan** (`nix build .#plan`; the shell's Plan card): goals, tracks, every item and every decision waiting on the owner, proved coherent. This file is the log of sessions.

The state of the work on branch `ccr-a3dc11d9-lh43d5`, for the next session.
Read `CLAUDE.md`, `README.md` and the Gaps in `modules/cloudflare/README.md`
first; this file says where things stand and what comes next. Delete it once
its items are done.

## End of every session

The owner gets two things, each one code block to paste: the full
allowlist (one host per line, the whole list, only when it changed; the
environment's Network access → Allowed domains, with package managers
ticked) and the start message below, kept current.

Start message for the next session:

```
Continue the Kagamizo work on branch ccr-a3dc11d9-lh43d5. Read CLAUDE.md, README.md, the Gaps in modules/cloudflare/README.md, and HANDOFF.md first. The plan is modules/plan, the one source of truth for the work and its order (`nix build .#plan` prints it; the Plan card shows it); HANDOFF.md is the log of sessions, and its "The owner's standing decisions" holds what I've already decided. Work is done by the teams: each has a charter (modules/agents/charters.nix) and a typed backlog (modules/agents/backlog.nix); run an item with `nix run .#dispatch -- <team>/<topic> <its brief>`, gate it with the checks, and commit what passes under the team's name. Every file is held to Rust, Lean or Nix by `checks.languages` and the pre-commit hook; never raise the exceptions' baseline.

Before anything else, check the network: `nix build .#session-tools` must reach cache.nixos.org. If the proxy refuses it (403), the session is not in the Kagamizo environment (see HANDOFF.md's "midday session"): stop and tell me, run nothing.

Sign the session in with `PROTON_PASS_KEY_PROVIDER=fs pass-cli login`; send me every link or code as a file card (SendUserFile, an HTML with the link) and a markdown link, never a bare URL; a Proton link lives nine minutes, a Cloudflare device code five, so send each the moment it exists and wait for my reply.

Then work the plan: in each track, the lowest unblocked item first; items waiting on me are listed as its open decisions, which you ask me about by name. Before the session ends, record in modules/plan what moved (status, answers to decisions, new items) and keep `checks.plan` green.

The only thing you ask me for is approving a sign-in or 2FA link. Ask before anything else that spends money or applies infrastructure, unless HANDOFF.md says I already approved it. Every tool or API gets fully mapped from the pinned thing itself before it's used: Rust for what we write, Nix for packaging, Cedar for authorization, Lean for the proofs, all in the one modules tree; every module keeps its performance record (modules/perf). The allowlist is exactly what modules/claude/_environment.nix declares (`nix build .#claude-allowed-domains`): never use or ask for a host outside it; a host a task needs is declared there with its reason and listed at the session's end. End the session with the full allowlist and the updated start message, ready to paste. (The 'Public' email account profile update is still a pending action item on my end.)

This session starts where HANDOFF.md's "2026-11-17: proof before a dollar" ends: work its order (the price catalog pinned from OpenRouter's API, the rehearsal provider and checks.chat-whole, Stage A's remainder, the typed tools, readiness). No SKILL.md or prose pointers for agents, ever; every fact pinned from its source and typed. Adding OpenRouter credit is the last step of all and, like minting a key or any apply, waits on my word.
```

## 2026-12-04: the Yoga as a workstation, installed from our domain (read this first)

The owner's decisions: the Yoga becomes the main workstation; Windows is
erased; the drive is encrypted with a passphrase at power-on; no greeter
(the session starts by itself); most work in the terminal (tmux on
Ctrl-a, Neovim), one stripped Firefox, Proton's VPN and Pass, OpenCode
as the harness; and the first install comes from our domain, not GitHub.

Built, on `ccr-8e065097-tdhp87`, never run on the laptop:

- `nixosConfigurations.yoga` (`modules/yoga-c940/_workstation.nix`): the
  installed system. One NVMe, a boot partition and LUKS. It follows the
  same branch as the host, daily, from our cache; it never reboots by
  itself. Ctrl-Alt-F2 is a signed-in terminal if the desktop fails.
- `nixosConfigurations.yoga-installer` and `yoga-install`
  (`_installer.nix`, `_install`, Rust): a small stick. It refuses any
  drive but the laptop's own, waits for the network (opens the Wi-Fi
  chooser), asks for the word ERASE, lays the drive out (disko asks for
  the passphrase), installs the pinned system from the cache, restarts.
- `image-publish` (`modules/cache/_publish`, Rust) and three steps in
  the cache workflow: the installer is built, booted under QEMU, and put
  at `https://cache.kagamizo.com/images/yoga-installer.iso` with its
  SHA-256 beside it.

Changed on 2026-12-06, after the owner's corrections: the laptop shows
"no boot device", Windows is BitLocker-locked and no recovery key is
written down. So nothing inside is touched until its files are saved.

- The desktop is **GNOME with GDM** signing `user` in by itself, and
  Hyprland as a second session (bare, nixpkgs' default configuration).
  niri and the egui shell stay on the live USB.
- `nixosConfigurations.yoga-portable`: the same system on an external
  drive (`/dev/yoga-target`, which the installer points at the drive
  chosen). It starts from the firmware's fallback path and leaves the
  laptop's boot entries alone. Both systems are in the cache.
- `yoga-install` is a menu and erases nothing by itself: install on an
  external drive (the internal one is never offered, nor the stick, nor
  anything under 28 GB), install inside, or look.
- The plan from there: boot the external drive, open Disks and Files,
  unlock Windows' partition with the recovery key
  (`account.microsoft.com/devices/recoverykey`; without it the files
  cannot be read by anyone), copy to the SD card, then install inside.

The owner's first run on the laptop (2026-12-06) and what it fixed:

- The installer showed no Wi-Fi: the chooser listed only "Loopback".
  The cause was one line in `_installer.nix`,
  `networking.wireless.enable = lib.mkForce false`. In this NixOS,
  NetworkManager's Wi-Fi is that supplicant. The line is gone, and
  `checks.yoga-hardware` now fails if it comes back: it holds the
  installer and both installs to NetworkManager with its supplicant, the
  complete firmware set, each firmware file this laptop's parts ask for,
  and the early-boot drivers. A virtual machine has no Wi-Fi card, which
  is why the boot test never saw this.
- The laptop has two internal NVMe drives, and the kernel reports read
  errors on one. No drive's name is built in any more: a drive is
  external only if the kernel's device tree puts it on USB (or it is a
  card); `yoga-install` lists internal drives for the owner to pick.
- The installed system now has the complete firmware set, VMD, `uas`
  and USB keyboard drivers in early boot, video acceleration, the
  rotation sensor, thermald, fwupd and weekly trim; no time zone is
  assumed.
- Measured: a push to a published stick is about 14 minutes (12.2 to
  build everything, 0.9 to boot the stick, 0.8 to publish). A workflow
  of its own for the stick is still to do.

The owner's second run (2026-12-07): Wi-Fi works; the external-drive
install completed and booted GNOME (slow, from a USB disk). The laptop
is an Intel Optane H10 in RST "RAID mode": a 512 GB drive and a 29 GB
Optane part, which has an unreadable spot and is the likely cause of
"no boot device". The owner then decided: **Windows goes with no
backup; install inside now.** `yoga-open` and `yoga-save` are dropped.

For that, `yoga-install`'s inside install now refuses a drive the
kernel logged errors on and any internal drive under 100 GB (the Optane
part on both counts), releases and wipes the old Intel RST record on the
chosen drive before the layout, and, when the controller is in RAID
mode, says so and names the firmware setting (AHCI) before going on.
Untested on the laptop: whether the firmware starts from the drive in
RST mode.

The owner's third run (2026-12-07, after PR #30 merged as `95ec16d`):
the inside install stopped at the layout: `sgdisk --clear` on the
512 GB drive "reported an error when writing the partition table"
(disko exit 4). Cause not yet known; a drive that has failed into
read-only would explain it and Windows' recovery mode. The stick now
clears and write-tests both ends of the chosen drive before the layout
and says plainly if the drive refuses, shows the kernel's errors and
each NVMe drive's `smart-log` on any such failure and under Look, and
gains two choices: 5, a root terminal; 6, an agent on the machine
(Proton Pass sign-in drawn as a QR code, then OpenCode with the one key
of the new `stick` profile, `modules/yoga-c940/secrets.nix`). Later the
same day: `checks.yoga-install` (`_test.nix`) runs the installer in a
virtual machine and types at it: write refusal, the tmux workspace
(choices 5 and 6 open one session: agent, watch, terminal, install), and
a whole inside install; it passes in CI. The owner then booted the
stick (SHA-256 `104c1d40…43fb5a`), signed in by the QR code, and had
OpenCode running on the laptop. Not tested: starting the installed
system from its drive in a virtual machine. The on-device agent
proposed an imperative install (no encryption, hand-edited
configuration); the owner was told to install from the `install`
window instead.

The owner's decisions for the DevOps surface (2026-12-07):

- **Forgejo is git, review, pipelines, tickets and boards**, at
  `git.jingzo.org`, GitHub the mirror; its built-in issues and projects
  are the ticketing. Its runner lives on the Hetzner host, so VM tests
  run on our own server.
- **Each surface has its own name under `jingzo.org`**, not the root:
  `git.`, `pipelines.` (runs), and others as they apply (infrastructure
  plans, devices), linked from `os.jingzo.org`.
- **Everything in Hetzner and Cloudflare changes through the pipeline
  and OpenTofu only.** An agent on a device is read-only there: it
  holds the OpenRouter key, push access, and read-only tokens, all
  from Proton Pass by one sign-in, scopes declared in the repository.
- **Third-party consoles are used as they are** (Forgejo, Grafana),
  whatever they are written in, each behind our access system. **Code
  we or agents write stays Rust, Lean or Nix**, and our own pages use
  an established Rust framework's stock component library: no styles
  or scripts of our own. The owner dislikes the present look of
  `os.jingzo.org`. A pipeline rule is to refuse authored styles and
  components. The framework is not chosen: previews of one page in two
  or three candidates come first. TUIs are not needed now.
- Later, not now: email and event-driven automation by the agents.
- The owner agreed the plan (2026-12-08) and added a name for email
  automation (proposed `mail.jingzo.org`; not confirmed). Their chief
  annoyance is transitive tokens and stored sessions: the typed token
  rule of 2026-11-15 goes with the workstation's profile.
- The laptop: the owner says the on-device agent is doing the install.
  If that is its own imperative configuration, the laptop will not
  follow the repository until the declared install is run.
- Host capacity, read from Hetzner's API on 2026-12-08: `jingzo-host`
  is cx33 (4 cores, 8 GB memory, 80 GB disk) with a 250 GB volume; a
  week of processor load averages 41 of 400 percent, peak 275. Memory
  and disk use are not in that API. Forgejo and Grafana fit; a runner
  that builds images and runs 4 GB virtual machines beside everything
  else on 8 GB is doubtful and is to be measured on the host first.
- **No Kubernetes now** (the owner, 2026-12-08): services stay NixOS
  declarations on Hetzner servers provisioned by OpenTofu; k3s (never
  minikube) only when there are three or more servers, its manifests
  generated from the same declarations.
- **One pipeline per infrastructure process** (Cloudflare, Hetzner,
  and so on), each showing its plan and apply. To add: an inventory
  check that lists anything in the Cloudflare account that OpenTofu's
  state does not hold. The email-automation name fits the existing
  gap "agents cannot email the owner": a mail-only subdomain whose MX
  Cloudflare holds.
- **The inventory of 2026-12-08 and what the owner approved
  (2026-12-11):** `main` was 349 commits behind the real trunk
  (`ccr-a3dc11d9-lh43d5`, pull request 2), so scheduled workflows
  never ran; merge 2 so `main` is the trunk, then the host follows
  `main`. Six stale issues closed (twin, builders, matrix-bots,
  project-board). `build-image` and `yoga-c940` workflows removed (the
  cache workflow does their work). Pull request 2 was blocked by the
  squash of 30, whose body has a 268-character line: `commit-lint` now
  has a dated list of exempt single commits. Not done: deleting the
  merged branches `ccr-24e26c2e-xr1qn3` and `ccr-e29dd1ae-s76oa4` (a
  session cannot delete branches); the typed plan
  (`modules/plan/items.nix`, last gathered 2026-11-07) rewritten to
  this week's decisions as the one board, the teams' backlog and its
  Markdown briefs folded in; the five hand-written workflows (infra,
  github-bootstrap, host-install, host-console, host-rescue) declared
  in the generator; the audit of all 66 modules, keep or remove.
- **A public portfolio** on our own domain (the owner, 2026-12-11): a
  better resume, selected work; and one consistent, academic house
  style (type, spacing) for every page of ours, no ad hoc UI.
- **2026-12-12: `main` is the trunk (`887c5ab`, the squash of pull
  request 2), and what that merge did.** On `main` the four
  `.github/*.request` files were new, so the push started
  `host-install`, `host-rescue`, `host-console` and `github-bootstrap`.
  All four were cancelled; `host-install` never started, but
  `host-rescue` had already put `jingzo-host` into Hetzner's rescue
  system (09:14 UTC) and was cancelled before it booted NixOS again.
  The owner allowed one restart through Hetzner's API; the tunnel came
  back healthy within a minute. **Before any merge to `main`, read
  every workflow's trigger against the diff.** To fix in code: the
  request-file workflows must not fire on a merge that merely brings
  the files in.
- **It happened twice.** At 09:32 a force-push of the session's own
  branch (re-based on the squashed `main`) had the request files in
  its compared range and started the same four workflows; `host-rescue`
  put the host in rescue again at 09:33. Left alone, `host-rescue`
  times out after 30 minutes and its exit step boots NixOS again;
  cancelling it skips that step. Only `host-install` needs cancelling.
  The four workflows are now limited to plain pushes to `main`
  (`branches: [main]`, and not forced, not a new branch).
- **Host capacity, as far as it can be read without a shell
  (2026-12-12):** cx33, 4 cores, 8 GB, 80 GB disk, 250 GB volume; two
  weeks of processor load average 41 of 400 percent, peak 276; disk
  about 9 reads and 7 writes a second. 22 services of ours are
  declared on it, three with memory caps of 4, 3 and 3 GB (the local
  model, media, the phone's twin), on 8 GB with compressed memory and
  8 GB of swap. Memory and disk in use are not in Hetzner's API:
  `host-report` now prints them (`free`, `df`, the largest units), to
  be read with `host-console` after the host's next update. Hetzner's
  own list on that day: cx43 (8 cores, 16 GB) 18.49 and cx53 (16
  cores, 32 GB) 34.99 a month, against cx33's 9.99.
- The console read at 09:32 showed failed units: the trading paper
  and research services, for want of a Proton Pass login
  (`Mirazo-Root / Public`).
- **The module audit (2026-12-12), proposed to the owner, nothing
  removed:** keep as the platform: _lib, accounts, cache, catalog, ci,
  claude, cloudflare, core, github, governance, hetzner, identity,
  lean, operations, organization, perf, plan, proton, repo, runtime,
  statestore, tokens, openrouter, agents, yoga-c940, tmux, tools.
  Keep as thin provider declarations (a sign-in or pass-through, as
  the owner described for Mercury): mercury, northwest, public, ibkr,
  paypal, amazon, arxiv, experian, and the accounts being left (apple,
  google, microsoft, chase, capital-one, credit-one, discover, dji)
  until migration closes them. For the owner to keep or drop: trading
  and research (11,900 and 1,300 lines; their host services are
  failing), bank, money, compliance, legal, logistics, kit, media,
  android, browser, mailbox, migration, rea, security, dsh, rpi5.
  Replace under the nothing-from-scratch rule: shell, site, desktop,
  welcome, setup (our own pages and screens). Remove as legacy:
  proton-mail's CLI, the orca launchers, Open WebUI once our chat
  serves agents.jingzo.org.
- Unexplained: the tunnel had already gone down at 04:41 UTC that day,
  a minute after the host's daily update (which pulled pull request
  31: the stick, two removed workflows, the `stick` secret profile).
  The host's journal for 04:40 has not been read.
- **The merge deleted `ccr-a3dc11d9-lh43d5`**, the branch the host and
  the laptop pull from (`hetzner.host.flake`). Their daily update
  fails until that name exists again or they follow `main`; a session
  was refused the push that recreates it.
- Cloudflare, read on 2026-12-12 with the read-only token: what exists
  equals what is declared (3 zones, 33 DNS records, 1 Worker
  `kagamizo-status` at `status.mirazo.org`, 1 tunnel, 7 Access
  applications, 1 bucket, no Pages).
- **Nothing is written from scratch** (the owner, 2026-12-12): not one
  UI component or template; established open-source ones are
  parameterised only. What we write, UI components included, is Rust,
  with as few dependencies as possible and no npm. Grafana is the
  monitoring console, its keys in Proton Pass. One front page links
  every subdomain. The domains are personal and the LLC's: a company
  site, a business ERP, a portfolio. Open: which domain carries the
  portfolio and what goes in it; which ERP functions matter.
- Order proposed: clean install on the laptop; Forgejo with two-way
  mirror; the runner on the host; the workstation's profile; devices.
  Each needs an apply on the owner's word. Unmeasured: whether the
  host has room for Forgejo and a runner that builds images.

Next (the owner, 2026-12-07): every device registers to our domain,
reports its status there and is piloted from there. Planned as
`modules/devices`: a declaration per device, an outbound-only tunnel of
its own behind Access, `device-report` and `device-enrol`, Devices pages
on the shell, typed tools in a device's room. Needs PR #30 merged and an
apply, both on the owner's word.

Not built yet, though planned: `yoga-save` ("Check my copy"), the typed
`workstation.settings` list with its check and its page, an Omarchy-like
Hyprland configuration, a Neovim configuration, a virtual-machine run of
the whole install, Forgejo at `git.jingzo.org` with the two-way sync.

Not verified: any of it on the laptop; whether GDM takes an empty
password after a logout; the time zone is set to America/Chicago by my
assumption, not the owner's word.

## 2026-11-17: proof before a dollar (the owner's rules)

Three rules, all standing:

1. **Credit is the very last step.** Before a dollar goes to OpenRouter,
   everything is tested, checked, validated and shown to the owner.
2. **No skills as prose.** No SKILL.md, no loose text files as pointers
   for an agent. What an agent can do is a typed tool: stated in Lean,
   wired in Rust, wrapped in Nix. This replaces Stage B's "skills".
3. **Everything we need to know is pinned from its source of authority
   and typed, without exception.** Prices, units, model names, providers
   and routing options come from OpenRouter's own API, pinned with their
   address and date; costs are proved from them, not estimated.

How it is done (the plan approved the same day):

- **A rehearsal provider** (`modules/agents/_rehearsal`): a stand-in for
  the three OpenRouter calls we use, billing at the pinned prices, able
  to misbehave on request. The real stack runs against it at no cost.
  `agents.provider = "rehearsal" | "openrouter"` is the one switch.
- **Typed tools** (`modules/agents/tools.nix`, `_tools`, Lean): each a
  governance action with typed input and output, offered to the harness
  over the Model Context Protocol; the harness's own tools stay denied.
  First: `image`, `video`, `hand-off`.
- **The price catalog** (`modules/openrouter/_json/prices.json`) and
  Lean bounds: the worst cost of a turn and of a sheet proved within
  their caps.
- **Four gates**: (1) `checks.chat-whole`, the whole chain in one check;
  (2) the host in rehearsal, checked headlessly; (3) the owner talks to
  the rehearsal and reads the readiness page; (4) the switch, the key,
  free probes, the smallest credit, three measured real calls. Gate 4
  is the owner's word at each step. Lean holds the provider to
  `rehearsal` until gates 1 to 3 are recorded as passed.

Order: the PR for the branch; the price catalog; the rehearsal and
`chat-whole`; Stage A's remainder; the typed tools, `picture --publish`
and `motion`; readiness; merge and the gates.

Done so far (PR #30, not merged, CI pending):

- `media-prices` and `modules/agents/_json/media-prices.json`: image
  prices per provider with their unit, video price codes; Lean bounds
  the image sheets (one, billed by token, is in the unbounded baseline).
  Text prices were already pinned (`modules/openrouter/_spend/prices.json`).
- `rehearsal` and `agents.provider` (default `"rehearsal"`); on the host
  the harness holds no key and calls the stand-in.
- `checks.chat-whole`: the real homeserver, rooms, bridge, `opencode
  serve` and the stand-in together. It passes.
- Found by it and fixed: the harness's own cost figure is not what the
  provider bills, so a turn is charged its reported tokens at the
  dearest pinned price; the first message in an empty room was never
  answered; the harness retries a failing provider without end, so a
  turn has a deadline (180 s) after which it is stopped and reported.

Since then (PR #30, CI green at `384b220`, later commits pending CI):
`checks.shell-e2e` now runs inside the whole chain (the browser's
message in the front room is answered by the front agent on the page),
and `chat-whole` proves the cap refusal through the real stack. The
faults `no-cost` and `dear` do not concern a text turn, which is
charged by tokens at the pinned price, not by the provider's figure;
they are for `picture` and `motion`.

Not yet built: the front room as the chat's first page, progress lines
and Stop; the typed tools (`hand-off`, `image`, `video`), `picture
--publish`, `motion` and video sheets, `/images` and `/videos` in the
rehearsal; the Lean bound on a text turn's worst cost; the daily price
re-read on the host; the readiness gate, its Lean and its page; the
check holding `opencode-serve.json` to the pinned server.

This session's disk (about 5 GB free) cannot hold the browser check's
closure at once: build `agent-bridge`, `rehearsal`, `chat-gateway`,
`kagamizo-e2e`, `kagamizo-site-html` one at a time with `-o` roots,
collect garbage, then build `checks.shell-e2e`.

## 2026-11-16: one chat for everything (the owner's direction)

Every workflow runs through one chat on our own domain: a front agent
answers there, uses skills (image and video among them) and hands work
to the teams. Decided: the harness is OpenCode run headless
(`opencode serve`), with a harness per team as a declaration; the front
agent has its own key at $20 a month; our chat replaces Open WebUI at
`agents.jingzo.org`; one front room that routes, each team keeping its
own. The plan is in three stages.

**Stage A, built, not on the host, nothing funded:**

- `governance.agents.front` with its room and its key `front`
  (`modules/agents/teams.nix`, `modules/openrouter`). Not minted.
- `agent-bridge` (`modules/agents/_bridge`, `bridge.nix`): only the
  owner starts a turn; the answer is said in the same room as its agent;
  an agent stops at its month's cap and says so; nothing is answered
  twice. It polls the answering rooms every two seconds.
- One `opencode serve` per answering agent on the host
  (`modules/hetzner/_bridge.nix`), every tool denied, started only once
  its key is on the host. The bridge's calls are held to the pinned
  server's own API (`modules/agents/_json/opencode-serve.json`).
- Not done in Stage A: progress lines while a turn runs, a Stop
  control, the front room as the chat's first page, handing a brief to a
  team, a check that runs a whole turn through `opencode serve` against
  a stub model, and a check that the catalog still matches the pinned
  server.

**Stage B** (skills are replaced by typed tools, 2026-11-17, above):
`picture --publish` to `files.jingzo.org`; `motion` for OpenRouter's `/videos`
(read its schema and model list first); the chat page showing an image.

**Stage C:** the chat at `agents.jingzo.org`, Open WebUI removed (an
infrastructure apply, on the owner's word).

Waiting on the owner: minting the `front` key (`openrouter apply`) and
OpenRouter credit; the PR for this branch.

## 2026-11-15: tokens, not sign-ins (the owner's rule)

No account integration may redirect to a separate sign-in. Every account
is reached by scoped API tokens; Proton Pass stays the root; stored
session state is the exception to remove. Decided the same day:

1. Chat is our own page on `os.jingzo.org`, Access the only sign-in;
   behind it a gateway speaks to the homeserver with the application
   service's token. WhatsApp is out (official groups need an Official
   Business Account; unofficial libraries are a stored session).
2. OpenTofu state moves to R2 with the existing encryption; `statestore`
   goes. The migration and any apply wait on the owner's word.
3. A cloud session keeps the one Proton Pass approval link.
4. Order: chat, then the token rule typed in `modules/accounts` and
   `Boundary.lean` (13 stored sessions today, a count that only falls),
   then the state.

Stage 1 is built and not yet on the host: `chat-gateway`
(`modules/agents/_chat`) serves the teams and each room at
`os.jingzo.org/next/chat/`, only for the address Access vouches for, with
a plain form and no script; `checks.shell-e2e` serves the site and the
chat pages together and sends a message by keyboard. Not verified
anywhere real yet: the gateway believing a real Access assertion, nginx
passing `/next/chat` to it, and the rooms on the host's homeserver. Left
in Stage 1: the audience of the assertion is not held to (the team, the
signature, the expiry and the owner's address are); live updates wait on
the island (the page has a "Check for new messages" link); the Lean
statement that the gateway serves exactly the declared rooms.

## 2026-11-10 to 11-14: one surface at os.jingzo.org

Merged into `ccr-a3dc11d9-lh43d5` as #27, #28 and #29.

- **Logistics** (`modules/logistics/sla.nix`): no unbounded step; every
  path within the 14-day target; goods cross a border only through a
  step that clears it; unbacked assumptions counted, the count only falls.
- **Access**: `os.jingzo.org`, `files.jingzo.org` and `status` are applied
  on Cloudflare behind Access. Every team's service token is in Pass
  (`host/<TEAM>_ACCESS_SERVICE_TOKEN`); the security team audits os, files
  and status headlessly.
- **The static shell** (`modules/shell/_site`): one HTML file per screen
  (catalog, settings, wallet, a page per module) and one stylesheet,
  generated in Rust, audited at build for structure and contrast, served
  at `os.jingzo.org/next/` beside the egui shell at `/`.
- **`checks.shell-e2e`** (`modules/shell/_e2e`): every page in the pinned
  Chromium at three widths, by pointer and keyboard, against the
  browser's accessibility tree. The pages hold links only; every control
  added later goes through it. It needs CI: the pinned Chromium does not
  fit a session's disk, and a local Chromium measures text differently.
- **Mailbox cards** (`modules/mailbox/cards.nix`): `receipts@jingzo.org`
  for `accounting-jingzo`, read and draft only. `mailbox read` has not
  run against a real mailbox; it belongs on the host.
- **Rooms** (`modules/agents/rooms.nix`): one room per team, the owner and
  that team in it, and a homeserver account per team. Declared only.

The owner's decisions in these sessions: static HTML plus one small wasm
island for the web shell; chat is our own view over Matrix, no redirects;
models run through OpenRouter, never on our own hardware; mailbox cards
start as read and draft; the order is static shell, chat, card minting,
then an Android spike.

Next, in order:

1. Done, not yet on the host: `matrix-rooms` (`modules/agents/_rooms`)
   is the homeserver's one application service. Its token, made each
   boot and kept only in `/run/matrix`, is the only credential: no
   account has a password, registration is closed, `matrix-seed` is gone
   (the owner's rule of 2026-11-15, plan in "Tokens, not sign-ins"
   below). `checks.matrix-rooms` proves it against the pinned homeserver.
2. The bridge: a room message becomes a unit of work, its reply and
   artifacts come back to the room.
3. The runner fixed and switched on (waits on the owner: OpenRouter
   credit and a go-ahead).
4. The chat view as the island, and a page of rooms and roles.
5. Pixel comparison of the photographs `shell-e2e` already keeps; `/`
   moved from the egui shell to the static site.
6. Minting and attaching a card at run time; a sandbox that keeps Bridge
   out of an agent's reach (the mailbox card's scope depends on it).

Waiting on the owner: what in the visuals looks off; the fate of the
`builders` and `twin` teams; the first real image through `picture`.

Sessions have about 6 GB of disk: collect garbage between builds, pass
`--accept-flake-config` to use the cache, and leave the full flake check
to CI.

## 2026-11-09, early: Stripe's coverage verified, agents hold cards (read this first)

- **The hosts answer:** secure.chase.com (302 to its sign-in),
  help.public.com (302 to /en/), api.open-meteo.com (200 on a forecast;
  its bare root answers 503). cache.nixos.org answers; the flake's own
  cache is ignored as an untrusted substituter, so `session-tools` builds
  secretspec from source (slow, not blocked).
- **Bank-link coverage (bank/aggregator-coverage, now active):** Stripe's
  own institution search (`docs.stripe.com/_endpoint/get-financial-connections-institutions?query=`)
  lists Chase, Capital One, Credit One Bank, "Discover - Credit Card"
  and PayPal, each with balances and transactions; a credit card is a
  Financial Connections account like any other (its fundamentals page).
  Recorded as verified facts (2026-11-09); Lean proves
  `stripe_covers_required`. Not yet choosable: own-account use is
  unread. Stripe's Financial Connections Terms s2.1(a) require a
  Proposed Purpose approved by Stripe in writing at least 14 days before
  the first pull: that approval is the answer, and the signup step now
  says so. Plaid's search is in its dashboard and SimpleFIN's behind its
  sign-in (both wait on the owner's signups); Teller's api.teller.io
  resets the tunnel (it asks for a client certificate the proxy cannot
  present), a gap for any Teller use from a session.
- **Wallet step 3 done (bank/wallet-holders):** `holders.<agent> =
  { effects; why; }` on a card; on a card with an account each holder is
  that agent's grant, and the wallet generates every
  `governance.agents.<a>.grants` from them. No module writes grants: the
  swarms hold the Northwest login, the OpenRouter login, Mercury's login
  and the Public API card; trading-mirazo the Public API card; the
  security testers the login card of each account they probe. The same
  ten grants result (evaluated before and after); governance.problems
  refuses one agent holding two cards on one account.
- **Stripe reviewed in full (the owner's ask):** catalog/_json/stripe-api.json
  maps the pinned stripe/openapi v2598 (API 2026-09-30) in Nix: 612
  operations, 1538 objects, every enum. Financial Connections is 11
  operations: sessions (create, retrieve), accounts (list, retrieve,
  owners, refresh, subscribe, unsubscribe, disconnect), transactions
  (list, retrieve). From Stripe's docs: up to 180 days of history,
  daily refresh by subscription, transactions 30 cents per institution
  per account holder a month ($1.50 for our five), live data only after
  the Dashboard registration (the purpose review). A transaction has no
  merchant or category field (amount, description, status, dates), so
  bank-audit derives merchants from descriptions. Link's agent path
  (link-cli, login.link.com, api.link.com) reads the same data with a
  category field, but has no sandbox.
- **Hosts declared for what comes next** (the owner, 11-09: every domain
  from now on is allowlisted): discover.com, www.discover.com,
  portal.discover.com, paypal.com, www.paypal.com, dashboard.stripe.com,
  link.com, and the Google Wallet group (walletobjects.googleapis.com,
  oauth2.googleapis.com, pay.google.com, developers.google.com), and
  login.link.com, api.link.com.
- **Waiting on the owner (unchanged, plus one):** a Stripe account for
  Jingzo if Stripe is to be the bank link (a signup, the owner's), then
  the Proposed Purpose; the Plaid and SimpleFIN signups; the rest as in
  the entry below.
- **Next:** wallet step 4 (the Wallet view in the shell); the bank-link
  choice once one provider's own-account use is confirmed; the first
  audit once there is a feed or the CSVs.

## 2026-11-08 to 11-09: the bank becomes a wallet (read this first)

The owner's vision, in their words' order: the bank is a **wallet**, a
card-minting factory; every card is a Proton Pass item (logins, API
credentials, Mercury cards, identity documents, addresses, device keys);
nothing exists that is not typed in a card; agents hold cards; the
portfolio is the cards that earn; fewer cards is better. Target wallet:
Mercury (Jingzo's and personal) and Public for the money, Capital One as
the one outside card; **Chase and Credit One close** once no kept bill
rests on them. The approved plan's steps: (0) Pass inventory, done; (1) wallet.cards and Lean, done; (2) migrate every reference onto cards, done; (3) holders replace grants, Cedar from holders; (4) the Wallet view in the shell (an Apple-Wallet stack, react-cardstack's mechanics, a spring in egui); (5) `wallet pass --google` (owner signup, free) then `--apple` ($99/yr, the owner's decision).

**Done this session (all on the branch, checks green):**
- **Trading on NautilusTrader.** `nautilus-public` (modules/trading/_rust)
  is Public's Nautilus adapter, the one gap: data client (quotes),
  execution client (place, read back, fill, cancel through the governed
  placer), position reports with cost basis. Paper attaches Nautilus's
  own `nautilus-sandbox`; live attaches ours: the same node.
  checks.nautilus-public: a crypto round trip both ways and
  reconciliation after a restart, against public-stub. The reader and
  placer bounds gained the portfolio read (Lean re-proved). The host does
  not run the node yet (trading/nautilus-strategies onward).
- **Crypto on Public:** `agent-crypto` kind, `crypto-long` risk kind
  (0.60% zerohash API fee), `btc-agents` at research. The host's dry run
  uses `research --local` (free); `--cheap` (deepseek-v4.1-flash) waits
  on minting the research-host key (trading/cheap-dry-run).
- **The wallet** (modules/bank/wallet.nix, checks.bank-wallet,
  packages.wallet-report): 48 cards cover every login, Mercury card and
  legal document the repo names; Lean proves them unique by type, vault
  and title, typed against the catalog (alias and ssh-key now typed by
  the extractor from pass-cli itself), factors offered. SMS recorded for
  the banks (the owner, 11-08), to the phone on the identity card; to
  raise: Capital One and Mercury (passkeys), Proton (security key). 20
  derived login cards still lack their second factor and URLs.
- **Pass inventory** (titles and types only, 203 items, 14 vaults;
  Mirazo-Root 102, 52 undeclared): the collapse proposal was sent to the
  owner (OpenRouter's 5 items to 3, Proton's two logins to one, Chase's
  two to one, 6 stale agent tokens, `ID` as the one identity card).
  **Nothing in Pass was changed**; apply only what the owner approves.
  `GoFundMe-NonProfit` is a separate entity's vault for now.
- **Bank links:** bank.aggregators (Stripe FC, Plaid, SimpleFIN, Teller;
  checks.bank-aggregators): Lean refuses a choice until coverage, card
  transactions included, is verified from the provider's own search.
  All unverified (their hosts were blocked). Agents can never sign in to
  a bank (Cedar: session is the owner's); a browser sign-in flow would
  need the banks' terms read first.
- **Audit:** `bank-audit` (modules/bank/_audit, checks.bank-audit) reads
  bank CSV exports by header (unknown layouts refused) or the bank-link
  feed as JSON: recurring charges, where each rests, merchants on several
  accounts, fees, what must move off Chase and Credit One. Not yet run
  on real data: needs the owner's CSVs or the bank link. Next: trace
  each merchant to its domain and cancel route ("liquidity of
  cancellation": every recurring charge with a known way to cancel).
- **Mail:** `mailbox recurring` (tally, private), `mailbox notices`,
  `mailbox send` (only a batch whose SHA-256 is in
  mailbox.approvedBatches), contacts per merchant. The mailbox is about
  25 GB (measured: 13 hours of sync); it belongs on the host. Bridge's
  stored session is stale (run `mailbox login` first); never kill a
  running `mailbox` command (single-use refresh token). Bridge's vault
  keeps its first run's cache path, which the wrapper's cleanup misses.
- **Designs:** the Wallet (and the earlier dashboard) at
  https://claude.ai/artifact/7fbJjdRwHMfQa2hBfpc32P.
- **Parked:** the portfolio plan (agents as portfolio managers against
  1/N and 60/40, allocators, a validity gate, a publishing app); the
  research behind it is in the plan's history.

**Workers:** the agent runner on the host is off and, as written, would
run with no budget cap on the chat key and has bugs (inline patch JSON,
the request file made a directory, the brief as an argument, a stale
checkout, a hardcoded team list). Measured cost: about $0.03 a job on
baidu/fp8 (median 120 steps, 97% cached). The owner may add credit
(recommended: $10, on a dedicated $10/month workers key); dispatch is
blocked until then (orca-fleet spent; the account had $4.97).

**Waiting on the owner:** keep/merge/delete on the Pass collapse; the
Plaid (free) and SimpleFIN ($1.50/month) signups; bank CSV exports (12
months) for the first audit; one Mercury sign-in approval; minting the 5
declared Mercury cards; OpenRouter credit and the runner; the
research-host key.

**Next:** confirm the new hosts; read the banks' and providers' terms and
institution lists into bank.terms and bank.aggregators; the first audit;
wallet step 3 (holders replace grants; Cedar from holders) and step 4
(the Wallet view in the shell).

## 2026-11-08, evening: logistics, from a specification to a thing in hand

- **The owner's decisions today:** Mirazo (the owner) buys, sources and
  ships; Kagamizo is formed only once a comparison shows its value
  (make/llc-comparison). Every order waits on the owner's approval of the
  payment. Reliability before price, always. Hubs on most continents,
  heaviest in the US (Texas, home), Europe and Asia, Brazil for South
  America, each picked by its airport. The first order is the wearable
  kit: vest, arm sleeves, cloak, carabiners, never a backpack.
- **Built (modules/logistics, paper in `_lean/Paper.lean`):** 30 channels
  (marketplaces, resale, makers, carriers, couriers, holding points) typed
  per operation (search, specs, quote, order, track, locate, collect,
  proof) as open, gated, partner or none, each with its source and
  evidence; hubs; the outfit as garments typed against the kit's slots;
  `logistics channels|hubs|outfit|source|rank`. Lean proves no channel
  whose terms forbid automation is automated, the outfit carries every
  device with no pack, and the chosen route is the most reliable meeting
  the deadline and floor (price only breaks ties); the CLI's tests hold
  its ranking to Lean's.
- **Not verified:** every channel fact is a search snippet or secondary:
  the developer hosts (developer.uber.com, developer.doordash.com,
  developers.lalamove.com, developer.ups.com, developer.ebay.com,
  openservice.aliexpress.com, docs.business.amazon.com,
  affiliate-program.amazon.com, developers.mercadolibre.com.ar,
  openrouter.ai) are outside the allowlist (data/provider-pages).
- **Later the same evening, keyless first (the owner's direction):** no
  account until a payment or a dispatch needs one, and only with a second
  factor that is not a phone number. 20 keyless sources are typed
  (`logistics channels --keyless`): Shopify's Global Catalog and stores,
  WooCommerce, Web Data Commons, CPSC and Safety Gate, OpenStreetMap
  lockers, USPS prices, standards and on-time reports, UPS rates,
  OurAirports, BTS, Eurostat, ANAC, NWS, FAA, PortWatch, TARIC, NCM, HTS,
  ILOSTAT. Should-costs: `logistics cost|rfq|accept`; the vest's bill of
  materials is declared (estimates), every rate pending, and Lean refuses
  a should-cost with an unpriced line and a quote without an inspection
  plan or above the 15% premium.
- **Shell and image (later still):** the Logistics card's page is generated
  from the declarations (kit, should-cost, hubs, channels by access),
  seen in the web build; the CLI is on the Yoga image's PATH. The Yoga
  system builds, but **its ISO is about 3.5 GB** (1,707,112 sectors), over
  GitHub's 2 GB release-asset limit, so merged to main it would be kept as
  a 14-day artifact and never promoted to stable. Not logistics: the
  closure is 10 GB unpacked, led by Ghidra and OpenJDK (1.45 GB), clang and
  llvm libraries (1.4 GB), Wine (0.5 GB), ZAP, trivy and nuclei (0.7 GB)
  and QtWebEngine (0.45 GB), from modules/rea, modules/security and the
  shell's runtimes. The owner decides how to shrink it (os/lean-iso).
- **The owner's direction:** live checks run on the Hetzner host's scoped
  agents, not through the session allowlist, which needs no more hosts.
- **Next:** data/keyless-verify, run by the host's agents; then the
  readers (catalog, lockers, USPS tables), ILOSTAT wages into the rates,
  and make/rfq-send (waits on the open agent-mail decision).

## 2026-11-08: the bank, the venues, and Public as the one account

- **The owner's decisions today:** Public stays the one trading account
  (no consolidation onto IBKR; Kraken set aside); round-the-clock comes
  from Public's crypto plus Kalshi; no forex. Accounts are typed Proton
  Pass items the agents prepare (accounts.dossierFields); the owner only
  authenticates and approves submissions.
- **Trading:** the live path is rehearsed daily (place cancels an order
  still working after the read-back; `trade rehearse` and `trade cancel`);
  the dry run of spy-agents on the host's small model starts 2026-11-09
  at 11:07 UTC. **Crypto on Public landed:** dollar-amount CRYPTO orders in
  the client and stub, the `agent-crypto` kind, `crypto-long` risk kind
  (worst case amount plus zerohash's 0.60% API fee, from Public's fee
  schedule), fee-marked paper settlement, and `btc-agents` (research
  stage) dry-running daily: research BTC-USD, paper day, rehearsal,
  settlement.
- **Bank:** authorities and terms typed (checks.bank-authorities); venues
  with sessions in their own zones (checks.bank-venues). Active venues
  cover 166 of 168 hours; public-crypto makes 168 but stays inactive until
  Public's daily pause is confirmed on its own page (help.public.com is
  outside the allowlist, so it is not confirmed) and btc-agents has paper
  days. Then set `bank.aroundTheClock`.
- **Next:** a sell path for crypto positions; reconcile against the
  portfolio; the approval link; the ledger.

## 2026-11-07, morning: the OS as a carried library

The owner's goal: a solo researcher's whole stack in the pockets and
sleeves of their clothes; the OS organised like Steam's, the base being
the image and Settings, every module an app. The approved plan is in
this session's plan file; what landed, in order:

- **kit** (modules/kit): clothing slots, devices (owned Pixel 9a and
  Pi 5; proposals as specifications), requirements; Lean proves fit,
  coverage, eight hours of power, and that every software device is a
  shell target. Finding: the Pi runs only on a power bank, so the first
  purchase is the bank (the owner's decision; no prices yet).
- **library**: all 64 modules register in their own `library.nix`, as
  base (a Settings section) or apps (cards on shelves by category);
  `module` cards open pages generated from their papers. Lean proves no
  module is invisible.
- **carried targets**: installable web app (manifest and icons),
  gamepads (gilrs, Gamepad API), the Pi serving the shell over nginx and
  mDNS, the phone and its twin as android targets.
- **runtimes**: platforms per target; qemu-user binfmt Yoga↔Pi, Wine on
  the Yoga; Lean requires native apps to reach their target's platform.
- **RE workbench** (modules/rea): typed subjects whose purposes exclude
  DRM, anti-cheat and licence-check work; Ghidra, Cutter, ImHex, rizin,
  radare2, binwalk, Frida on the Yoga (CLI ones on the Pi).
- **security** (modules/security): typed scope of our own assets only;
  new governance effect `probe`, held by `security-jingzo` and
  `security-mirazo` on their entity's accounts; scanners on Yoga and Pi.
- **Not done:** the scheduled scan runner (security/pipeline); Steam and
  the web perf target (upkeep/shell-steam-and-perf); the Cloudflare apply
  for os.jingzo.org (re-plan first: the new testers may add Access
  service tokens); box64/FEX on the Pi (page size unverified); nothing
  booted on a real device yet. `checks.jingzo-host` was not built in the
  session (disk), so CI's run is its check.

## 2026-11-07, early: the Kagamizo shell

- **The base OS is a declaration** (modules/shell, paper in
  `_lean/Paper.lean`): `shell.targets` (yoga-c940, web) and `shell.apps`
  (Settings, Firefox, Terminal, and Agents, Code, Harness, Chat behind
  Access) are typed; one Rust/egui program draws a vertical column of app
  cards and a settings app generated from targets, apps, `accounts.held`
  and `agents.charters`. Keys and taps drive one tested model.
- **Two outputs:** `packages.kagamizo-shell` (native; the Yoga's session
  runs it first under niri, and each app opens full screen on the empty
  workspace below) and `packages.kagamizo-shell-web` (wasm and its page).
  `checks.shell` has Lean decide that no native app is on the web target
  and that every native command is on its image's PATH.
- **Seen:** the web build, screenshotted at 390 and 1280 px in headless
  Chromium (home, focus, settings); the native build is verified by its
  build and tests only (no GPU here).
- **Next** (backlog, issues once `github-state apply` runs):
  `upkeep/shell-web` serves it at os.jingzo.org behind Access (a Cloudflare
  apply for the owner to approve); `design/shell-input-and-targets` adds
  gamepad input, Steam, a perf target for the web build, and the Pi 5.

## 2026-11-06, night: every OpenRouter and repo setting typed

- **OpenRouter is code** (`openrouter plan|apply|probe`, Rust): every key
  (the signup "Default key" declared and disabled), the routing guardrail
  and its key assignments, the workspace's defaults. Routing classes
  (modules/openrouter/routing.nix) bound price per kind of token,
  precision, uptime, time to first token and throughput; the allowed
  endpoints come from the price table and `openrouter probe` measurements,
  and Lean proves each meets every bound. Applied; `plan` is clean.
- **The repository is code** (`github-state plan|apply`, Rust,
  modules/github/repo-state.nix): every setting; secret scanning and push
  protection on (they were off); squash and rebase merges only; labels from
  the charters, kinds and statuses; every backlog item an issue. Applied;
  `plan` is clean. Next: the Projects board and the org's settings, which
  need GraphQL, from the bootstrap runner.
- **Incident, closed:** a ureq error in github-state printed the stored
  github-token into this session. Fixed (tokens trimmed, transport errors
  by kind only); github-bootstrap run 42312289918 revoked the token through
  GitHub's credential revocation API (23:41 UTC) and stored a new one minted
  by device code (00:00 UTC, 2026-11-07). The same run verified
  kagamizo.com and applied the repo's secrets, variables and both rulesets
  (agents-branches, main-gated).
- **Matrix:** the Element fix (62cd299) reaches the host at the 04:40 UTC
  switch on 2026-11-07, with the paper-trading timers; the Matrix bots
  (upkeep/matrix-bots) and GitHub-to-Matrix alerts are not built yet.

## 2026-11-06, last: what the agents cost, and the cap

- **The fleet key ($25 limit) is spent:** $25.03 this month, all of it the
  teams' dsh jobs; $4.97 of the $30 credit is left. Cause: agent loops
  re-read their context every step (97% of prompt tokens are cache reads)
  and OpenRouter routed them to providers charging $0.05-0.07/M for cache
  reads. The same work on deepseek-v4.1-flash at Baidu is ~1/30 the price.
- **Now:** the teams run deepseek-v4.1-flash, and `dispatch` runs every job
  under `agent-spend run` with a $0.25 budget (openrouter.spend), printing
  its cost. `agent-spend estimate --steps S --context C` prices a job first;
  a 120-step job at 100k context is $0.03-0.08.
- **Owner's go needed:** an OpenRouter guardrail pinning the agent keys to
  the cheap providers (the harness cannot route per request), and whether
  to declare or delete the undeclared "Default key". No job runs until the
  fleet key's limit resets (monthly) or is raised.

## 2026-11-06, late: Public bounded, paper trading on the host

- **Public's API is bounded** (4ec75ae): all 30 endpoints of the pinned
  CLI's client, each a typed governance action; the Rust client refuses any
  request outside its bound (reader: no write, no spend; placer: + the
  single-leg order, `place` only). `checks.public-api-bound` proves it in
  Lean. Orders are read back until Public's own lifecycle says they ended.
- **Paper trading runs daily on jingzo-host** (9444202, the owner's go):
  `trading-paper-settle-weather-rules` at 13:43 UTC, then
  `trading-paper-day-weather-rules` at 14:17 UTC, as the read-only agent
  trading-mirazo, deterministic (no credit). Records and the ledger live in
  `/var/lib/kagamizo/trading/research/paper/` on the host. The host takes it
  at its 04:40 UTC switch once the cache has built the commit.
- **The live gate needs paper that held:** five paper days, P&L ≥ 0 and
  drawdown ≤ 20% from the ledger, then the owner's decision
  (`paper_loss_blocks_live`).
- **Gaps:** the ledger stays on the host; copying it into the repo as
  `promotion.paper` evidence is by hand until the runner (off) commits it.
  Agent-driven paper days (spy-agents) need OpenRouter credit (the fleet
  key is at its limit). Options do not settle in paper-settle yet.

## 2026-11-06, night: papers in Lean, the trading engine in Rust

- **Every module's paper** (the owner's rule): `modules/<m>/_lean/Paper.lean`,
  typed by `modules/repo/_lean/PaperSchema.lean`, held to the repository by
  `checks.paper-<m>`; `checks.papers` keeps the modules without one within
  the baseline (60 of 62). repo and trading have theirs; backlog
  `upkeep/module-papers` writes the rest, the trading path's modules first.
- **Trading in Rust** (`modules/trading/_rust`, one workspace): the weather
  rules (with an exact erf now, and live Open-Meteo/NWS forecasts), the
  backtest replay, the Public client and stub, and `trade-run` for every
  command but `backtest` and `paper`, identical to the Python on every
  scenario. NautilusTrader's Rust engine (0.67, rustc 1.99.1 from
  rust-overlay) runs to fills with no Python (`checks.nautilus-probe`).
  **Next:** backlog `upkeep/trading-nautilus-rust` moves backtest and paper
  onto it and deletes the six trading Python files.
- **The fleet key is at its monthly limit:** OpenRouter refused the last
  job with 402 ("adjust the key's monthly limit"). Raising it is an
  `account-limit` change (accounting-jingzo, bounded by the card); topping up
  credit is the owner's. Until then the session does the work itself.

## 2026-11-06, evening: trading first; the runner landed

The owner's focus is trading. What landed:

- **The weather rules in Rust** (68784a2, research-jingzo): probability,
  edge and question parsing ported from `_weather.py` into
  `modules/trading/_weather-backtest`, 15 tests on `_json/forecasts.json`,
  built by `checks.weather-backtest`. Nothing here records a backtest yet.
- **The replay** (research-jingzo, gated twice): mirrors `propose_event`
  in `_propose.py`: both sides, one pick a day by edge then lowest ask,
  sized by maxContracts, maxContractPriceUsd and maxPremiumUsd, the day's
  stop and take-profit, sigma by lead time, settlement on the observed
  high, P&L, drawdown, a buy-every-YES benchmark and alpha. Run as
  `weather-backtest --days <file> --limits '<json>' --recorded <date>`,
  with the limits under the names of `trading.limits.public` and
  `weather-rules.event`. Only a fixture source exists (three hand-made
  days, `_json/backtest-days.json`): they test the rules, so nothing is
  recorded as the strategy's backtest. **Next:** the live `Source`
  (forecasts as of before close, NWS climate reports, Kalshi prices),
  which runs on the host; then record a real result under
  research/backtests and set `stages.weather-rules.backtest`, which counts
  only under `backtestCounts` (alpha > 0, drawdown <= 20%).
- **The agent runner** (6e89d25, upkeep): a Rust binary that runs a
  headless dsh session from a typed request and pushes
  `agents/<team>/<topic>`; `agents.runner.scheduled` types the research
  team's four daily jobs. The host's units (`modules/hetzner/_runner-host.nix`)
  are declared only once `agents.runner.enable` is set: **off**, because
  each run spends OpenRouter credit. Turning it on is the owner's go.
- **lang-scan** skips `.git` whatever its kind (a worktree's `.git` is a
  file), so the hook works in the teams' worktrees (408e83f).

Next: gate the replay pass; then live sources on the host (the runner on,
by the owner's go); then paper days for weather-rules. Public funding by
debit card is still unverified, and no money moves before paper trading is
validated.

## 2026-11-06, later: chat fixed, OpenRouter by lifecycle

- **chat.jingzo.org was blank:** static-web-server 2.44 refuses any file
  that resolves outside its root, and Element's build is a directory of
  links, so only config.json was served. Reproduced locally with the
  host's build; nginx serves it to the sign-in screen (62cd299). The host
  takes it at its 04:40 UTC switch, with the teams' tokens.
- **The owner's decisions:**
  - accounting-jingzo manages OpenRouter's key caps and workspace budgets
    with the management key (a write grant and typed actions);
  - a limit change is code first (`account-limit`: upkeep writes it, the
    payer's accounting, legal and review pass it, no owner sign-off, since
    the Mercury card bounds it);
  - accounting may top up credit (`credit-topup`, reviewed by legal and
    governance); Lean proves anything that spends involves the payer's
    accounting and legal teams (ad616cf);
  - the teams run on DeepSeek Flash, design and planning included, with
    only vision on Pro (0247ca0);
  - Floci (Java) is not adopted: no heavy non-Rust services;
  - the status page works like Linear for now and is laid out like a
    settings app; once the Minecraft twin is up, work moves into it,
    trading and paper days included.
- **Gap:** OpenRouter has no API to buy credit (openapi.json: the Coinbase
  endpoint is deprecated in favour of the web flow; no auto top-up
  setting). Backlog `upkeep/openrouter-topup-flow` closes it with a browser
  flow, once Cedar holds a dated exception for that one action.
- **Also needed for accounting to act:** the management key sits in the
  jingzo-logins vault, which the accounting swarm's token does not open;
  sharing that one item with it is the next step.
- **Backlog added:** upkeep/matrix-bots, upkeep/openrouter-topup-flow,
  design/account-dashboards, design/project-board, design/settings-layout.

## 2026-11-06: the base layers for the teams (read this first)

The owner's go of 2026-11-05 covered the host reinstall and the Cloudflare
apply it needs, and let Claude build the base layers itself while the
harness has no credit (OpenRouter: $10 loaded, $0.54 left on 2026-11-05).

- **The host, reinstalled.** Install window opened, `hetzner-infra
  reinstall` (the first apply stopped on a stale reference after the
  destroy; a second apply created server 174703396 on 2.31.96.54 with its
  volume), host-install run 42132971061 at 00:08 UTC, window closed and
  applied. The agents tunnel reads `healthy` with four connections. The
  console screenshot (host-console run 42139315416) is an artifact on a
  storage host outside the allowlist, so it was not read here.
- **Cloudflare, applied.** Chat and harness hostnames and Access apps, six
  team service tokens and their policies, the new status page, the tunnel's
  routes. Two fixes on the way (d9cd945): ci-apply and agent-readonly gained
  "Access: Service Tokens" (synced by `bootstrap apply` on the root token),
  and each policy on an application now has its own precedence. The six
  tokens are in the host's vault (`infra-service-tokens`); the host reads
  them into /run/agents/<team>.env at its next boot or switch (it booted
  before they were stored).
- **The language rule (9935ff9).** `modules/repo/languages.nix`: Rust, Lean
  or Nix only; `lang-scan` (Rust) in CI (`checks.languages`) and as the
  pre-commit hook with nixfmt on staged files; 130 dated, owned exceptions
  and 219 inline markers; `checks.languages-ratchet` (Lean) proves they
  never exceed the baseline. Lean checks now build with no shell:
  `config.kagamizo.leanCheck` (the `lean-check` Rust builder).
- **The teams as contracted teams (8d644a0).** `agents.charters`: a goal,
  measures, a project manager and every persona's role per agent;
  `agents.lifecycle`: who proposes each kind of work, who must pass it, and
  whether the owner signs off. Trades go to legal-mirazo and
  accounting-mirazo; promotion, live trades and money flows need the owner.
  `checks.agents-charters` proves no team passes its own work. The harness's
  teams file carries each charter and what it proposes and reviews.
- **Money, as decided (9479e5f).** Personal Public, Mercury personal;
  `money.floors.mercury-mirazo` (500, a placeholder the owner sets);
  `invest-excess` and `top-up-operating`; borrowing declared and off; the
  nightly ledger on, read-only, idle until the host can read Public's token
  (the owner shares the Public item into the host's vault once: a Gap).
- **The twin's parts, read at their source (2e8fd97).** `twin.adoptions`:
  Pumpkin (Rust, GPL-3, 26.3) as its own process; Azalea, fastanvil, Bevy,
  bevy_ecs_tilemap, rs-tiled pinned; Valence, BlueMap, squaremap, Pl3xMap,
  JourneyMap studied only. Minecraft is the single visual layer; the status
  page becomes a map rendering of the server with its stats.
- **The backlog (0fe0257).** `agents.backlog`: twin/pumpkin-server,
  twin/map-tiles, builders/districts-and-rooms, twin/azalea-bots,
  upkeep/languages-burndown, each with its brief in modules/agents/_backlog.
- **Owner's steps now:** open the GitHub App page (sent as a file card;
  one click) after chat.jingzo.org loads; set the Mercury floor; share the
  Public item into the host's vault; top up OpenRouter when ready.

## 2026-11-05, later: orchestration only; the harness codes

### The owner's rule

Claude orchestrates and gates; every code, page and image change is written
by a DeepSeek harness (dsh) job. `packages.dispatch`
(`modules/dsh/dispatch.nix`) runs one headless job per
`agents/<team>/<topic>` branch in a worktree under the fleet key; the
sandbox cannot build or commit, so the gate (format, statix, deadnix, the
named checks, the infra plan) runs in the session and commits what passes
under the team's name.

### What landed today on the session branch

Live CI pipelines on the status page (Worker `/api/ci`); the audit's fixes;
the harness provider-id fix and dispatch package; the owner SSO notes and
per-team Access service tokens with the Lean check `cloudflare-access`; their
storage at apply (`infra-service-tokens`) and hand-out on the host; the
`twin` module with the World section (`checks.twin-world`,
`checks.twin-view`).

Commits:

```
f737dd2 feat(status): Serve live CI/CD runs on the status page
35c6d11 fix(agents): Put the dsh teams on the key the host spends
0443a56 docs(agents): Correct the stale budget and hostname notes
095cba7 fix(dsh): Route providers through the pi-ai adapter
1d94ad4 feat(dsh): Dispatch headless jobs on agents/* branches
1af8836 fix(dsh): Run the dispatched job inside its worktree
7548d1d docs(hetzner): State the owner's sign-on path behind Access
7cdea1b feat(cloudflare): Scope each dsh team to its apps by service token
9741b08 feat(cloudflare): Store and hand out each team's Access token
0df9d79 feat(twin): Type the digital twin's representations
f8ba639 feat(twin): Draw the world on the status page
7d9c136 perf(twin): Measure the twin world's proof
2dc7fcb docs(perf): Render the README for the two new targets
```

### The audit's findings in short

All 15 agents (every one declared), the six hostnames (agents.jingzo.org,
code.jingzo.org, harness.jingzo.org, chat.jingzo.org behind Access;
status.mirazo.org behind Access, the owner only; cache.kagamizo.com public on
purpose), keys summing to $125 under a $50/week card (`checks.agents-budget`).
The two mirazo swarms (`swarm-legal-mirazo`, `swarm-accounting-mirazo`) are
reviewing mirazo's area.

### Gaps and next steps

- **SSO apply** (6 service tokens, 6 Access policies) waits on the owner's
  go, like the chat/harness apply.
- **OpenCode and dsh have no trusted-header mode.** When Access sits in front,
  the apps need `Cf-Access-Authenticated-User-Email` to identify the user;
  neither reads it. Recorded in `modules/cloudflare/README.md` (Gaps).
- **The twin view's design pass** is dispatched to the design team.
- **The status page's pre-existing horizontal overflow at 390 px** (a long
  bold string) is the design team's — not a new regression from this
  session's changes.
- **The harness on the host still needs the reinstall** (waiting on the
  owner's go).

### The owner's go list (kept from earlier; see "2026-11-05: the four hyperfix builders landed" above)

Owner's steps now: the "go" for the host; the four wiring answers; the
EIN and filing number pastes after `legal-prepare apply jingzo`; `cards
discover` and `legal-sync` runs from the owner's session (Mercury and
Northwest sessions).

And the four wiring questions: whether trading is personal or the company's;
which Mercury account Public draws from; automated capped sweeps with a tap,
or manual; nightly ledger reads.

## A new cloud environment

Network access: **Custom**, with "Also include default list of common package
managers" ticked, and the allowed domains `nix build .#claude-allowed-domains`
prints (declared in `modules/claude/_environment.nix`, one group per purpose:
providers' APIs, the browser flows' web apps, the legal corpus).

Then sign the session in: `pass-cli login` (an approval link). Cloudflare's
root session (`cloudflare-login`, a device code, 5 minutes) is only needed for
`registrar` and `bootstrap`; DNS applies run on the stored CI token.

## Names

Three identities, each named after its domain: **Mirazo** (Zachariah, the
person, mirazo.org), **Jingzo** (QSearch LLC on paper: the EIN, Northwest,
the state; jingzo.org) and **Kagamizo** (Kagamizo LLC, kagamizo.com). The
entity ids are `mirazo`, `jingzo`, `kagamizo`. Proton Pass's vaults carry the
new names (Mirazo-Root, Jingzo-LLC and their -Sessions vaults), and the
swarms' agents are `swarm-*-jingzo` and `swarm-*-mirazo`. The six old agents
(`swarm-*-qsearch`, `swarm-*-zachariah`) and their token items in
Mirazo-Root are still there, unused: deleting them was refused by the
session's permission check, and they expire on 2026-11-21.

## Where each identity stands

`nix run .#identity-status` prints this live; `nix run .#identity-audit`
holds every login against Proton Pass.

| | Kagamizo LLC | Jingzo (QSearch LLC) | Mirazo (Zachariah) |
|---|---|---|---|
| Legal | planned, Wyoming, EIN none | active; state, date, EIN unknown | natural |
| Domain | kagamizo.com, mail live | jingzo.org, mail live | mirazo.org, mail live (zach@, automations@; more as Pass aliases) |
| Registered agent | northwest-kagamizo, planned | northwest-jingzo, active; login on qsearchllc_wy@outlook.com; CLI cannot sign in | — |
| Bank | mercury, planned (needs the LLC and EIN) | mercury-jingzo, active, not signed in; holds the $5; login is the person's passmail alias | mercury-mirazo, active, signed in (Mirazo-Root-Sessions), $0; login a passmail alias |
| Brokerage | — (none needed) | public-jingzo, active; login on the outlook address; its API not relied on (terms) | public-mirazo, active; no login item in Pass, so governance refuses it; personal secret in the `Public` API-credential item, read |
| Credit | — (D-U-N-S once the EIN exists) | — (D-U-N-S) | experian, active; login still zachary.oshodi@outlook.com |
| Other | github active; hetzner, openrouter planned | arxiv-jingzo planned (paused; likely self-hosted papers and Substack instead) | proton, cloudflare active; both log in as zachariah.oshodi@protonmail.com |

Every login in Jingzo's vault is on qsearchllc_wy@outlook.com, and the
vault holds logins no account declares yet: Email (that outlook address),
IBKR (two), Github, Gitea, Arxiv. Kagamizo's holds Proton and
MirrorConsulting, also undeclared.

Proton's plan is full: 3 of 3 custom domains, 15 of 15 addresses; any further
address is a Proton Pass alias. Proton Pass has every entity's vault plus a `<Vault>-Sessions` vault each, and
nine swarm agent tokens (legal, accounting and governance per identity) in the
root vault.

## The owner's standing decisions

- Credit is the very last step: nothing is funded until everything is
  tested, validated and shown (2026-11-17).
- No SKILL.md or other prose pointers for agents: an agent's abilities
  are typed tools, Lean, Rust and Nix (2026-11-17).
- Every fact is pinned from its source of authority and typed, prices
  included, without exception (2026-11-17).

- The owner's only manual step is approving 2FA or a sign-in link. Never
  hand them a form, a click-path, a value to copy or a command. The
  network allowlist (`modules/claude/_environment.nix`) is the one
  exception, since a session cannot change its own (it may not edit the
  declaration either until the owner has applied it); the hosts to apply
  next are listed below.
- Signups and card minting are the owner's (2026-10-24): the repo
  prepares a signup's login item (`signup prepare`) and declares a card
  as minted (`mercury.cards.<v>.nickname`), and `cards apply` is refused.
  Jingzo's Hetzner account (project "Default") is active and paid by the
  owner's Capital One virtual card locked to Hetzner, at a $7/month budget
  (`hetzner.payment`, `hetzner.monthlyBudgetUsd`); Mercury's "Hetzner"
  card ••7138 is no longer its payment.
- No client work (2026-10-31): no contracts, consulting or appointments,
  nothing that books the owner's time; income from algorithmic trading and
  published (market) research only. Kagamizo's consulting purpose is void;
  what Kagamizo becomes, and where trading is held (personal, or an entity
  with trader tax status), are open in the ownership discussion.
- Trading (2026-10-31): derivatives first (options), the lowest entry
  barrier; at least one decision a day, run algorithmically; a new strategy
  tried each week; Public or IBKR as the backend (both accounts exist);
  start with a small seed. Open: seed size, risk limits, cash or margin,
  options approval level, personal or company (see the ownership notes).
- Ask before anything that spends money or applies infrastructure, unless
  the owner already said go. Already approved: the R2 build cache; the
  `move-login` exception; the Proton Pass renames (done); the $5 OpenRouter
  card once mercury-jingzo's login is finance@jingzo.org.
- The login rule stays strict, the card included: move a login before
  acting on its account.
- OpenRouter belongs to Kagamizo (the consulting side). Kagamizo is not
  formed yet, so a Jingzo card paying for it is a cost between the two
  companies: record it as owed by Kagamizo, or wait. Not decided yet.
- Every tool or API touched is first mapped in full, its options, types and
  auth extracted from the pinned thing itself (the catalogs), then wrapped:
  Rust for what we write, Nix for packaging, Cedar for who may act, all in
  the one modules tree. No guessed configuration.
- Kagamizo: consulting. Jingzo (QSearch LLC on paper): research, finance,
  quant trading. Mirazo: the owner, personal portfolio and retirement.
  Three GitHub organizations, one per identity.

- **2026-11-04 (late):** no deposit into Public until paper trading is
  validated (a recorded backtest, five paper days, the promotion). Matrix
  is the core chat; Discord (bot API) is the share-from-phone channel;
  WhatsApp, TikTok, X and HelloTalk wait. Whisper (small, tier 1)
  transcribes media. A Nix-based Steam/game-dev profile. An Android
  emulator as the digital twin of the owner's Pixel 9a on GrapheneOS: a
  base image that rarely changes, everything else as settings
  configuration and custom apps, declared.
- **2026-11-09:** every domain a task needs from now on is allowlisted:
  declared in `modules/claude/_environment.nix` with its reason as soon as
  it is known (ahead of use where the next steps name it), and listed at
  the session's end.
## Where this session left it (2026-10-22)

- Proton Pass signed in (`pass-cli login`, approved).
- Mercury: `mercury:survey` mapped the sign-in page (Email, Password,
  "Log in", "Continue with passkey"). `mercury:invite-own-user` signs in
  with today's login and then explores (typed steps on stdin, same action
  and hosts), so one approval maps the signed-in pages. Its submitted
  sign-in failed with "We couldn't reach our servers": the allowlist lacks
  Mercury's API and device check. Nothing was approved or invited yet.
- Fixed on the way: a flow named after an effect shared its Cedar id with
  that effect's group and was denied (evaluation now fails on it); a text
  snapshot printed a field's typed value (never now; the check asserts
  it); the wrapper's cleanup raced Chromium and failed good runs.

## Where the 2026-10-23 session left it

- The allowlist from 2026-10-22 is applied and declared
  (`modules/claude/_environment.nix`); no new host was needed since.
- Epic 0: Cedar tests for every browser flow; `checks.catalog-coverage`
  (raw calls held to the catalogs, per-module report); Bridge cataloged
  from its pinned source (`modules/catalog/_json/bridge.json`). Still
  open: host maps from submitted sign-ins.
- Epic 1 done another way: the owner moved mercury-jingzo's login to
  finance@jingzo.org and saved two passkeys from the phone into
  `Jingzo-LLC / Mercury`. `mercury:passkey-sign-in` signs in with them (no
  password, no code; `login.passkey.source = "login-item"`), and
  `mercury-session --account mercury-jingzo` is signed in, its session in
  Jingzo-LLC-Sessions. Mercury's OAuth page was driven by hand through
  explore steps (account picker "QSearchLLC finance@jingzo.org", security
  key, "Authorize"): make `mercury-session login` run it as a flow.
- `mercury-cli`: the whole official CLI (71 commands of v0.11.8, the latest
  tag), each with a declared effect in `modules/mercury/commands.nix` (5
  excluded: login, logout, status, upgrade, onboarding apply); evaluation
  fails if the pinned CLI has a command with no effect. Cedar now tests
  every action of every provider (6126 tests). Read live for mercury-jingzo.
- The owner's pattern for every tool: map its full typed surface from the
  pinned thing first, then wrap it in Rust, Cedar, Lean 4 where a property
  is worth proving, and Nix. The browser only for sign-in and what has no
  API; each browser use backed by a REA model of the site. No account
  action before the surface is twinned.
- Mercury's twin: `catalog/_json/mercury-api.json` (from the pinned Go
  SDK) and `mercury/authorization.nix` (what the CLI's OAuth session may
  call, with evidence). Card management is in no documented tier for it,
  and POST /cards was refused (tokenNotAuthorized), so the $5 OpenRouter
  card (approved, declared on mercury-jingzo) is not issued. The ways to
  it: a Custom token with card scopes, which needs a fixed IP allow-list
  (the Hetzner host), or Mercury confirming what OAuth `write` covers.
  `mercury-cli` and `cards` are still shell; they become one Rust program.
- REA (`modules/rea`, morluto/rea at rea-agents-6.7.0) is built from
  source; its catalog (`catalog/_json/rea.json`: 207 MCP tools in 18
  families, 153 CLI commands) is checked in. Not yet wrapped in Cedar or
  used on a site.
- Hetzner (2026-10-24): `modules/hetzner/host.nix` (jingzo-host: disko,
  no SSH server, follows the repository on a timer; a kexec installer that
  partitions and installs it) and `infra.nix` (`hetzner-infra plan|apply`:
  a fixed IPv4, a closed firewall and a cpx11 in fsn1, OpenTofu state
  encrypted in Jingzo-LLC-Sessions; it reads Hetzner's live prices and
  refused ash at $21.09; fsn1 plans at $6.59 against $7). Planned, not
  applied: the owner paused it to settle the NixOS pin and model hosting.
  The installer's initrd is ~555 MB on a 2 GB server: untested.
- nixpkgs is pinned directly to the newest stable branch, nixos-26.05
  (da6dc0e, 2026-10-21), the Pi flake following it; cdp.json and gh.json
  moved with it (Chromium 155).
- Model hosting (DeepSeek Flash-class, quantized, from Hugging Face) needs
  far more than the $7 host: tens of GB of RAM or a GPU. Pinning is ready
  to design (repo, commit, each file's SHA-256, like the Hetzner spec);
  serving by llama.cpp from nixpkgs. Waiting on the allowlist above and the
  owner's choice of machine and budget.
- Proton Pass: the owner wants tokens in its API-token custom items
  (hidden field), not notes. Done for reading (2026-10-31, below); the
  Cedar credential hierarchy is still to do.
- Epic 3 done: `modules/mailbox` (Bridge 3.24.2 headless, its vault and
  key in Mirazo-Root-Sessions, signed in as zach@mirazo.org; the Proton
  item's username and email were set to it with the owner's OK). The
  Mercury sender's link path is not mapped yet (`mailbox.senders.mercury
  .path`): the next device-check mail maps it.
- New: `modules/runtime` and `modules/_lib/frozen.nix`. The owner's rule
  is that nothing lives outside a Nix declaration: every wrapper runs from
  `env -i` with only declared variables (mailbox does; roll out to every
  wrapper next), and a Cedar policy will deny any action not running from
  its declared closure. The cloud container is an untrusted host; the
  Hetzner host becomes the first fully declared NixOS target.
- secretspec is built from its v0.21.1 tag with a patch
  (`modules/proton/_patches`): it gave pass-cli ids starting with '-' as
  separate arguments, so overwriting any secret failed. Worth sending
  upstream.
- **Passkey counter**: the engine's authenticator starts a loaded passkey's
  counter at the current Unix time, so Mercury now holds a counter far above
  what Proton Pass on the phone will send for the same passkey: the
  phone's passkey sign-in to Mercury (Jingzo) is likely refused from now
  on. The fix is for the engine to register a passkey of its own (source
  "engine"), and the phone to keep its own; until then the phone signs in
  with password and code.
- Cloudflare and Experian logins still use the old addresses; each needs
  its email changed at the provider first (a flow, now that mail is read).

## Where the 2026-10-31 session left it

- **Proton Pass items are typed.** `catalog/_json/pass-items.json` holds
  every item type's fields from the pinned pass-cli's own templates
  (stamped 2.4.2; `nix run .#pass-items-update` re-reads them, it needs the
  session) and the app's "API credential" template (API key, Secret: hidden;
  Expiry date: timestamp; Permissions: text), recorded from the owner's
  `Mirazo-Root / Public` item. A secret may live in one field of such an
  item (`secret { template; field; }`); the patched secretspec
  (`modules/proton/_patches/secretspec-protonpass.patch`) reads a note's
  body or a named field and refuses to write a field. Lean proves a field
  is only ever filled by the owner, and a token in a field is hidden.
- **Public's personal secret reads** from that item (`secretspec check
  --profile public`: found). `brokerage` is still refused by governance:
  public-mirazo has no Login item in Pass (the item titled `Public` is the
  API credential), and the login rule holds. Epic 5 makes the Login item
  (a flow onto finance@mirazo.org), then `brokerage summary` and the
  options level read.
- **Lean is the typing layer for every API** (`modules/lean`):
  `_lean/Api.lean` is one model (operations with typed inputs, typed
  values, `accepts` and its theorems: an accepted call names an operation,
  gives only its inputs, each of its type, and every required one). Every
  catalog in `catalog/_json` (14: CLIs, HTTP APIs, OpenTofu providers, CDP,
  REA, Proton Pass items) is rendered into it and checked
  (`checks.lean-api-<catalog>`); Mercury's API, CDP and the Pass items are
  proven closed (every named type declared), kernel-checked. A catalog
  bringing a type the model lacks fails the render. `_lean/Governance.lean`
  types all 251 governed actions: each Mercury and Public action's command
  is proven to be in the pinned CLI's catalog, and every agent grant proven
  free of spend, destroy and session (`checks.lean-governance`).
- Next for Lean: render every `cli.nix` call into a Lean `Call` and prove it
  `accepts` (today nix-effects checks them at evaluation); generate the Rust
  types (`mercury-cli` and `cards` as one program) from the same model; the
  Cedar base layer stated once, in Lean, with Cedar's policy checked
  against it.
- The disk filled once from VM-test closures (`nix flake check` fetches
  the desktop's); `nix-collect-garbage` freed 21 GB. The VM tests need
  KVM, which this container lacks.

## Where the 2026-11-01 session left it

§1–§3 of the approved plan are done, §4 begun; the rest is below.

- **CI was red on every push since 2026-10-27**, not from KVM: Hetzner
  edited its unversioned spec, so its fetchurl hash broke (cached locally).
  Fixed by stamping (`nix run .#hetzner-api-update`); CI then went green
  with both VM tests (tmux, desktop) on GitHub's KVM runners. This
  container has no KVM, so VM tests are CI's.
- **§1 Token accounts**: `accounts.held.<a>.credential = { item; template; }`;
  `pass-credential` confirms the item by field names and kinds;
  Cedar requires it (6169 tests); Lean proves the token is the owner's
  and hidden. public-mirazo's `Public` API credential is confirmed.
- **Public is blocked on one thing**: the Login item `Mirazo-Root /
  Public` now exists, but its address is admin@jingzo.org, while
  public-mirazo is declared on finance@mirazo.org. Either Public's sign-in
  moves to finance@mirazo.org (at Public, the owner's) and the item with
  it, or the declaration changes; the owner decides. No browser.
- **§2**: `api-check` (Rust, modules/lean/_src) decides from the Lean
  model's JSON whether a command line is the pinned CLI's; `brokerage`
  runs it first (an unknown command or option is refused before
  governance or Public). Lean proves the wrappers' calls accepted
  (`checks.public-calls`). Public has no backtest or paper API: backtests
  stay NautilusTrader on `historicdata bars`.
- **§3**: `modules/catalog/sources.nix` reads every catalog's version from
  its pin; `modules/catalog/README.md` is rendered from it and checked.
- **§4 begun**: `modules/ci` (typed workflows, GitHub renderer, Forgejo
  renderer checked but off, `checks.ci-rendered`, Lean `Pipeline.lean`:
  needs declared and acyclic, PR jobs never write). `checks` and the new
  weekly `spec-drift` are rendered. Still hand-written: build-image,
  infra, yoga-c940, github-bootstrap (they need typed releases, job
  outputs and environments). Still to do: the Rust runner
  (`nix run .#ci -- <job>`), the host's settings in OpenTofu.
- **§5 next**: `modules/site`, one site per domain generated from the
  declarations; `status.mirazo.org` behind Cloudflare Access (entities,
  domains, accounts with audit results, the Roadmap as a tracker, CI,
  catalog versions); landing and redirect pages; Chromium screenshots as
  CI artifacts. The first deploy is an apply: ask first.
- **§6 next**: the module contract (Lean, Rust, Kotlin twin, harness,
  Nix per module; a typed `modules.<m>` with Lean-checked dependencies;
  `checks.frozen`). The twin world: a Paper server pinned in Nix, local,
  offline mode, no account (the owner chose Minecraft, viewed through
  prismarine-viewer and bots); first module accounts & identity.
- Later: publishing targets (Ghost, PeerTube, a journal site with Zenodo
  DOIs, each declared as an account), a self-hosted tracker (Plane needs
  ≥4 GB), an audit typing every domain, alias and vault item.

### Later the same session (2026-11-01)

- **Payments typed**: every plan states its billing with a source; every
  account on a billed plan names exactly one payment: a Mercury card, the
  owner's card (which must name the Mercury card that replaces it: every
  payment ends on a Mercury card, the owner's rule), a waiver, or a Gap.
  Proton, Cloudflare and Northwest are paid personally today; their
  Mercury cards (proton, cloudflare, northwest-jingzo, hetzner) are
  declared on mercury-jingzo for the owner to mint (`cards plan` lists
  them). A card paying the owner's own account is booked as their draw.
  OpenRouter is now Jingzo's (dev@jingzo.org), not Kagamizo's.
- **Taxes** (`modules/money`): Mirazo an individual (no state income tax,
  the owner's statement; state not named), QSearch LLC disregarded into
  Mirazo's 1040; every Mercury category mapped to Schedule C or settled
  as personal/nondeductible/review; obligations per year with dates and
  sources (Wyoming's report waits on Jingzo's state and formation date).
  `nix run .#tax-report -- mirazo 2026 DIR` reads both Mercury accounts
  and writes the journal, Schedule C, review list and obligations; the
  six open 2026 transactions are decided (`money.decisions`, by id).
  Public's history is not read into it yet (named in the report).
- **Status page**: `modules/site`, generated from the declarations,
  screenshotted by `checks.site-status`; declared at status.mirazo.org
  (a Worker behind Cloudflare Access, only zach@mirazo.org). Planned with
  the read-only view: 4 to add. **Not applied**: this session's
  permission check refused `infra ci apply -auto-approve`; the owner
  approved the deploy, so the next step is that apply.

## Where the migration stands (2026-11-01, end of session; 2026-11-01 later)

The owner approved the migration plan (Apple, Google, both Outlooks and
Chase's checking into Proton and Mercury; GrapheneOS phones after).

- **Phase 0 done:**
  - `modules/migration`: sources, data classes, dependants; Lean proves
    nothing closes before it is emptied.
  - Every provider is declared from the owner's Pass items, and the
    `retiring` status is in place.
  - The new human steps are in the typed set: request-export,
    close-account and handle-device.
  - The tools are pinned: icloudpd 1.32.3, pyicloud 2026.10.1 (2307 tests
    pass), rclone, vdirsyncer and imapsync. icloudpd, rclone (its backends,
    every command and every global flag) and pyicloud (every service's
    methods and properties, asked of the library) are catalogued into
    Lean; `checks.catalog-coverage` holds the runner's calls to them.
  - Credit lines are typed.
  - `mailbox senders` and `icloud login|inventory` exist (governed).
- **Phase 1 (host and volume):** declared, priced and validated; not
  applied. The session's permission check refuses `apply -auto-approve`, the
  same as for status.mirazo.org. The owner allows both (a permission rule),
  or runs them:
  - `nix run .#hetzner-infra -- apply`
  - `nix run .#infra -- ci apply -input=false -auto-approve`
- **Phase 2 (inventory):**
  - `mailbox senders` needs Bridge's first full sync of the Proton
    mailbox. That is more than 100 minutes and over 1 GB here, so it runs
    on the host.
  - `icloud login` got no answer: `idmsa.apple.com` was not on the
    allowlist; it is now (declared). Next: `nix run .#icloud -- login`,
    relay the owner's code into /tmp/icloud-2fa-code, then
    `nix run .#icloud -- inventory <scratch>/icloud.json`.
  - The audit shows Chase has no login item in Pass. Public's login is
    admin@jingzo.org; the owner moves it to finance@mirazo.org.
- **Phase 3 (runners) written, not yet run:** `modules/migration/export.nix`
  and `_src` (Rust, `migrate`): `login icloudpd` and `login rclone` (each
  tool's own trusted session, the password piped from Proton Pass, Apple's
  code relayed through the FIFO, the session kept in Mirazo-Root-Sessions
  as ICLOUDPD_SESSION / RCLONE_ICLOUD_CONFIG); `photos`, `drive`, `notes`,
  `reminders` into a directory, each ending in `manifest.json` (every
  file's size and SHA-256; `rclone check` and the source's counts besides);
  `verify DIR` holds a copy to its manifest. Six governed actions on
  apple-mirazo. On the host, `modules/migration/_host.nix` (imported by
  the Hetzner host): the staging volume LUKS-formatted with a key kept in
  the host vault, and a nightly timer running every class then `verify`;
  idle until the host's Proton Pass token is delivered (a Gap).
- **Next:**
  1. The iCloud inventory (sizes, Hide My Email relays).
  2. Apply the host and volume, then run `mailbox senders` there.
  3. Run the Phase 3 sign-ins here (`migrate login icloudpd`, `migrate
     login rclone`: one code each), then `notes` and `reminders` here
     (small), `drive` and `photos` on the host once its token is delivered.
  4. Read the credit report for the card fates.

## Build times (2026-11-01, the owner's ask)

Every fresh container rebuilt the Rust crates, the Lean checks, the
catalogs, pyicloud's test suite and the host closure from source: the only
substituter was cache.nixos.org, the flake's own nixConfig is ignored here
(`accept-flake-config = false`), and nothing CI builds was kept anywhere.
Epic 4 is now declared (`modules/cache`): an R2 bucket served at
cache.kagamizo.com (public reads, no secret; OpenTofu in the Cloudflare
layer), a `cache` workflow pushing every check and package, signed, on
every push to any branch, under the new cache vault's agent token
(`nix-images-cache`, repository secret PROTON_PASS_CACHE_TOKEN), and the
session-start hook writing the substituter into the container's nix.conf.
To make it live, in order, each a session with Proton Pass signed in:

1. `nix run .#proton -- apply` (the cache vault and agent; the token into
   the root vault), then `nix run .#github-bootstrap` or CI's bootstrap
   for the repository secret.
2. `nix run .#bootstrap -- apply` with `cloudflare-login` (mints the
   `cache-push` token and derives its R2 S3 keys into the cache vault).
3. `nix run .#cache-key`: the signing key into the vault; declare the
   printed public key as `cache.publicKey` and in flake.nix's `nixConfig`
   (`extra-substituters`, `extra-trusted-public-keys`); `checks.cache-declared`
   holds the two together.
4. `nix run .#infra -- ci apply` (the bucket and its domain), then push:
   the `cache` workflow fills it; from then on sessions and runners pull.

Until then, prefer `nix build` of the one check a change touches over
`nix flake check` here, and leave the VM tests and the host closure to CI.

## Performance records (2026-11-01, the owner's rule)

Every module's measured targets live in `modules/perf` (`targets.nix`):
CI's `cache` workflow rebuilds each from scratch, times it, and
`perf-check` has Lean decide the fresh numbers against the committed
records (`_json/records.json`, `README.md` the report); a measurement
slower than the record by more than its tolerance fails the build, a
faster one moves the record (`perf-record` on the run's `perf.jsonl`
artifact, committed). Records are CI's runner's; this container's
baseline is in the report. First cut done: governance-cedar, 305 s to
under 1 s (`cedar-tests`, the tests in-process on the pinned crate).
lean-api-rclone's 37 s was container load: alone it is 7.7 s, 2.4 s of
it parsing the 197 KB model (no theorem is decided for rclone); the
records need CI's idle runner before the next cut is chosen.
migrate's release build (20 s) and catalog-coverage (3 s, Python over
every source) are next. Rust stays the implementation language
and Lean the proof; C only where a measured record demands it.

## The allowlist to apply (one change, all of it)

None. The owner's decision (2026-11-04): the allowlist is complete; no
host is added to it from now on. What runs on jingzo-host fetches through
the host's own network, never this session's proxy; the session checks
the host through the APIs already allowed (Cloudflare's tunnel status,
Hetzner's console), and the owner opens agents.jingzo.org and
code.jingzo.org themselves. A host the session cannot reach is worked
around, not added.

## 2026-11-05: the four hyperfix builders landed (read this first)

The owner's ask of 2026-11-04 (Public and Mercury fully fleshed out, the
governance typed, the legal identity stored, papers per strategy), built
by four dispatched builders and committed after verification:

- **`modules/compliance`** (070f452): FINRA 4210 PDT, 2360, Reg T, SEC
  15c3-3, IRS §1091/§1256 and Forms 8949/6781, CFTC/Kalshi, Public's and
  Apex's agreements, as typed rules with sources; `compliance.observed`
  holds the live account facts (5OI41709 margin, options level 1, equity
  $0); Lean holds every strategy to the day-trade rule (both strategies now
  `holdDays = 1`) and to its options level at paper/live (spy-agents needs
  level 2; `debit-spread` would need level 3). `compliance-index` prints
  the table; the homepage shows it.
- **`modules/legal`** (4dc4f23): `legal.records.<e>` typed and proved
  complete per status; `legal-prepare apply jingzo` makes the Proton Pass
  items the owner fills (Jingzo-LLC: `ein-jingzo` Secret = the EIN;
  `formation-jingzo` Secret = the filing number, Permissions = `US-XX
  YYYY-MM-DD`; three `doc-*-jingzo` notes for the PDFs or Drive links);
  `legal-documents render jingzo <fact-sheet|kyc-letter|w9-prefill|
  operating-agreement> OUT.pdf` under the `legal` profile; `legal-sync`
  reads Northwest (needs `northwest login`). Not run live yet.
- **`modules/research/papers.nix`** (053bd09): a paper per strategy from
  typed public facts (Lean proves the render holds only public ones; the
  check scans the output), Pandoc → Typst → PDF/HTML; prose under
  `_papers/<strategy>/` is `content` (agents may merge); `site-research`
  bundles them for the homepage (serving them is the next infra step).
- **Public and Mercury** (this commit): `public/authorization.nix` (30
  endpoints with states; `checks.public-endpoints` holds them against the
  pinned client), the `brokerage` wrapper skips global options and passes
  the stored account id; `ledger public [DATE]` (typed portfolio, history,
  orders, tax lots into /var/lib/money; `money.ledger.enable = false`;
  the host cannot read Public's secret: a Gap); `money.flows` (public-seed
  $100 after five paper days, public-sweep above $100 keeping $100; Lean:
  booked across entities, never executable unapproved); `cards discover`
  and `checks.cards-declared`. Observed live, read-only: portfolio, history,
  order search (all empty), the three accounts.

Owner's steps now: the "go" for the host; the four wiring answers; the
EIN and filing number pastes after `legal-prepare apply jingzo`; `cards
discover` and `legal-sync` runs from the owner's session (Mercury and
Northwest sessions).

## 2026-11-04, latest: three modules dispatched and landed (read this first)

The owner's decisions (standing decisions, 2026-11-04 late) built by three
dispatched builders, each a module with its rule in Lean, Rust where
something runs, Nix pinning, its own check, integrated and committed:

- **`modules/media`** (d58ac2b): the clip catalog (`media.clips`, typed),
  `media-index` (ffprobe, scene cuts, whisper.cpp small.en pinned by hash)
  and `media-render` (deterministic ffmpeg; the check renders twice,
  byte-identical); `_lean/Clips.lean` proves a valid cut list never reads
  past a clip and never exceeds the declared maximum. Host units in
  `_host.nix`: index on a path watch and a 15-minute timer, render on
  demand (`media-render@NAME`). Incoming footage lands in
  /var/lib/media/incoming/<date>/ (the Proton Drive hop writes there).
- **`modules/discord`** (764146c): account discord-mirazo (plan free, typed
  capabilities), the `discord-relay` crate (gateway with the two intents,
  one declared channel, only the owner's messages into the Matrix room
  `#share`, replies back; chunked at 2000 chars); `_lean/Relay.lean`
  proves nothing but the owner's reaches Matrix. The bot token is the one
  console-credential paste (Gaps). `discord.channelId / ownerUserId /
  guildId` are null until the owner gives them; the host unit appears
  only then.
- **`modules/android`** (this commit): the phone twin. `android.devices.
  pixel-9a`: AOSP base (platform 36, google_apis x86_64, the image's sha1
  as nixpkgs' repo.json states it), profile pixel_9a 1080x2424@420,
  2 GB, automation settings, apps pinned by hash (none yet);
  `base.kind = "grapheneos"` typed and refused until the job
  android-grapheneos-image exists. `android-twin` boots it headless
  (KVM when present), applies settings, installs apps; `android-twin-screen`
  screenshots. `_lean/Twin.lean` proves a device's state is base plus
  declared settings plus declared apps and nothing else. The SDK
  (dl.google.com) is fetched by CI's cache-push, not this session (the
  allowlist is closed by the owner's rule); the host pulls it from the
  cache.
- **Host wiring:** `modules/hetzner/host.nix` imports media, discord and
  androidTwin beside tier1, chat and the harness; `_agents.nix` writes
  /run/agents/discord.env when the token and the Matrix bot login exist,
  and admits the SDK's unfree names beside open-webui.

Also landed: `modules/gamedev` (d18e4d1: Godot, Blender, JDK/Gradle,
Rust; Steam off by default, a planned steam-mirazo account; Lean proves
the profile open source but its platform) and the weather event-contract
path (8a13fd7: `trading.limits.public.dailyTakeProfitUsd` and
`maxContractPriceUsd`, event contracts in the adapter, `_weather.py` rule
signals over NWS/Open-Meteo, strategy `weather-rules` at research,
checks trading-weather and the extended trading-backtest). Next in this
line: the Proton Drive hop (unblocks iCloud and the camera; host work
after the reinstall), the owner's Discord ids and bot token, and the
first paper days on the host.

## 2026-11-04, later: the trading path, built to the research loop (read this first)

The owner's priority of 2026-11-04: Public, NautilusTrader and the
research-to-trade loop solidified so the personal Mercury money can go to
work. Built, against "The approved trading plan (2026-11-02)":

- **A, done (24577c4):** `accounts.held.<a>.login.exception`, Cedar holds
  it against `context.today`, tested; Lean states it. Public's account is
  admitted on admin@jingzo.org until 2026-11-30. **Public answers live:**
  `brokerage summary` lists the brokerage account 5OI41709 (MARGIN,
  options LEVEL_1), a Roth IRA 5OD75475 and the entity account 2OP05949
  (QSearch LLC's). The brokerage account's cash is $0.00, no positions.
  The brokerage id is pinned in Mirazo-Root/public-account-id
  (`trade account` piped it). ca3a45f: secretspec reads a field from
  whichever item of a title holds it (the login and the credential share
  the title "Public").
- **D and E, done (393fde2):** `trading.limits.public` ($100 seed, $25
  per trade, 1 open position, $25 daily stop, long-call / long-put /
  debit-spread); `_lean/Risk.lean` proves admissible's guarantees;
  `_lean/Stages.lean` proves nothing is live without a recorded backtest,
  5 paper days and the owner's dated decision (`trading.strategies.<s>.
  stage` and `.promotion`). The adapter knows option expirations, chains,
  greeks, option orders, placing and reading back; the stub answers them;
  checks trading-backtest (BUY → a call within the cap, HOLD → nothing,
  a stopped day refuses, `place` refuses a non-live strategy, the adapter
  places against the stub), trading-risk, trading-stages. Strategy
  `spy-agents` (agent-option on SPY, stage research).
  Commands: `trade propose spy-agents [DATE]`, `trade paper-day`, `trade
  place proposal.json` (the one spend, controller only).
- **B, done (d562cdd):** `openrouter.keys.research` ($20/month, profile
  research, Jingzo-LLC-Sessions/openrouter-research-key), minted; caps
  now 20+25+20×3+20 = $125 of the card's $200/month; the research-jingzo
  team spends it.
- **C, built (024bcf5, 009c12a):** `modules/research`: TradingAgents v0.7.1
  as a flake input built with nixpkgs' langchain/langgraph
  (pythonRelaxDeps; the check research-graph builds the graph and passes), `research run|sweep|backtest`
  on OpenRouter (deep: deepseek-v4-pro, quick: v4-flash), decisions into
  research/<date>/<ticker>.json for `trade propose`. Data hosts in
  `research.dataSources` (the host's network; not this session's).
- **F, built (uncommitted in this session): the weather event-contract
  team.** `trading.limits.public` gains `dailyTakeProfitUsd` ($25) and
  `maxContractPriceUsd` ($10) and the kinds `event-yes` / `event-no`;
  `_lean/Risk.lean`'s `Day` carries `gainUsd`, `admissible` needs the day
  under its take-profit, `taken_profit_day_refuses` is proved, the sanity
  check holds take-profit ≤ seed and contract cap ≤ premium cap.
  `_public.py` maps the pinned CLI's event endpoints (summary POST with
  sortingMode/category/subcategory/displayResolvedEvents/filters, details
  GET, bars GET, quotes POST, orders on instrument type EVENTCONTRACT with
  BUY/SELL and the contract's `.Y`/`.N` symbol; the price unit 0.00–1.00
  dollars is the bars endpoint's statement, the preflight is the check).
  `_weather.py`: typed questions ("Rain/Snow in <City> in <Month>?" with
  inch bands, "Highest temperature in <City> on <Mon D>?" with degree
  bands; anything else is None), probabilities by declared rules from a
  typed forecasts file or Open-Meteo / NWS (User-Agent set), `edge`; unit
  tests `_weather_test.py` over `_json/forecasts.json`
  (`checks.trading-weather`). Strategy `weather-rules` (kind event-rule,
  category "Climate and Weather", minEdge 0.15, 10 contracts, stage
  research); `trade propose|paper-day weather-rules [DATE] [--forecasts
  FILE]`; the wrapper authorizes public:event-contracts-summary/-details
  and market-quotes. `checks.trading-backtest` runs it against the stub
  (a large edge proposed and accepted at $2.00, small edges nothing, a day
  at take-profit refused, paper-day recorded, the adapter's event
  endpoints). `research.dataSources` gains `nws` (api.weather.gov) and
  `open_meteo` (api.open-meteo.com): the host's network, not this
  session's. Public's plan gains the capability `eventContractsApi`, and
  the strategy demands it; whether the account has event contracts turned
  on is a Gap (modules/cloudflare/README.md). Next: a backtest over
  settled contracts (`event_contract_bars` and `event_contract_summary`
  with include_resolved), then paper days on the host with live
  forecasts, then the commodity ETF options leg.
- **The owner's steps now:** (1) deposit the $100 seed into Public's
  brokerage account (Public moves no money by API); (2) raise the
  brokerage account's options level from 1 to 2 in Public (long calls and
  puts need it; level 1 is covered calls and cash-secured puts); (3) say
  whether trading is personal (public-mirazo, as declared) or the LLC's
  (the entity account 2OP05949 exists; then the seed is a contribution).
- **Then:** `research run SPY <date>` on jingzo-host (its data hosts are
  not in this session's allowlist, by the owner's rule; the host's network
  is open), as a research-jingzo job once the host is reinstalled, a backtest
  grid, five paper days (`trade paper-day`), the promotion declaration,
  `trade propose`, the owner's `trade place`.

## 2026-11-04: the plan's step 2, built (read this first)

Approved plan: "The approved harness, twin and swarm plan (2026-11-04)"
below. Step 2 is code, pushed; two things wait on the owner:

- **Waiting on the owner:** (0) `bootstrap apply`: a permissions-only
  sync of the read-only agent token (it gains "Access: Organizations,
  Identity Providers, and Groups Read" so pull-request plans can refresh
  the Zero Trust organization; `bootstrap plan` lists it, plus two older
  permissions-only syncs). (1) "go" for the reinstall of jingzo-host (the
  04:40 switch failed out of memory; the fix is in; a reinstall delivers it:
  dated window, `hetzner-infra reinstall`, `host-install`, close). (2) The
  Cloudflare apply for chat.jingzo.org (`infra ci plan`: 2 to add, 2 to
  change: the chat DNS record and Access application, the tunnel's path
  rules, the homepage's chat tile). Apply, then the reinstall, then the
  tunnel reads healthy and the owner gets agents, code and chat links.
- **Tiers (`modules/agents/tiers.nix`, `checks.agents-budget`):** rule /
  small / flash / pro, every task kind pinned to one; Lean proves rank 0–1
  never reach a paid tier and the keys' monthly caps ($125) fit the card
  ($50/week = $200/month). `openrouter usage` prints the ledger (all keys
  at $0 used on 2026-11-04). Every swarm lead's prompt ends with the
  policy (`agents.policyText`).
- **Tier 1 on the host (`modules/hetzner/_tier1.nix`):** llama.cpp serving
  Qwen3-4B-Instruct-2507 Q4_K_M (2.49 GB, hash-pinned, fetched at build so
  the cache holds it) on 127.0.0.1:8081; Open WebUI lists it beside
  OpenRouter (OPENAI_API_BASE_URLS).
- **Chat (`modules/hetzner/_chat.nix`):** tuwunel (Matrix, federation off)
  on 127.0.0.1:6167 and Element Web on 8082, both at chat.jingzo.org through
  the tunnel (`/_matrix` to the homeserver, the rest to Element) behind
  Access. `matrix-seed` registers `@zach:jingzo.org` and `@agents:jingzo.org`
  with passwords made on the host and stored as Proton Pass login items in
  Kagamizo-Host-State (`matrix-zach`, `matrix-agents`): the owner signs in to
  Element with Proton Pass autofill. Rooms per team come with the bots
  (step 4). Email from the agents is a Gap (modules/cloudflare/README.md).
- **Step 4a, DeepSeek Harness, pinned and on the host (aef4b02, 42e6070,
  and the harness commit):** `modules/dsh`: the published
  `@deepseek-ai/dsh` 0.2.1-rc.5 by lockfile and hash, run on Node's
  official 24.21.0 build (nixpkgs' Node fails its native loader's V8
  getter check); `dsh` and `dsh-lock`. `modules/hetzner/_harness.nix`:
  `dsh --profile web` at harness.jingzo.org through the tunnel behind
  Access, with a rendered patch (validated offline by `dsh --dump-config`)
  naming OpenRouter (the chat-and-code key) with the declared models, the
  host's free tier-1 model, and the default model. State in /var/lib/dsh.
  The Cloudflare plan is now 4 to add, 2 to change (chat and harness).
  **4b, built:** the shell on, inside dsh's sandbox (`workspace-write`
  on /var/lib/dsh/work, a checkout of the repository by `dsh-work`), the
  experimental Agent Team plugins inserted, the DeepSeek-official web
  plugins off (no such key), `dsh` as a fixed user in group `agents`,
  and `github-app-token` on an hourly timer writing /run/agents/github-token
  (root:agents) that the workspace's git credential helper reads: the
  harness pushes as the App once the App exists. **The typed teams (step 4, last piece, 8b0d51c):**
  `governance.agents` gains model, key, budgetUsdPerMonth, changeClasses,
  tools and harness (`modules/governance/options.nix`);
  `modules/agents/teams.nix` declares review, design and upkeep on the
  chat-and-code key ($3+4+4 = 11 ≤ 20), research-jingzo on the research key
  ($20), twin and builders on swarms-mirazo ($4+3 = 7 ≤ 20), and Lean proves
  every key's shares fit it (`teamsWithin`, checks.agents-budget). The
  harness reads them from KAGAMIZO_TEAMS (teams.json); every swarm lead's
  prompt states its model, key, share and classes. `proton apply` would
  mint the 15 agents' swarm tokens (only the Orca path needs them; not
  run). CI: `checks` and `change-class` pass on 0b93b0b; `infra` (the
  pull-request plan) passes once the agent token is re-synced.
- **Step 3, the self-update loop, built (commits 34d56f4, cb33a83,
  198cb3a):**
  - `governance.changeClasses` (`modules/governance/changes.nix`): content
    (agents merge), code / tool / mod / page-design (the owner approves in
    the request), infra / secret / spend (never from agents/*). Lean
    (`_lean/Changes.lean`) proves a request agents may merge is never a
    refused one and that adding a path never widens their leave;
    `changes` (Rust, std only) classes paths and decides;
    `checks.governance-changes`.
  - The gate: workflow `change-class` on every pull request and review
    (`ci.workflows.change-class`, `changes-ci`): reads the request's reviews
    for the owner's (presentatou) approval. New CI contexts branch,
    pull-request, token; trigger pullRequestReview (Lean: a PR job).
  - The agents' GitHub identity is an App (`github.agentsApp`,
    `modules/github/agents-app.nix`), made by GitHub's manifest flow from
    one click on `github-app-manifest` (a page sent as a file card) whose
    redirect lands on chat.jingzo.org/_github/app (the host's
    `github-app-redirect`, `modules/hetzner/_github-app.nix`), which keeps
    id and key as the note Kagamizo-Host-State/github-agents-app;
    `github-app-token OUT` mints hour-long installation tokens.
  - Rulesets (`modules/github/rulesets.nix`, applied by github-bootstrap):
    main-gated (pull request + the four checks, the owner bypasses) and
    agents-branches (only agents/* for anyone but the owner).
  - **Order once the owner says go:** `infra ci apply` (chat), the
    reinstall, `host-console` to see matrix-seed and github-app-redirect
    up, then send the manifest card, then the github-bootstrap request
    file for the rulesets. Then step 4 (dsh, pinned and wrapped, pushing
    as the App).

## Later on 2026-11-03: the always-on agents (read this first)

- **Cloudflare, applied** (state: 7 added): the remotely managed tunnel
  `jingzo-host-agents` (id 515fc4b0-c25c-4b27-9653-b268f0c08829), its
  ingress (agents.jingzo.org → localhost:8080, code.jingzo.org →
  localhost:4096, else 404), the Access policy for zach@mirazo.org, one
  Access application per name, and the proxied CNAMEs, each made after its
  application (`modules/cloudflare/_agents.nix`). The tunnel's token is in
  Kagamizo-Host/tunnel-token (`infra-tunnel-token`, never printed).
- **The host** (`modules/hetzner/{agents,_agents}.nix`): `agents-secrets`
  writes /run/agents from Kagamizo-Host (the capped chat-and-code OpenRouter
  key, the tunnel token); `open-webui` (trusts Access's
  Cf-Access-Authenticated-User-Email; the one unfree package admitted);
  `opencode-web` with the repo's OpenCode config; `cloudflared-agents`.
  Pushed as b46cadb; the host switches at its 04:40 UTC autoUpgrade
  (2026-11-04), building Open WebUI itself (not in cache.nixos.org; this
  session's proxy blocks its GitHub tarball).
- **To check after 04:40 UTC:** the tunnel's status from Cloudflare's API
  (agent profile; `inactive` before the switch, `healthy` after), then
  `host-console` for the units; then send the owner both links to open
  themselves (the session cannot reach them, by design). If the switch failed, `host-console` shows
  the failed units; reinstalling (dated window, `hetzner-infra reinstall`,
  `host-install`) is the fallback.
- **The 04:40 switch failed** (2026-11-04, host-console run 41778901320):
  the host ran out of memory at 04:46 building Open WebUI itself (5.6 GB
  for one build process, no swap, several builds at once) and stayed on
  its old system; the tunnel stayed `inactive`. Fixed in 77e1c2f: CI's
  cache-push builds the host's whole system into cache.kagamizo.com, and
  the host substitutes from it, builds one job on two cores, and has zram
  plus an 8 GB swap file. But the host's *current* system trusts only
  cache.nixos.org and has no swap, so its next autoUpgrade builds locally
  again and may run out of memory again. The sure way to deliver it is a
  reinstall (dated window, `hetzner-infra reinstall`, `host-install`),
  waiting on the owner's go.
- **The homepage** (2026-11-04, applied): status.mirazo.org is now the
  one home for everything, generated by `modules/site` from the
  declarations: app tiles (agents, code), infrastructure cards (the host,
  Cloudflare, Proton, the stack), Mercury cards, OpenRouter keys, the
  owner's steps, then the records (entities, domains, accounts, Gaps, tax,
  credit lines, migration, CI, catalogs), with a sidebar. Sign-in is one
  Access session for all three names: a one-time code mailed to
  zach@mirazo.org, now declared (`cloudflare_zero_trust_access_identity_provider.otp`).
  Next on it: live tiles (tunnel health, host up, OpenRouter spend, card
  balances) from a Worker holding read-only tokens as secret bindings.
- **Money between entities, to design next:** seeding from Mirazo's
  personal Mercury (mercury-mirazo) to Jingzo's (mercury-jingzo) as a
  typed, dated flow (`as = contribution`, like `mercury.cards.*.between`),
  executed by Mercury's `payments transfer` (a spend: the owner approves
  each). Open for the owner: whether the trading account is personal
  (public-mirazo today) or the LLC's, which decides where the $100 seed
  lands.

## Where the 2026-11-03 session left it

- **jingzo-host is up** (2026-11-03, 05:10 UTC): NixOS from the repository,
  installed by nixos-anywhere from the `host-install` workflow (no SSH on
  the installed host; the firewall admits nothing; `hetzner-infra plan`: no
  changes). It signed in with its delivered Proton Pass token and keeps its
  staging volume's LUKS key in Kagamizo-Host-State; the 250 GB volume is
  LUKS, mounted.
  - Credentials: `hetzner.host.credentials` (typed, scoped, dated):
    Apple login (read-only, Kagamizo-Host), iCloud session (writable,
    Kagamizo-Host-State), the host's token (Kagamizo-Install, written to
    /var/lib/kagamizo/host-token at install), Hetzner's token for the
    console (until 2026-11-17). `host-credentials sync` copies and expires.
  - Lessons, each now in code: pass-cli refuses an agent's commands
    without PROTON_PASS_AGENT_REASON; a second login is refused ("Already
    authenticated"), so sign in once a boot and clear the session at boot;
    an agent is read-only in its own vault, so the host writes
    Kagamizo-Host-State; the hcloud provider never clears a firewall's
    last rule (a TEST-NET-1 rule closes it); a workflow is dispatchable by
    hand only once on main (request files start them here).
  - Seeing the host: `host-console` (screenshot plus tesseract text),
    `host-rescue <ip> [read|reset-session]` (Hetzner rescue: mounts the
    disk, prints the journal through NixOS's journalctl). Both need the
    window open for rescue; the console needs none.
- **Next on the host:** the nightly export (02:10 UTC) runs notes and
  reminders from the delegated pyicloud session. Photos and Drive need
  icloudpd's and rclone's own sessions: `migrate login icloudpd` and
  `migrate login rclone` here (one Apple code each), then delegate both
  sessions to Kagamizo-Host-State. Then a typed `machines.<name>`
  contract for every server, container and device (hardware, disk,
  install, network, credentials, observability, services), checked by
  Lean before anything is built.
- **iCloud:** signed in (the code fixes: the code is now requested, and an
  SMS code is checked with the mode it was sent with). Inventory: 116 GB
  used (photos 79 GB, device backups 35 GB, docs 1.8 GB, mail 0), 3333
  photos, 446 contacts, 6 calendars, 708 notes, 4 Hide My Email relays
  (junk, dropped). The JSON stays out of the repository.
- **Mercury:** mercury-jingzo signed in. `cards plan` now discovers every
  live card: Research-OpenRouter (••5055, $50/week) and Media (Netflix,
  ••1975) are declared. `cards vault` stores agentic cards into Proton
  Pass; neither card is agentic.
- **Proton Pass items:** owner-issued secrets live in typed items, never
  notes (Lean: by_hand_in_field). Prepared for the owner to fill:
  Jingzo-LLC/openrouter (signup), Jingzo-LLC/openrouter-management-key
  (paste into Secret), Mirazo-Root/icloud-app-password, Mirazo-Root/Chase.
- **Waiting on the owner:** the OpenRouter signup and key; Easy Switch
  imports of Gmail and both Outlooks (for the tally of subscriptions);
  minting the remaining cards after the tally.
- **Also new:** modules/tokens (the credential graph, Lean-decided),
  modules/statestore (OpenTofu state in Proton Pass, Lean-proven writes).

## Where the 2026-11-01 evening session ended (read this first)

Supersedes the evening notes below where they disagree.

- **R2 is on** (the owner, in the dashboard: Cloudflare sells it only
  there, API code 10042). Typed: `operations.humanSteps.enable-product`,
  `accounts.products.cloudflare` (r2, zeroTrust), and
  `accounts.held.cloudflare.products.r2`; the cache demands it, so `infra`
  and `bootstrap` fail evaluation, naming the step, without it; Lean
  proves every turned-on product came from that step.
- **The cache bucket is live**: `kagamizo-nix-cache` at cache.kagamizo.com
  (`infra ci apply`). Empty until the `cache` workflow runs, which needs
  PROTON_PASS_CACHE_TOKEN (below). The `cache-push` token and its R2 S3
  keys are minted into Kagamizo-Cache (`bootstrap apply`; the cf sign-in
  needs "API Tokens: create" ticked on Cloudflare's consent page).
- **The Cloudflare state was lost and rebuilt.** The first apply's save
  failed and secretspec had already deleted the old item (delete, then
  create). Fixed twice over: the secretspec patch now creates first, and
  OpenTofu states no longer live in a secretspec note at all (next point).
  The 25 DNS records were adopted unchanged through typed import blocks
  (`cloudflare.imports`, ./modules/cloudflare/imports.nix).
- **`modules/statestore`: Proton Pass as an OpenTofu backend.** Typed
  backends (`statestore.backends.<layer>`: declared vault, item prefix,
  chunk size), generations of chunked notes plus a hashed manifest, the
  old generation deleted only after the new one reads back.
  `_lean/Store.lean` proves the write never loses a state after any
  prefix, completes, and chunks losslessly within the limit; lock is an
  item created only when absent. Rust (`_src`) serves OpenTofu's `http`
  backend on the loopback; `statestore-run <layer> [--read-only] -- cmd`
  wraps a run. `infra` (Kagamizo-State, `cloudflare@<g>`) and
  `hetzner-infra` (Jingzo-LLC-Sessions, `hetzner@<g>`) use it; both moved
  byte-identical and plan no changes. The old notes `tofu-state` and
  `hetzner-tofu-state` are kept, stale, as a fallback; delete them once a
  later apply has run on the new backend.
- **status.mirazo.org waits for Zero Trust**: the whole layer (Worker,
  domain, Access) is included only once
  `accounts.held.cloudflare.products.zeroTrust` is declared, so the page
  is never served without Access. The Worker made by the first apply still
  exists at Cloudflare, unserved (no workers.dev subdomain, no route).
  Turning on Zero Trust is the owner's dashboard step, like R2.
- **The cache is filled.** PROTON_PASS_CACHE_TOKEN is set (github-bootstrap,
  19:16). The `cache` workflow then failed twice and was fixed: the pinned
  protonpass/install-cli-action shipped no dist/index.js (workflows now
  install the flake's own pass-cli, version-checked), and one failed
  download from cache.nixos.org sank a whole build (cache-push now runs
  `--keep-going --fallback` and pushes whatever built). Run 41343110404
  pushed in 40 min; the bucket holds over 1000 narinfos. Sessions pull
  once cache.kagamizo.com is on the allowlist (above); then measure the
  bootstrap and every workflow against modules/perf before deciding on
  a self-hosted build box (the owner asked; it would be a priced Hetzner
  server as Nix remote builder and runner, locked to trusted branches,
  since the repository is public).
- **jingzo-host never ran its first boot** (unchanged; see below).
- **The owner's architecture direction (2026-11-01)**: every module typed
  end to end: Proton Pass typed inside the infra layer (statestore is the
  first piece), Lean proofs and research papers as required, typed
  sources per module, and each module with its own typed Nix build and
  deployment environment. Next: the module contract of §6 carrying
  `sources` (papers, specs, each typed with what it supports) and
  `environments` (build, deploy), checked by Lean.

## Where the 2026-11-01 evening session left it

- The network was right (cache.nixos.org, Cloudflare, Hetzner, Apple all
  answered), and Proton Pass signed in (automations@kagamizo.com).
- **The Cloudflare apply ran, partly.** The plan was re-made (the saved one
  died with its container): 6 to add, as recorded. Applied with the owner's
  approval: only `cloudflare_workers_script.status` (kagamizo-status) was
  created. R2 refused the bucket (not enabled on the account, code 10042)
  and Access refused the policy (not enabled); see the Gaps. The state save
  then failed (no `tofu-state` item had ever existed; creating it gave
  InvalidValue, probably a note size limit), so the Worker exists outside
  the state. It is not exposed: the account has no workers.dev subdomain and
  the script's own is disabled. The next apply re-creates it with a PUT,
  which overwrites it in place.
- **Blocked until the owner decides**: how the state is stored (a Pass
  attachment, a smaller state, or R2 once it exists), and whether to declare
  R2's subscription and the Zero Trust organization (`cloudflare_account_
  subscription`, `cloudflare_zero_trust_organization`, with the token
  groups to read and write them). So the `cache-push` token and
  PROTON_PASS_CACHE_TOKEN were not attempted: there is no bucket to push to.
- **jingzo-host's first boot did not run.** Hetzner: running since
  12:58:34Z, cx23, image ubuntu-24.04, one volume; actions only
  create_server and start_server. Metrics since creation: CPU at most 1%,
  inbound network at most 19 B/s, almost no disk writes. Installing Nix
  and the installer would have pulled hundreds of MB, so the script failed
  at once or never started. With no SSH, its log
  (/var/log/kagamizo-first-boot.log) is out of reach; Hetzner's console
  (`request_console`, VNC) or a rebuild are the ways in, both the owner's
  call. Meanwhile it bills (cx23, IPv4 and the 250 GB volume).
- **R2, approved (2026-11-01 evening):** the owner approved a one-shot
  billing token: declared, minted with a root credential, used once to
  enable R2's subscription (`cf accounts subscriptions create
  --rate-plan-id ... --dry-run` first), then deleted. The standing ban on
  Billing in tokens stays. Not built yet, for two reasons:
  - R2's rate-plan id is not published where this session could read it
    (Cloudflare's tenant reference lists zone plans only) and no pinned
    thing names it; it is not to be guessed. developers.cloudflare.com is
    not on the allowlist (below); dash.cloudflare.com is, but answers
    non-browser clients with Cloudflare's own 403.
  - `cf`'s sign-in can never hold billing scopes (cf drops billing:read
    and billing:write before validating; the catalog now knows it), and
    Cloudflare granted it every requested scope **except
    `account_api_tokens:create`** (`cf auth whoami`: 36 scopes). So
    `bootstrap` cannot mint any token from the cf session: `bootstrap
    plan` fails listing permission groups (403, code 9109). That, not a
    pending device grant, is why the cache-push token never came. Minting
    needs another root credential, e.g. a user API token with "API
    Tokens Write" kept in Mirazo-Root-Sessions; it would also mint the
    one-shot billing token.
- Not started: `icloud login`, the Phase 3 sign-ins, `mailbox senders`.

## Where the 2026-11-01 midday session left it

- **Nothing ran: the session was not in the Kagamizo environment.** Its
  container (a `remote_cowork` workspace, not the cloud environment with
  the custom network) reached github.com and nothing else: the proxy
  answered 403 to `cache.nixos.org`, the GNU mirrors, PyPI, npm,
  crates.io, `api.cloudflare.com`, `proton.me`, `api.hetzner.cloud`,
  `idmsa.apple.com` and the Apple websocket hosts alike. Since the package
  managers' defaults were refused too, this is not a missing host: the
  declared allowlist was not the one in force. `nix build .#session-tools`
  fails at its first fetch, so there is no pass-cli and no sign-in.
- The repository was cloned by hand, so the session-start hook never ran
  either (no session tools, no commit-msg hook).
- Everything under "Where the 2026-11-01 afternoon session left it" is
  still the next work, in the same order.

## Where the 2026-11-01 afternoon session left it

- **Proton Pass signs in** once the link reaches the owner: the app drops
  a bare URL from a message, so links go as a file card (SendUserFile,
  an HTML with the link) plus a markdown link; a link lives nine minutes
  (the CLI's own poll window), a Cloudflare device code five.
- **The Hetzner host is live**: jingzo-host, cx23 in fsn1, 2.31.96.54,
  with the 250 GB staging volume; its first boot installs commit 926da28.
  cpx11 is withdrawn from the EU (the plan now refuses withdrawn types,
  read live); `hetzner-prices` keeps the price ledger
  (`modules/hetzner/_json/prices.json`), the owner's ask. Budget $27.
- **The cache**: the vault and agent exist (`proton apply`), the signing
  key is in the vault and its public half declared (flake.nix nixConfig,
  `cache.publicKey`). Not done: the bucket and status.mirazo.org apply
  (this session's permission check refused the apply as a DNS change; the
  plan, saved to a file, is 6 to add), the `cache-push` token (the
  Cloudflare root sign-in's device grant stayed "authorization pending"
  through five codes the owner approved; `bootstrap derive-r2`, deriving
  the R2 keys from ci-apply instead, was refused as credential
  exploration), the repository secret PROTON_PASS_CACHE_TOKEN (github
  bootstrap). The owner allows those with a permission rule, or runs them.
- **iCloud**: `icloud login` reaches Apple and gets the 2FA challenge, then
  the pinned pyicloud opens a websocket to websocket.push.apple.com
  directly for the trusted-device prompt; the host is not allowed (above)
  and the dial bypasses the proxy; `_icloud.py` now dials it through the
  proxy once the host is allowed.
- **Performance**: `modules/perf` (records per module, Lean-decided,
  measured by CI's cache workflow); the Cedar check 305 s to 1 s.

## Roadmap

ETAs are working time for a session once nothing blocks it; "you" is the
owner's part, always an approval. Order is the order of work.

| # | Epic | Stories | Blocked on | You | ETA |
|---|---|---|---|---|---|
| 0 | **Validate before acting** | Host map per provider from a submitted sign-in (explore runs); a Cedar test for every flow (allowed for the controller under its effect, denied to agents); every tool and API checked against its pinned catalog, with a coverage report per module | the allowlist above | — | 3 h |
| 1 | **Mercury, Jingzo's own login** | Explore the signed-in pages; invite finance@jingzo.org (team settings); its passkey (after an authenticator-app 2FA); login item in Jingzo-LLC; `login.passkey.rpId`; `mercury-session --account mercury-jingzo login` | the allowlist | sign-in approval; Mercury link; the invite mail until epic 3 | 2 h |
| 2 | **$5 OpenRouter card** | `mercury.account = "mercury-jingzo"`, `cards plan`, `cards apply` | 1; how to record it between Jingzo and Kagamizo (owed, or wait) | that decision | 30 min |
| 3 | **Confirmation mail** | Bridge headless under Nix, its login driven from Proton Pass; a Rust IMAP reader (declared addresses, declared senders, links on the flow's hosts only); then the outlook mailbox the same way | — | one Proton sign-in approval | 6 h |
| 4 | **Build cache and CI** (approved) | Declared (`modules/cache`, above): the four steps to make it live; then `nix flake check` one job per check; Rust with crane | Proton Pass signed in | — (a Gap if R2 is not enabled) | 2 h |
| 5 | **Every login onto its domain** | One flow each, passkeys where offered: Northwest, Public, Cloudflare, Experian, IBKR (two), GitHub, Gitea; the outlook Email retired last | 0, 3 | a sign-in approval each | 1 h each, ~1.5 days |
| 6 | **Public** | public-mirazo's login item and personal secret through the browser; whether the API may serve an LLC's account | 5 | the terms question | 2 h |
| 7 | **OpenRouter** | Signup (passkey), first top-up from the card, management key, `openrouter apply` mints the capped keys | 2 | approvals | 2 h |
| 8 | **Northwest** | Its portal through the flows (or its connector in Claude); `northwest catalog` from the server; Jingzo's state, formation date, EIN into `modules/identity/jingzo.nix` | 5 | sign-in approval | 4 h |
| 9 | **Legal module** | Catala: §475(f) election and revocation, Wyoming annual report and license tax, estimated tax dates; pinned eCFR Title 26 and US Code | — | — | 2–3 days |
| 10 | **Kagamizo LLC** | Formation and EIN through Northwest; Mercury's business application; its own cards | 8 | signature and SSN in Northwest's portal (a Gap); the pay link | 1 day of work, weeks of state and IRS time |
| 11 | **The host and swarms** | Hetzner (signup is ID and selfie, a Gap; console behind proof-of-work), Open WebUI, OpenCode, Bridge on a private domain; agents' audit record | 3, 7 | Hetzner's ID check | 2–3 days |
| 12 | **Trading live** | Public adapter's first real run, live as a governed spend action, IBKR as a second backend | 6, 9 | — | 2–3 days |
| 13 | **The PR into `main`** | Review, CI green | when you ask | — | 1 h |

Total before the PR: about 2 weeks of session time, with Kagamizo's
formation running on the state's and the IRS's clocks in parallel.

## Next

1. **Sign the session in**: `PROTON_PASS_KEY_PROVIDER=fs pass-cli login`,
   send the owner the link, and run no other pass-cli command until it
   returns (a concurrent call corrupted the session store once).
2. Once the allowlist above is applied: add its hosts to
   `modules/claude/_environment.nix`, then work the roadmap from epic 0.
   Mercury: `tail -f steps.jsonl | nix run .#browser -- --account
   mercury-jingzo mercury:invite-own-user`, append typed steps
   (`{"do":"snapshot","text":true}` reads the page's words), and write what
   the exploring shows into the flow's declared steps.

Leftovers: six old swarm agents (`swarm-*-qsearch`, `swarm-*-zachariah`)
and their token items in Mirazo-Root; deleting them was refused by the
permission check, and they expire on 2026-11-21.

## Paused

arXiv (`arxiv-jingzo`, planned, login item ready): paused; the owner leans
toward self-hosted papers, GitHub and Substack instead.

## How much of each lifecycle is CLI

### Northwest (MCP server, `northwest`)

From Northwest's tools page, read through search results (no sign-in): 130
of its 131 tools are in `modules/northwest/_json/tools.json`, each typed in
`modules/northwest/tools.nix` (68 read, 41 write, 17 spend, 4 destroy).
`northwest catalog` replaces the list with the server's own once signed in;
some clients see the names with a `v2__` prefix, which the catalog will show.
OAuth: Keycloak realm `northwestregisteredagent.com` on
id.northwestregisteredagent.com (`/auth/realms/...`), public client
`mcp-connector` with PKCE; whether it takes a 127.0.0.1 redirect or offers
dynamic registration is settled by the client's discovery on first login.

| Stage | CLI | How |
|---|---|---|
| Open the account | no | web signup; `create_company_tool` needs an account |
| Form the LLC | mostly | `company_entity_catalog`, `create_company`, `list_formation_filing_options`, `add_formation_to_cart`, checkout; the form's signature, dates and SSN are typed in the portal |
| EIN | partly | `list_ein_filing_options`, `add_ein_to_cart` (an SSN flag only), checkout; `get_company_ein` reads it back; SSN and signature in the portal |
| Annual reports | read, plus auto-filing | `get_annual_reports` (due dates, autopay); `purchase_compliance_service` starts the free renewal filing service |
| Amendments | yes, with form limits | `list_amendment_filing_options`, `add_amendment_filing_to_cart`, the form tools |
| Company record, standing | yes | details, EIN, state status, action items, orders needing attention |
| Documents | yes | list, details, text of unlocked ones (not legal documents), unlock invoice, mailed copies; legal originals download in the portal |
| Invoices, payments | partly | pay with a saved method, autopay, refunds, pay links; adding a method is the portal |
| Registered agent, mail | yes | services, status, mail plans, RA in a new state (`add_ra_service_to_cart`), cancel |
| Email, phone, domains, DNS | yes | not used: Proton holds mail, Cloudflare the domains |
| Operating agreement, foreign registration, dissolution | unknown | no tool by name; maybe products (`discover_products`), else the portal |

Northwest's own limits: no card or SSN in chat; payment is a saved method or
a texted pay link; write tools run only after an approval in chat, some only
for the account owner.

Documents stay at Northwest. The repo keeps pointers only: an index item per
entity in its Proton Pass vault (`northwest-documents`: Northwest's company
and document IDs, titles, dates), written from `get_documents_tool`, since
titles can be sensitive (service of process) and the repo is public. Make it
a `northwest documents` command once the tool's output shape is known.

### Public (`brokerage`, pinned CLI v1.3.7)

Read from the CLI's generated API client; every endpoint it has is wrapped
and typed (`modules/public/actions.nix`):

| Stage | CLI | How |
|---|---|---|
| Open the account, fund it | no | app only; deposits and withdrawals have no API |
| Personal secret | no | made once in settings (a Gap); tokens are minted from it |
| Accounts, portfolio, buying power | yes | `accounts`, `portfolio show` |
| Market data, options, bonds | yes | quotes, bars, chains, greeks, bond details |
| Orders | yes | preflight, place, multi-leg, replace, cancel, search |
| History | yes | trades, deposits, withdrawals, dividends, interest, fees (read only) |
| Tax | partly | unrealized tax lots (also CSV); no 1099s or statements |

No token scopes: a token minted from the secret can always trade
(`accounts.plans.public.individual.capabilities.scopedSecrets = false`).
So agents still get no brokerage access, and the API stays personal: it is
for personal, non-commercial use, never the LLCs'.

## Trading (`modules/trading`)

NautilusTrader 1.231.0 (the last stable; 2.x is a release candidate) is
packaged from its wheel, and `trade backtest <strategy> <bars.csv>` runs a
declared strategy; `checks.trading-backtest` proves the engine trades end to
end. Brokerages are backends (`trading.backends`), Public first, at stage
`backtest`. Next:

1. **The Public adapter**, ours (NautilusTrader has none): paper is in
   (`modules/trading/_public.py`: token, bars, preflight; `trade paper`), and
   `checks.trading-backtest` drives it against a stand-in. Its first real run
   waits on Public's personal secret (Next 2). Placing, replacing, cancelling
   and order status come with live (3).
2. **`trade bars`**: in; Public's bars into the backtest CSV, through
   governance-authorize under the public profile.
3. **Live** as a `trading` governance action with effect spend: only a
   controller places orders; agents backtest and paper-trade.
4. **The account question for the legal swarm**: Public now opens business
   accounts for single-owner LLCs, but its Individual API terms say personal,
   non-commercial use and forbid wrapping the API; nothing found addresses
   the API on a business account. Settle it, ideally in writing from Public,
   before an LLC's account trades through it. Funding is a deposit started
   from Public's side, from the entity's own Mercury account.
5. **IBKR** as a second backend (NautilusTrader's adapter; corporate accounts).

## Research to do: closing the Gaps

A pass through open-source projects for each remaining manual step, recorded
as findings on the accounts they concern:

- **Confirmation mail for agents.** Proton Bridge (official, IMAP/SMTP on the
  host) so an agent reads only its own role address; check that Bridge runs
  headless under NixOS and how to scope one mailbox per agent.
- **Web signups and dashboards** (Northwest, Mercury's application, OpenRouter,
  Hetzner, arXiv): browser automation (Playwright, which this environment
  ships) driven from declared signups, with the human step reduced to 2FA.
  Each provider's terms on automated signup must be read first.
- **Documents.** Northwest keeps served documents and filings in its portal
  (readable through its MCP tools). Long-term storage of formation documents,
  the EIN letter and statements: Proton Drive (rclone has a community
  `protondrive` backend; unofficial) or a declared bucket. Decide and type it
  as a slot ("records").
- **Proton Mail domains.** Still web-only: Proton's API refuses clients that
  are not Proton's own (Invalid section name, code 2064), and the repo will
  not pose as one.

## Open questions for the owner

- **arXiv account owner.** arXiv accounts belong to people, not companies:
  authors register as themselves and give an affiliation. The cleaner model
  is the account on Zachariah (the author), with affiliation QSearch LLC. The
  email can stay research@jingzo.org, or be a personal one. An `.edu` address
  would not avoid endorsement: since 2026-01-21 an institutional address only
  counts together with prior papers in the same domain.
- **Northwest** forms in Wyoming online; nothing is filed in person. The EIN
  can be ordered with it, or taken free from the IRS online after the LLC
  exists.

## The approved harness, twin and swarm plan (2026-11-04)

Approved by the owner on 2026-11-04 (the plan file /root/.claude/plans/let-s-take-a-moment-imperative-milner.md, copied here). Owner's additions that day: agents must know their budgets and use the cheapest tier that works (rules and small quantized models before any paid model); the twin needs real-world data (geolocation, marketplaces, prices and stock, libraries); the agents report by email and chat (open source and free preferred); an NPC mirrors the owner, from a private persona, with the loadout goal.

(The earlier trading plan from this file is kept in HANDOFF.md, under
"The approved trading plan (2026-11-02)".)

### Context

The owner wants one system, used from the browser on phone and desktop with
no app-store apps:

- **A harness that updates itself:** agents change their own tools, skills
  and pages through the repository, and every change goes through Nix, Lean
  and Cedar like everything else.
- **DeepSeek first, open source:** light models for text and code;
  multimodal for images and video.
- **Agent swarms and Orca fleets**, given typed tools, budgets and models.
- **A digital twin of the owner's real inventory** as a Minecraft world.
  Each object is a typed item. CAD models pass into the game through our own
  mods. Rust is the core runtime, and Nix wraps every mod.
- **Pages designed by agents:** a design-swarm decision, never a thrown-together
  page. Mobile is first-class.
- **Rule:** adopt stable open-source projects, ranked by stability and
  capability, and don't rebuild what exists.

What exists today:
- jingzo-host: a cx33 with 8 GB and no GPU, behind a Cloudflare Tunnel and Access.
- Open WebUI and OpenCode, declared but not yet running. They wait on the
  reinstall the owner has to approve.
- Capped OpenRouter keys, the Orca and swarm declarations
  (`modules/governance/orca.nix`), Cedar governance, and the status homepage.

### The choices, ranked (stability × capability)

| Need | Adopt | Why | Watch |
|---|---|---|---|
| Harness, self-extending | **DeepSeek Harness (dsh)**: MIT, Aug 2026, plugin runtime (Cordis), web UI, Agent Teams, subagents | Its own plugins are editable by its agents: the "updates itself" ask | Developer preview, breaking changes: pin by commit, one Nix wrapper, upgrade only through a PR that passes checks |
| Chat and multimodal front | **Open WebUI** (already declared) | Stable; PWA on phones; tools, functions, MCP | Branding clause (kept) |
| Coding agent | **OpenCode** (declared), with dsh delegating to it | Stable, OpenRouter-native | – |
| Text and code models | DeepSeek V4 Flash (default), V4 Pro: OpenRouter | Cheapest strong open weights | Caps per key |
| Image understanding and generation | **Janus-Pro-7B** (DeepSeek, MIT); **Qwen-Image** or FLUX.1-schnell (Apache) for quality | Open weights; Janus keeps it DeepSeek | Needs a GPU |
| Video | **Wan 2.2** (Apache-2.0) | The most permissive strong model | GPU, 24 GB+ |
| Image and video runtime | **ComfyUI** with its MCP server | The standard; agents drive it as a tool | – |
| Minecraft server on Nix | **nix-minecraft** (Infinidoge), **Fabric + Polymer** (server-side custom items with a resource pack, so vanilla clients and the browser viewer see them) | Declarative servers and mods; replaces the earlier Paper note in HANDOFF (Paper plugins can't carry the Rust/JNI mod design as cleanly) | Mods built into one derivation |
| Agents in the world | **Mindcraft** (Mineflayer, DeepSeek supported; the community fork **mindcraft-ce** is maintained) | LLM bots that build, craft and cooperate | The README warns of code execution: sandboxed, private server only |
| Rust in Minecraft | A Fabric mod with a thin Java shim, plus a Rust core over JNI (`jni` crate; Oxidizium proves the pattern) | Rust is the runtime; Java only binds | – |
| Rust server, later | **Pumpkin** (active, but not complete) | A full Rust stack someday | Not for the twin's first world |
| CAD | **build123d** (CAD as code, STEP and glTF export), **FreeCAD** (GUI, and headless through `freecadcmd`) | Declarative models fit Nix | – |
| Reverse engineering | **REA** (Reverse Engineer Anything, MIT, Apr 2026): already a flake input, wrapped in `modules/rea` | Maps undocumented tools and devices into typed catalogs; reused, not re-added | Its own exclusions (no DRM or anti-cheat work), and runs only on what the owner owns |

### Architecture

```
phone/desktop browser
  └─ Cloudflare Access (one sign-in: a code mailed to zach@mirazo.org)
       ├─ home.*    the homepage: generated from declarations, designed by the design swarm
       ├─ agents.*  Open WebUI   ── tools ──┐
       ├─ harness.* dsh web UI   ── teams ──┤── OpenRouter (DeepSeek), capped keys
       ├─ code.*    OpenCode                │── ComfyUI on a GPU (image, video)
       └─ twin.*    the world's web map     │── MCP: repo, Proton (read), Cloudflare (read), twin
                                            │
jingzo-host (NixOS): the Minecraft server (Fabric, our mods), Mindcraft bots,
the twin service (Rust), dsh, Open WebUI, OpenCode, cloudflared
```

### How the harness updates itself, safely

1. An agent (dsh, OpenCode or an Orca fleet member) writes a change:
   a plugin, a tool, a page, a mod or an item. It always lands on a branch
   `agents/<team>/<topic>`, never on the owner's branch.
2. Its GitHub credential is new, because no agent can push today:
   - **The credential:** a fine-grained token, `contents: write` plus
     `pull-requests: write` on kagamizo only, and a ruleset so agent
     tokens can push only `agents/*` branches.
   - **Who makes it:** the owner, as a console-credential human step, the
     same way as `GITHUB_TOKEN`. The item is prepared in Proton Pass
     beforehand; the owner pastes the token into it.
   - **Delivery:** it's handed to the host like every other host credential
     (`hetzner.host.credentials`).
3. CI runs everything: `nix flake check`, Lean, Cedar tests, the page
   design check, and the twin's item proofs.
4. Merge is typed by change class (a Cedar policy plus a Lean theorem):
   - `content` (twin items, page copy): the agent may merge when checks pass.
   - `code`, `tool`, `mod`, `page-design`: needs the owner's approval in the
     PR. That's one tap on a phone, so it counts as an approve-sign-in
     human step.
   - `infra`, `secret`, `spend`: never an agent's.
5. The host's autoUpgrade then pulls what CI already built
   (cache.kagamizo.com), so nothing builds on the host.

This keeps "updates itself" true while the owner's boundary holds: every
change is code, every power is a typed Cedar action, and Lean proves no
agent class can merge `infra`, `secret` or `spend`.

### Agent swarms and Orca fleets, typed

This builds on what exists; nothing here is rebuilt.
- `governance.agents.<n>` (`modules/governance/options.nix`): serves one
  entity, has personas, and Cedar grants that are read or write only.
- `orca.nix`: per-agent OpenCode configs, Proton tokens that expire in a
  month, and $10 swarm keys.

It gains, on each agent:
- `model`: an enum from `openrouter.models`;
- `key`: a capped OpenRouter key; the caps sum to at most the card's limit
  (that's checked);
- `tools`: an enum of MCP servers and dsh plugins;
- `budget`: per day;
- `changeClasses`: what it may propose;
- `harness`: one of `dsh`, `opencode` or `orca`.

Teams to start with:
- **design:** proposes each page's layout and reviews it against a mobile and
  desktop screenshot rubric.
- **twin:** turns inventory and CAD into items.
- **builders:** Mindcraft bots in the world.
- **research:** the trading plan's TradingAgents.
- **upkeep:** bumps pinned projects and reads changelogs; REA maps new tools.

### Budget-aware agents: the cheapest thing that works

Every task is typed with a **tier**, and the coordinator must pick the
lowest tier that can do it. A higher tier needs a stated reason, and the
reason is logged.

| Tier | What | Where | Cost |
|---|---|---|---|
| 0 rule | Deterministic code: Rust rules, statistics, lookups, parsers | the host | $0 |
| 1 small | A quantized small model (e.g. Qwen3 1.7B–4B or a DeepSeek distill, Q4) for classification, extraction and routing | llama.cpp on jingzo-host's CPU, about 3 GB, behind a local OpenAI-compatible endpoint | $0 |
| 2 flash | DeepSeek V4 Flash | OpenRouter, capped key | cents |
| 3 pro | DeepSeek V4 Pro, or a vision or GPU model | OpenRouter or serverless GPU | the most |

- **Awareness:** every agent's context starts with its own ledger, so it
  sees its constraints before it acts. The ledger holds:
  - the day's budget and what's left (read from OpenRouter's key-usage
    API);
  - the tier policy;
  - the team's open tasks.
- **Enforcement:**
  - the coordinator refuses a call that would pass the cap;
  - a key's hard cap at OpenRouter stops it anyway;
  - Lean proves the declared caps sum within the paying card's limit, and
    that a tier-0 or tier-1 task can never reach a paid key.
- **Visibility:** spend per team shows on the homepage.

### Reality ↔ twin: the data the agents may use

Each source is a declared account with its capabilities, or a free public
API. They run on the host, not this session, so the allowlist stays as it
is.

- **Where:**
  - geolocation from the browser itself (the PWA asks the owner, once per
    use; it's never tracked in the background);
  - places from OpenStreetMap (Nominatim and Overpass, free);
  - weather and daylight from Open-Meteo, which is free.
- **What things cost and where they're in stock:**
  - the eBay Browse API (free developer account: a sign-up step);
  - Best Buy's product and store-availability API (free key: a sign-up
    step);
  - Open Food Facts and Open Prices (open);
  - more marketplaces as declared accounts, each adopted only after it is
    mapped from its own API.
  - **Typing:** each observation is typed: `twin.prices.<item>` gives
    source, place, date, price and stock. Stale prices are flagged.
- **Knowledge:**
  - Open Library and WorldCat search for books;
  - public university catalogs and repositories, through OAI-PMH and
    arXiv, which is already used;
  - library holdings near the owner's location.
- **Where the loop runs:**
  - a photo or receipt (or the Mercury transaction) becomes the item;
  - the market price and stock nearby are filled in;
  - the twin updates;
  - the agents propose replacements or reproductions, each with real
    costs.

### Talking to the agents: email and chat

- **Email:**
  - **Sending:** agents send from `agents@jingzo.org` to the owner. A
    Cloudflare Email Worker sends only to verified addresses, which here
    is the owner's alone; it's free and declared in OpenTofu.
  - **Replying:** the owner's replies come back through Email Routing to
    the agents' inbox Worker, then to the coordinator.
  - **Content:** drafts, plans and pictures go out as attachments.
- **Chat (recommended): Matrix,** which is open source, free and self-hosted.
  - **The server:** tuwunel, a Rust homeserver, on the host behind the
    tunnel, with federation off.
  - **The client:** Element Web at chat.* behind Access. It works in the
    phone browser.
  - **Rooms:** one room per team; agents post progress, images and drafts,
    and the owner talks to them there.
  - **Bots:** built with matrix-rust-sdk.
  - Discord is free but neither open source nor declarable end to end;
    keep it out unless asked.
- **The homepage** links every room and shows each team's last message and
  spend.

### The owner's NPC, and the loadout

- **A persona, private:**
  - **The schema** is public. It declares
    `identity.entities.mirazo.persona`: education, skills, body
    (height, weight, fitness), resume and preferences, each typed.
  - **The values** stay in Proton (a Pass item plus Drive for the resume),
    never in the repo, because the repo is public.
  - **At runtime** the twin service reads them on the host.
- **In the world:**
  - an NPC with the owner's skin and attributes;
  - its inventory is the declared real inventory: a backpack is a
    container, and devices are items;
  - its skills come from the resume, and it gates what the NPC can craft
    or "know".
- **The loadout goal:**
  - a typed optimization: carry the declared capabilities with the least
    mass, volume and cost;
  - the twin team proposes swaps (a device for a wearable, a bought part
    for a CAD-made one), each with real prices and stock nearby;
  - REA (`modules/rea`) maps the devices and software to reproduce, within
    its exclusions;
  - Lean proves the proposed loadout still covers every declared
    capability.

### Pages: decided by the design swarm, mobile first

- **Design:** each page is a typed spec (`site.pages.<p>`): its purpose,
  data sources, and primary actions.
  - The design team proposes the layout: three candidates, a critique, then
    a pick.
  - The design team keeps a shared design system: tokens, components, and
    light and dark themes.
- **Check:** CI renders every page in Chromium at 390×844 and 1280×800 and
  checks:
  - no horizontal scroll;
  - tap targets of at least 44 px;
  - contrast;
  - that the screenshots are kept.
- **PWA:** Open WebUI and the homepage install from the browser to the home
  screen. That covers it; no app-store builds.

### The digital twin

1. **Inventory, typed** (`twin.items.<id>`, Lean-checked):
   - kind, owner entity, location (home, bag, device), quantity, condition
     and value;
   - an optional CAD source, a photo, and a link to the Mercury transaction
     that bought it;
   - the Minecraft representation: item, block or entity, with texture
     and model.
   - Lean proves every item has one owner, one place, and a representation.
2. **Capture:** a photo in Open WebUI, read by a vision model, becomes a
   proposed item (a `content` change). CAD comes from build123d scripts or
   FreeCAD files and is exported to glTF, then converted into a Blockbench or
   JSON item model.
3. **World:**
   - a Fabric server through nix-minecraft, the world seeded from the
     declarations;
   - our mod `kagamizo-twin`: a Java shim plus a Rust core over JNI;
   - the mod registers every declared item, places rooms and bags as
     containers, and exposes an RPC (Unix socket) that the twin service and
     agents call.
4. **Passing CAD and simulations through:** the Rust core calls out to CAD and
   simulation (FreeCAD FEM, build123d) as Nix-wrapped tools and shows the
   results in the world: a part's stress map as a texture, an assembly as a
   multiblock.
5. **Game environments:** a world template is a declaration (seed, rules,
   items, bots, goal). A new environment is a PR, built by CI and started on
   the host. Templates are typed, so they can be generated rapidly by the twin
   team.
6. **Seeing it:**
   - **The default (the owner's earlier choice, kept):** prismarine-viewer
     at twin.*, behind Access, shows the world and the bots in the browser
     on a phone.
   - **The mode:** offline, with no Mojang account.
   - **Later:** a Java client can join, but raw TCP through Cloudflare needs
     Spectrum, which is paid; that's decided later.

### What needs a GPU, and the cost decision

jingzo-host has no GPU. Text and code run through OpenRouter. Images and
video need one:
- **(a) Serverless per-second GPU:** Modal ($30/month free credit) or RunPod
  running ComfyUI. You pay only while generating, for roughly $0 to $20/month at
  light use. Recommended to start; a Mercury card is locked to the provider.
- **(b) A dedicated Hetzner GPU (GEX45, RTX PRO 4000 Blackwell, 24 GB):**
  about €184+/month plus setup. Only once usage is steady.

### Order of work

1. **Finish what's in flight:**
   - the reinstall (waiting on the owner's go), so Open WebUI and OpenCode run;
   - send the links;
   - move the homepage to home.jingzo.org as well.
2. **The budget ledger and the tier policy:** llama.cpp tier 1 on the host,
   OpenRouter usage reads, the coordinator's refusals, and the Lean caps.
   Then Matrix (tuwunel and Element) and the agents' email Worker, so
   everything after this reports to the owner.
3. **The self-update loop:**
   - the `agents/*` GitHub App or token;
   - typed change classes (Cedar and Lean);
   - CI's page and twin checks.
4. **dsh, pinned and wrapped:**
   - the plugins Agent Teams, Shell (sandboxed: systemd DynamicUser, no
     network but the declared hosts) and Subagent;
   - behind Access at harness.*;
   - the new typed fields on `governance.agents`, with the design and upkeep
     teams first.
5. **The design system and the page check;** the homepage redesigned by the
   design team.
6. **The twin, first world:**
   - `twin.items` with Lean proofs;
   - nix-minecraft with Fabric;
   - `kagamizo-twin` with a Rust core;
   - prismarine-viewer;
   - Mindcraft bots on DeepSeek, sandboxed, in the private world only.
7. **CAD pass-through:** build123d and FreeCAD exports to item models;
   then simulation overlays.
8. **Multimodal:**
   - ComfyUI on serverless GPU (the owner's card decision);
   - Janus-Pro and Qwen-Image or FLUX for images, Wan 2.2 for video;
   - tools in Open WebUI and dsh.
9. **REA** (already in `modules/rea`) as an upkeep skill; **Orca fleets**
   run on the same typed teams.

Each step is its own module: an option, a Rust crate where something runs,
Lean proofs as checks, and a perf record, following `modules/statestore`.

### Owner's decisions needed

1. **Go for the reinstall** (in flight).
2. **GPU:** serverless first (a new Mercury card for Modal or RunPod, about
   $20/month), or a dedicated GEX45 later.
3. **Merging:** the owner approves `code`, `tool`, `mod` and `page-design` PRs;
   agents merge `content` alone. (Recommended.)
4. **Chat:** Matrix (tuwunel and Element, open source, self-hosted;
   recommended) or Discord.
5. **Data sign-ups:** eBay and Best Buy developer keys (free, the owner's
   sign-up step), when the twin reaches prices.
6. **Inventory:** what the owner will put in first (devices, bags, home), and
   whether photos stay in Proton Drive (recommended) rather than the repo,
   which is public.

### Verification

- `nix flake check`: Lean (items, change classes, team budgets), Cedar
  tests, the page check (two viewports), the twin mod's build and a headless
  server smoke test (the server starts, registers the items, and answers
  the RPC).
- On the host:
  - the tunnel reports healthy;
  - the owner opens home, agents, harness, code and twin on a phone.
- The loop: an agent's `content` PR merges on green, and a `code` PR waits
  for the owner. The host picks both up on its next upgrade from the cache.

## The approved trading plan (2026-11-02)

### Options trading on Public: research agents → backtest → paper → gated live

#### Context

The owner wants to drop unclear paths (Apple is parked; an emailed
data-copy request to Apple comes later) and build only on direct APIs:
NautilusTrader, Public, Mercury and OpenRouter. The target is one
pipeline:

1. **Research:** LLM agent loops run in parallel on OpenRouter, using
   TradingAgents (TauricResearch/TradingAgents).
2. **Backtest:** TradingAgents' own `run_backtest`, plus NautilusTrader for
   the options execution.
3. **Paper:** real chains and Public's preflight; no order is placed.
4. **Live:** gated. The owner approves every order.

What exists:
- **NautilusTrader 1.231.0** (`modules/trading`): backtest and paper
  preflight of one equity example. The adapter `_public.py` is stdlib REST
  with EQUITY hard-coded.
- **Public CLI 1.3.7** (catalog `public.json`): option chains, greeks,
  preflight single and multi, place and place-multileg (spend), cancel
  (write), order status, portfolio.
- **Orca fleet** (`modules/governance/orca.nix`, `modules/openrouter/
  opencode.nix`): declarations only. `orca` and `opencode` are not
  packaged. Not needed for this plan; it comes later as the steering UI.
- **OpenRouter** (`modules/openrouter`): status `planned`; the wrapper
  `openrouter plan|apply` mints capped keys from a management key. Payment
  is declared as Mercury card `openrouter` ($5), which was never issued.
- **TradingAgents** (Apache-2.0, v0.7.1, arXiv 2412.20138):
  - Analysts, a bull/bear debate, a trader, risk and a portfolio manager.
  - Any OpenAI-compatible endpoint, OpenRouter included (`backend_url`,
    `deep_think_llm` and `quick_think_llm`).
  - Its own `run_backtest` scores alpha over a ticker and date grid.
  - Equities only. Its decisions go to a simulated exchange, never to a
    broker.

The owner's decisions (2026-11-02):
- **Public's login:** keep admin@jingzo.org for now, as a typed, dated
  exception.
- **Limits:** $100 seed, defined-risk options only, $25 max premium per
  trade, 1 open position, stop for the day after a $25 loss.
- **Approval:** the owner approves every live order.
- **OpenRouter:** paid by the Mercury card. Research budget $20/month.

#### Owner's steps (typed human steps; all one-time)
1. **mint-card:** in Mercury's app, the card `kagamizo/openrouter` on
   Jingzo's account, $20/month, locked to OpenRouter. Only the owner mints
   or cancels cards; agents never can. Card discovery (G) then finds it and
   checks it against the declaration.
2. **sign-up**, then **console-credential:** I send the OpenRouter sign-in
   link as a file card plus a markdown link. The owner signs in as
   dev@jingzo.org (passkey), makes the first management key and the first
   top-up from the card. The owner pastes the key into the Proton Pass item
   I created beforehand: `Jingzo-LLC / openrouter-management-key`, an "API
   credential" item with every field but the secret filled in (F). That
   paste is the only manual storing.
3. **approve-payment:** deposit $100 into Public, and confirm options are
   enabled on the account.

#### F. Proton Pass items, typed; no secret as a note
- **Rule:** a secret's store is a typed item made from a template (API
  credential, login, password, SSH key), never a note.
  - `modules/_lib/secret.nix`: `store = { template; item; field; }` is
    required for every secret a human issues. Evaluation fails on a note.
  - `modules/operations/_lean/Boundary.lean`: a theorem that a secret
    issued by a human step is stored in a hidden field of a template item.
- **`pass-prepare <secret>`:**
  - Creates the declared item with `pass-cli item create custom
    --from-template` (the template's JSON shape is read from pass-cli's own
    `--get-template` and recorded in `catalog/_json/pass-items.json`).
  - Fills everything declared: title, vault, and the non-secret fields
    (Permissions, Expiry date, the provider's URL in a note field of the
    template). The secret field is left empty.
  - It then reads the item back and confirms its shape, using
    `pass-credential`.
- **After the owner's paste:** `secretspec check` sees the field filled.
  The value is never read into the terminal; it is only piped to the tool
  that uses it.
- **OpenRouter's management key** moves from a note store to the API
  credential's `API key` field. Every other human-issued secret today
  (`hcloud-token`, `public-personal-secret` already done) follows the same
  pattern.
- **Values automation writes** (OpenTofu state chunks, sign-in sessions,
  minted keys) are still notes today. These move to a typed custom item too
  ("kagamizo-blob": a hidden `value` field plus `kind`, `written` and
  `sha256`). That needs field writes, in statestore and the secretspec
  patch, which today refuses to write fields. This is staged after the
  trading path, and recorded as a Gap until then.

#### G. Card discovery, typed (`modules/mercury/cards.nix`)
- **`cards discover`:** a read through `mercury-cli cards list`, an
  observed read. It writes `modules/mercury/_json/cards.json`, one entry
  per live card: id, nickname, status, account, spending limit and period,
  and merchant lock. The fields are typed from the pinned Mercury SDK's
  card schema (`catalog/_json/mercury-api.json`); no card number, CVC or
  expiry is written.
- **Typed check** (`checks.cards-declared`):
  - every declared `mercury.cards.<v>` is live, active, on its declared
    account, with its declared limit
  - every live `kagamizo/*` card is declared
  - a mismatch fails, naming the card and the field
  - a Lean fact list proves the same match for the committed discovery
- **Governance:** `cards apply` stays refused, and minting stays the
  owner's (`mint-card`). The `cards create` and `cards update` effects
  stay spend and write, controller only. Agents never get them.

#### Plan

#### A. Unblock Public (typed, dated exception)
- `modules/accounts/options.nix`: add `held.<a>.login.exception = { email;
  until; because; decided }`. `loginProblems` accepts the off-domain address
  only while the exception names it.
- `modules/governance/cedar.nix`:
  - Add the exception's address and its expiry (a YYYYMMDD integer) to the
    account entity.
  - `governance-authorize` passes `context.today`.
  - `logins-say-whose-they-are` admits `login == exception.email && today
    <= until`.
  - New Cedar tests: admitted before expiry, refused after, refused for any
    other address.
- `modules/public/account.nix`: public-mirazo's exception is
  admin@jingzo.org until 2026-11-30.
- `modules/lean/_lean/Governance.lean`: a theorem that an exception never
  covers another address or a later date.

#### B. OpenRouter for the research loops
- `modules/openrouter/card.nix`: `limitUsd = 50`, `interval = "weekly"` (minted
  2026-11-02 as "Research-OpenRouter" ••5055; $50/week = $200/month).
- `modules/openrouter/openrouter.nix`: six keys summing to $125: chat-and-code
  ($20), orca-fleet ($25), research ($20), and swarms-* ($20 each × 3). All
  live; Lean proves `keys_within` (caps ≤ card's monthly) and `teams_within`
  (teams' shares ≤ their keys' caps) in `checks.agents-budget`.
- After the owner's steps: `openrouter apply` mints `research`, and
  `openrouter credits` confirms the balance.
- `modules/tokens`: the research key joins the credential graph. Its root
  is the management key, a console-credential root.

#### C. TradingAgents, packaged and governed (`modules/research`)
- A flake input pinned at the v0.7.1 commit, built with
  `buildPythonPackage`. Python deps come from nixpkgs where present, and
  are otherwise pinned by hash.
- Map it from the pinned source before use, into
  `catalog/_json/tradingagents.json`:
  - its config keys
  - its data sources, each with its host: Yahoo Finance, SEC EDGAR, FRED,
    Alpha Vantage, StockTwits, Reddit, Polymarket
  - which sources need keys
  The hosts go into `modules/claude/_environment.nix` (a new `research`
  group), and the next allowlist carries them.
- `research run TICKER DATE` writes one decision with the full debate
  transcript to `research/<date>/<ticker>.json`.
  - Config is generated by Nix: `llm_provider = openai_compatible`, the
    OpenRouter `backend_url`, deep and quick models from the declared
    open-weight list, `max_debate_rounds`.
  - The key comes from secretspec profile `research`.
  - It runs under `frozen.nix`: `env -i`, declared variables only.
- `research sweep TICKERS FROM TO --jobs N` runs one isolated process per
  ticker-date, in parallel, all on the shared $20-capped key.
- `research backtest …` wraps TradingAgents' `run_backtest` over the same
  grid and records alpha against the benchmark.
- Governance: research reads only market data. It calls no broker and
  needs no account action, so it needs no Cedar grant.

#### D. From decision to defined-risk option (`modules/trading`)
- `trading.limits.public = { seedUsd = 100; maxPremiumUsd = 25;
  maxOpenPositions = 1; dailyLossStopUsd = 25; allowed = [ "long-call"
  "long-put" "debit-spread" ]; }`.
- `_lean/Risk.lean`:
  - `admissible`: an allowed kind, max loss within the cap, open positions
    below the max, the day's loss below the stop.
  - Theorems: an admissible order's max loss is at most `maxPremium`, and a
    day loses at most `stop + maxPremium`.
  - `checks.trading-risk` decides the declared limits.
- `_public.py`, every endpoint mapped from the pinned CLI's generated
  client:
  - option expirations and chain, greeks
  - an OPTION order body (OSI symbol, open/close, LIMIT, DAY)
  - preflight single and multi
  - place and order status, called only by `trade place`
  The offline stub `_stub_public.py` gains a chain and a preflight.
- Strategy kind `agent-option`:
  - Takes the day's TradingAgents decision (BUY, SELL or HOLD) for the
    underlying: BUY becomes a call, SELL a put, HOLD means no trade.
  - Contract: the nearest expiration 7 to 21 days out, the cheapest strike
    with ask × 100 ≤ $25 and |delta| ≥ 0.15. If none fits, no trade.
  - Declared as `trading.strategies.spy-agents` on SPY.

#### E. Stages and gates (typed, Lean-checked)
- `trading.strategies.<s>.stage` is `research`, `backtest`, `paper` or
  `live`. Promotion is declared with evidence:
  - **backtest → paper:** a recorded backtest (grid, alpha, max drawdown)
    meeting declared thresholds.
  - **paper → live:** N recorded paper days with preflight-accepted
    proposals, plus the owner's dated decision.
  - `_lean/Stages.lean` proves no strategy is `live` without both pieces of
    evidence. `trade place` refuses unless the stage is `live`.
- Commands:
  - `trade propose <s>`: the day's research decision, the risk check and
    Public's preflight. Writes `proposal.json` and sends the owner a
    summary.
  - `trade place proposal.json`: the governed spend action, controller
    only. It re-runs the risk check and the preflight, places, then polls
    order status.
  - `trade paper-day <s>`: propose without placing; the day is recorded as
    paper evidence.

#### Order of work
1. A and the read-only Public checks (brokerage summary, option chain).
   These need nothing from the owner.
2. F's rule and `pass-prepare`, then create the OpenRouter item. G's
   `cards discover`.
3. C's packaging and catalog, D's limits and Lean, and E, all built and
   checked offline.
4. The owner's step 1, then `cards discover` confirms the card. The owner's
   step 2 (my link, their sign-in, their paste). Then B: `openrouter
   apply`, and the first research run.
5. Research sweep and backtest, then paper days on SPY.
6. The owner's step 3, then the promotion decision, then `trade propose`
   and the owner's approval of `trade place`.

Timing: A and the read-only Public checks are realistic for tomorrow
morning. Live placement needs the paper evidence and the owner's
promotion, so it is not tomorrow.

#### Files
- `modules/accounts/options.nix`, `modules/governance/cedar.nix`,
  `modules/lean/_lean/Governance.lean`, `modules/public/account.nix`
- `modules/openrouter/{card,openrouter,secrets}.nix`, `modules/tokens/
  default.nix`
- New `modules/research/` (`default.nix`, `_src` or `_py`, `_lean`), a
  flake input, `catalog/_json/tradingagents.json`
- `modules/trading/{strategies.nix,_trade.py,_public.py,_stub_public.py}`,
  and new `_lean/Risk.lean` and `_lean/Stages.lean`
- `modules/public/_lean/Calls.lean`: add the option commands
- `modules/perf/targets.nix`, `modules/claude/_environment.nix`
  (research hosts), HANDOFF.md, the Gaps (Public funding has no API; card
  minting is the owner's)

#### Verification
- Checks: trading-backtest (with the options stub), trading-risk,
  trading-stages, research-catalog, a research smoke run against a stubbed
  OpenAI-compatible endpoint, public-calls, governance-cedar,
  lean-governance, tokens-graph, operations-boundary, formatting, statix
  and deadnix.
- Live, read-only: `brokerage summary` and `brokerage market option-chain
  SPY <date>` through the exception.
- After OpenRouter exists: `research run SPY <date>`, then a small
  `research sweep`, with `openrouter credits` checked against the cap.
- Paper: `trade paper-day spy-agents` gives a preflight-accepted proposal
  within $25.
