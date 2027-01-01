# Changelog

All notable changes to the Bundu vocabulary and this repository. Term URIs
are a permanent contract: a release may add terms, refine a pending term's
definition or promote it to stable, and never removes a term or changes a
stable term's meaning.

From 2026-10-04 releases follow the org versioning policy
([nyuchi/.github#80](https://github.com/nyuchi/.github/issues/80)): a release
to `main` is the next minor above the highest tag (so the next is 0.2.0),
and a major is only released by hand. Work is trunk-based on `main`.
Versions released before then are not renumbered.

## Unreleased

### The ecosystem record: four status labels, and every product listed (#106)

- Statuses are now **Production**, **Beta**, **Research preview** and **In planning**, and
  `ecosystem.yaml` says what each one means. They replace live, in development, planned and proposed. The
  platform tokens are "Proposed": a proposed future project.
- CampusPass is now Nyuchi Pass (its id stays `campuspass`). "Nhimbe" as an app is Mukoko Events; the Shona
  word keeps its own meaning. Masasa is in planning, not beta.
- The Foundation governs and controls the ecosystem's intellectual property. It is not registered yet, so the
  record no longer says it holds it.
- Thirty-five products that had a public label but no record now have one.

### The custom-formats check knows Bundu's own names (#218)

- A `bundu:` name that vocab.bundu.org doesn't publish is now reported, as a schema.org name that doesn't
  exist already was. The names are read from `src/terms.rs`. What was there before still stops nothing.

### Five terms Schema.org has no word for (#219)

- **`Mantis`**, a comic series by African creators, and **`Manga`**, one in the Japanese tradition. Both
  extend `schema:ComicSeries`.
- **`ReligiousEvent`**, **`CommunityWork`** and **`ProposeAction`**: gathering to worship, working together
  unpaid, and putting a proposal to a community. `Nhimbe` is one kind of `CommunityWork`.
- All five are pending, so their wording may still be refined. Their URIs are permanent.

### Nine standards already in use, proposed for the register

- `openid_identity_assurance`, `rfc_8414`, `rfc_7591`, `rfc_9964`, `web_push`, `webfinger`,
  `rfc_9457`, `w3c_trace_context` and `ratelimit_headers`. The platform's code already follows
  them, except `openid_identity_assurance`, which is what a finished identity check should be
  written in. All nine are `proposed`: adopting them is the owner's decision.

### A standard for support tickets

- **Adopted:** TM Forum's Trouble Ticket Management API 5.0.1 (`tmf621`), for what somebody asks for help with
  (owner decision 2026-12-28, nyuchi/data-infra#234).

### A check for custom formats (#213)

- `register/tools/custom_formats.py` and the action `.github/actions/custom-formats` flag a new
  field or record, in a LinkML model or an OpenAPI 3.1 contract, that names no standard and gives
  no reason. They compare with the base branch, so what was there before stops nothing, and they
  only report unless told to block. nyuchi/data-infra blocks, and the two APIs only report (owner decision
  2026-12-28). How to settle a finding: `docs/custom-formats.md`.
- `register/vocabularies.yaml` says which registered standard a term's address belongs to, and
  `register/terms/` holds the names of Schema.org 30.1, DPV 2.3, Activity Streams 2.0 and Dublin Core,
  built from each one's own published file by `register/tools/terms.py`.

### Post-quantum baseline

- Adopt `post_quantum_cryptography` and require evidence for SiafuDB writes,
  replication, identity and recovery. Reject classical-only fallback.

### Standards for consent (#211)

- **Four standards adopted** (owner decision 2026-12-27): ISO/IEC TS 27560 (`iso_iec_ts_27560`),
  the consent record and receipt; the W3C Data Privacy Vocabulary 2.3 (`w3c_dpv`), its names and values; DCMI
  Metadata Terms (`dcmi_terms`), which both use; and OpenID's Authorization API 1.0 (`openid_authzen`), for one
  service asking another whether something may be done. The platform's consent records and API move to them
  (nyuchi/nyuchi-servers-api#403).

### Standards and vocabulary on Vercel containers

- `vercel.json` and `Dockerfile.vercel` deploy both sites to Vercel as two container services of
  one project, picked by host: a host with `vocab` in it goes to the vocabulary, any other to
  standards. Coolify was not stable enough for production (owner, 2026-12-23). The root
  `Dockerfile` stays for Coolify until the Vercel sites have proven themselves.

### The Bundu Order (adopted, #199)

- **The Bundu Order is written as a standard** (register `bundu_order`, 5.1.0, adopted by
  the owner on 2026-12-22). The rule of number holds the seven numbers and their domains, the sealed
  sets, and the sets that grow: mini-apps (17 is the founding set) and products. The rule of measure,
  until now only inside the Bundu floor, covers every length on a screen: spacing, controls, type, corners, page margins and widths, shadows and borders. `order.json` holds
  the rules, the corner set (5, 7, 12, 14, 17 and a pill), the page margins (17, 28, 35, 42), the
  control heights as drawn (42, 45, 49 and 56 on touch; 28, 33, 36 and 42 with a mouse) and the
  1px hairline exception.
- **Bundu floor 1.1.1** refers to the Order for its number rule instead of holding a copy. No value
  changed. In `floor.json`, `numberRule.allowed`, `direction` and `exceptions` give way to a link to
  `order.json`.
- `openapi.json` describes the three new routes. A test holds the Order's own sets, its rounding
  table and every length in the floor to the rule as `order.json` states it.

### Standards and vocabulary on Mzizi's Rust docs shell

- standards.bundu.org and vocab.bundu.org are framed in Mzizi's docs shell
  (`mzizi-roots` `docs_shell`, mzizi-dev/mzizi-registry PR 803), the Rust
  sibling of the Starlight shell Bundu docs uses: the vertical mineral
  strip, a header with the Bundu mark and the family links (Docs,
  Standards, Vocabulary, Living lab), a sidebar of the site's own pages
  (a menu button on phones), and a footer with link columns, the shared
  Ecosystem column and the keyboard help. Copper accent. Issue #193.
- Dioxus is gone from the repository: `bundu-site` and the standards pages
  are Mzizi Roots element trees, rendered with no UI framework.
- `mzizi-roots` 0.14.0 from crates.io, which carries the spacing fix
  (mzizi-registry #806) and the Bundu Order sizes; `site/tools/vendor-tokens.sh`
  now vendors `docs-shell.css` with the tokens from that release's commit.
- The Copy button is a pill.
- The page audit knows the shell (`data-slot` skip link, header and brand)
  and checks heading order inside `main`; the stylesheet audit checks the
  shell's links and controls are full hit regions.

### Agriculture domain (proposed)

- A new `agriculture` register domain, with AGROVOC proposed as its
  vocabulary and five companion standards proposed beside it: SKOS (the
  mapping links), IPC (food-insecurity phases), GEOGLAM crop calendars,
  FAOSTAT code lists and FAO-56. Current consumers: Shamwari farmer insights
  and weather. All six are `proposed`; adoption is the owner's.
- `register/mappings/agrovoc-mapping.csv`: 65 Bundu agriculture terms mapped
  to AGROVOC concept URIs with SKOS match types (46 exact, 5 close, 8 broad,
  6 none), each looked up at agrovoc.fao.org on 2026-12-11.
- Four pending vocabulary terms in a new Agriculture subject area for what
  AGROVOC lacks: LeafWetness, LeanSeason, Nhimbe and Dekad.

### Agriculture standards adopted

- The owner adopted the agriculture domain's six standards on 2026-12-11
  (#190): AGROVOC, SKOS, IPC, GEOGLAM crop calendars, FAOSTAT code lists and
  FAO-56 move from `proposed` to `adopted`, and their seed documents are now
  active. Each entry's current version was read at source that day: AGROVOC
  releases monthly, IPC Technical Manual 3.1, FAOSTAT on CPC Ver. 2.1 with the
  older item codes kept for mapping, and FAO-56's 1998 edition until the
  announced second edition is read.

### Cell architecture transition

- Record owner-directed retirement of pod terminology and Cell lifecycle migration (#183).

### Dependencies

- **`mzizi-ui` 0.7 to 0.8 and the status badge.** `Badge` and `BadgeVariant` left `mzizi-ui` for
  `mzizi-roots` (unstyled, Dioxus-free). The standards site now depends on `mzizi-roots` 0.12 (core only,
  no default features) and renders the badge through `badge::render`; the "Status: " prefix for a
  screen reader and the Markdown view's `data-md` are kept. Page titles and the keyboard help are
  unchanged.

### Operations

- **A real container health check.** Each binary has a `healthcheck` subcommand (`/server
  healthcheck`): a local `GET /healthz` on the loopback at the listen port, a 3 second timeout, exit
  0 only on a 200. The Dockerfile's `HEALTHCHECK` runs it in exec form, because the distroless image
  has no shell and no curl. The code is `bundu_site::ops`, shared by both sites, std only.
- **`/bin/sh` and `wget` for Coolify's health check.** An enabled Coolify check replaces the
  Dockerfile's `HEALTHCHECK` and runs as `CMD-SHELL curl ... || wget ...`, so the image carries a
  static busybox as `/bin/sh` and `/bin/wget` and nothing else (no curl, no package manager).
  Coolify checks `GET /healthz` on port 8080. The Dockerfile `HEALTHCHECK` stays for plain Docker.
- **One JSON line per request** on standard output: `method`, `path` (never the query string),
  `status`, `duration_ms`. No address, user agent or headers. Paths are cut at 200 characters.
- **`/favicon.ico` on both sites** (the official copper mark, 16 and 32 px in one icon, cut from the
  existing PNGs) and **`/robots.txt` on vocab.bundu.org** (allow all; there is no sitemap to name).
  standards.bundu.org already served `/robots.txt`. CI starts each image and checks all of this.

### Design tokens

- **Every site style value comes from a Mzizi token** (#157). `site/styles/page.css` holds no
  literal colour, size, space, radius, type step, line height, weight or hit region: they are
  `var(--token)`s from `site/tokens/tokens.css`, the Mzizi tokens vendored from mzizi-registry at
  a pinned commit (`site/tools/vendor-tokens.sh`, `--check` in CI). `build.rs` bundles page CSS and
  the tokens with the `lightningcss` crate (`=1.0.0-alpha.72`, `default-features = false`, no `bundler` feature because it pulls `rkyv` 0.7, RUSTSEC-2026-0235; `build.rs` inlines the `@import` itself; the version, features and
  browser targets of mzizi-registry's `mzizi-css`), prunes unused tokens and minifies; the served
  `/styles/site.css` carries an `ETag`. The hand-typed colours (including the dark `--muted`
  `#d6d2c8`) are gone, so the pages take the Mzizi neutrals: a cooler ground and greyer text than
  before, and the register's cobalt focus ring.
- **The CSS audit reads the parsed stylesheet, not regexes.** `css_audit` (feature `audit`) walks
  the `lightningcss` rules: a literal in page CSS fails, and the resolved tokens are held to the
  floor for both themes and both pointer tiers (thresholds from `mzizi-tokens` where it has them).
  The values Mzizi had no token for (border and ring widths, the measure, the eyebrow tracking,
  the off-screen offset) were added upstream (mzizi-registry#747) and are in the pinned token file.

### Changed

- **standards.bundu.org is a plain container, and Cloudflare is gone from the repository.**
  `workers/standards-api` is now a small native Rust server (axum on tokio, no JavaScript
  runtime) instead of a `workers-rs` Worker. The pages, the file endpoint, the OpenAPI
  document and their tests are the same code; what is new is the listener
  (`LISTEN_ADDR`, default `0.0.0.0:8080`), a rustls HTTPS client with timeouts for the
  reads of GitHub, an in-process cache in place of the edge cache, and `src/assets.rs`, which
  serves `public/` and applies its `_headers` rules. Responses were compared with the live site
  for `/`, `/register/`, `/register/index.json`, `/healthz`, `/openapi.json`, a 404 and a 405:
  the bodies are identical (the live pages carry an extra script that Cloudflare injects), and so
  are the headers except the content security policy and the pages' `cache-control`, below.
  - The content security policy no longer carries a per-request nonce and `connect-src 'self'`.
    They existed only for Cloudflare's bot detection script. It is now the policy of
    `public/_headers`, and a test holds the two equal. Pages are `public, max-age=300`
    (they were `private`, because of the nonce).
  - `/register/latest` names itself by `PUBLIC_ORIGIN` (default `https://standards.bundu.org`)
    instead of the request's host.
- **One `Dockerfile` builds both sites** (owner, 2026-11-22): `BIN=standards` (default) or
  `BIN=vocab`; multi-stage, `--locked`, one dependency-cache layer pattern, distroless
  `cc-debian12:nonroot`, port 8080, no `HEALTHCHECK` (check `/healthz` from outside). The vocab
  crate and `workers/standards-api` are now one Cargo workspace with one `Cargo.lock`, and the
  old vocab `Dockerfile` is replaced by this one. **The vocab liveness path is renamed `/health`
  to `/healthz`** and answers `{"status":"ok"}` like the standards server (Fly, which used
  `/health`, is removed). `.dockerignore` keeps `register/` and `standards/` in
  the context, which the build reads. CI builds the image and asks it `/healthz`, `/`,
  `/register/index.json`, a 404 and a 405.
- `public/` (favicons, `robots.txt`, `copy.js`, `ecosystem.jsonld`, `_headers`) and `site.css` moved
  from `workers/standards` into `workers/standards-api` (`public/`, `styles/site.css`).
  `tools/ecosystem.ts` now writes `ecosystem.jsonld` there.
- CI: the "Standards endpoint" job (Deno, Astro) and "Standards API (Rust Worker)" are removed.
  "Test & Build" is now one matrix over both sites ("Test & Build (vocab)" and "(standards)"):
  fmt, clippy `-D warnings`, tests, release build, then the Docker image built with `BIN` and
  asked `/healthz`. The Rust and cache actions are pinned to commit SHAs. Dependabot
  drops npm and watches `workers/standards-api`.

- **docs: the site is the Rust Worker.** `docs/where-things-live.md` said the Astro
  Worker in `workers/standards/` serves standards.bundu.org. Since 2026-11-17 the
  Rust Worker in `workers/standards-api/` serves it, and the Astro Worker is
  retired as the site. The Bundu floor (1.1.0) supersedes the 48px touch target
  that the WCAG entry in the register quotes from A§8.1, as its notes already say.

- **Bundu floor 1.1.0**: the owner confirmed two derived gaps (2026-11-19).
  Label to field is 7px (dense 5px), and the gap between list items is 14px
  (dense 7px), the card gap. Both are in `floor.json` and the page.
- **standards.bundu.org is the only place each standard's text is published**
  (owner, 2026-11-19). Three pages that answered 404 now render from
  `standards/<slug>/`:
  - `/ai-guardrails/`: BAGS 1.0.0, with every rule, its intent, explanation and
    published guidance, the enforcement layers, the commitments and the
    changelog, as bundu.org showed them. `bags-1.0.0.json` is served beside it
    at a URL that never changes. The register's `bags` entry now points here,
    and bundu.org's copy is retired.
  - `/harness-checklist/`: the harness conformance checklist, with a register
    entry of its own (`harness_checklist`, proposed).
  - `/bundu-floor/`: the new standard below.
- **The Bundu floor is a published standard** (register `bundu_floor`, adopted
  at 1.0.0; the owner's canonical values of 2026-11-19). Every length is a
  multiple of 3, a multiple of 7, or a prime, at or above the WCAG, Apple or
  Material value. Hit areas are 45px on touch and 24px with a fine pointer
  (they were 49 and 28); control heights 33 and 41 (were 32 and 40); and each
  layer (pills, chips, controls, cards, containers, page) has a default and a
  dense spacing floor. `floor.json` holds the values, and a test holds each one
  to the number rule. The engineering constraint `bundu-floor` links to it.
- **Hit areas follow the floor everywhere in this repository.** The register's
  WCAG entry no longer says "48px minimum touch targets"; standards.bundu.org
  and vocab.bundu.org use 45px and 24px hit regions, and standards.bundu.org's
  control padding and gaps take the floor's 17px and 9px.
- `openapi.json` describes the eight new routes, with schemas for the BAGS
  and floor data.

- **The AAIF software is adopted into the build** (owner, 2026-11-17): Agent
  Router (Shamwari's model routing), agentgateway (MCP and A2A) and goose (a
  client). They are implementations, so the harness checklist records them and
  the register does not. Shamwari's placement is in shamwari-ai/shamwari#325.

- **OpenSandbox adopted** (owner, 2026-11-17: "Yes to open sandbox"). Its
  Lifecycle API is pre-v1, so a harness pins the OpenAPI files. Every row of
  the harness conformance checklist now names an adopted standard.
- **The nine Bundu Conversation Interchange vocabulary terms are stable**
  (owner, 2026-11-17). BCI 0.1.0 is adopted and published on
  standards.bundu.org, which is the vocabulary's bar for a stable term. 48
  terms: 47 stable, 1 testing (`notificationPreference`).
- **OpenEnv adopted** (register id `openenv`; owner, 2026-11-17: "Those 4 we
  should immediately adopt"): Hugging Face's environments for training
  agents, an AAIF project since 2026-10-22, BSD-3-Clause. Its environment spec
  (RFC 002) is still In Review, so a trainer pins the release. The harness
  checklist now accounts for all ten AAIF projects, and notes goose,
  agentgateway and Agent Router as implementations rather than standards.

- **Adopted, by the owner's decision of 2026-11-15** ("We should be adopting all standards
  immediately before people start using our app"): BCI and ACP. The third proposed standard, the
  weather colour scales, was adopted at 1.0.0 in #85 (below), so with this every standard proposed
  by 2026-11-15 is adopted. Bundu Cell, proposed on 2026-11-17 (#109), stays proposed: its scope
  awaits the owner's approval.
  - BCI 0.1.0, with open questions 8 and 9 resolved in the text. Every reference resolves inside the
    stream, and the `Header` names no omitted records. A reader refuses a valid stream only for a
    limit it states in advance, and reports what it cannot keep. Questions 10 to 13 became a
    non-normative "Guidance for readers" section. No schema change beyond dropping "(draft)" from its
    title. Open questions 1 to 7 (name and home, vocabulary terms, binary archives, branches, the
    harness profile) remain open.
  - The Agent Client Protocol (ACP), protocol version 1. This reverses the 2026-11-11 instruction to
    wait for a foundation host; it still has none, and the register says so.
  - The harness conformance checklist is not a standard and has no register entry, so it is
    unchanged.
- BCI (`standards/conversation-interchange/`): the "First implementation" section now says what is
  built, and that it is not merged or deployed. That is export and import over the Servers API
  (nyuchi/nyuchi-servers-api#50). Six findings from building it are added as open questions 8 to 13:
  the `Header` has no member for omitted records, a reader with stated limits, record order, items a
  reader cannot hold, importing twice and someone else's ids, and `Header.owner` as informative only.
  No schema change; the register entry notes the implementation.
- Dependencies, all ten open Dependabot updates (#73 to #82) in one change:
  axum 0.7.9 to 0.8.9, tower-http 0.6 to 0.7.1, serde_json 1.0.154,
  `@astrojs/cloudflare` 14.4.6, wrangler 4.158.0, `actions/checkout` 7,
  `actions/github-script` 9, `actions/setup-python` 7.1.0, and the org's
  `reusable-staging-release.yml` and `next-version` at v0.11.1 (same inputs
  and outputs as 0.2.0). axum 0.8 writes path parameters as `{term}`; the old
  `/:term` route panicked when the server started, which the unit tests did
  not catch. The router is now built by a function, and a test drives every
  route through it.
- standards.bundu.org is served by the Rust Worker (`workers/standards-api`,
  Dioxus and Mzizi Roots). The custom domain moved from `bundu-standards`
  (Astro) to `bundu-standards-api` on 2026-11-17. The route now sits only in
  the Rust Worker's `wrangler.toml`; the Astro Worker's config no longer
  declares it, so deploying the Astro Worker cannot take the domain back.
- Weather colour scales 1.0.0, adopted. Every claim marked inferred in 0.1.0
  was checked at source on 2026-11-15:
  - UV colours now use WHO's own RGB from its UV index clipart notes (2002):
    `#289500`, `#F7E400`, `#F85900`, `#D8001D`, `#6B49C8`. WHO calls the
    Pantone codes an approximate guide only. With these colours the UV scale
    clears delta E 10 between neighbours under all three colour-vision
    simulations; the old values fell to 9.9 under protanopia.
  - ColorBrewer is Apache-2.0; the attribution is in the README, and every
    ramp colour matches ColorBrewer's own `colorbrewer.js`.
  - Rainfall limits match WMO-No. 8, Part I, Chapter 14, Annex, and the okta
    classes match WMO-No. 306, FM 15 METAR, regulation 15.9.1.1. Okta 9 (sky
    obscured) takes no band.
- Register: `weather_colour_scales` is adopted at 1.0.0, and the
  `who_global_solar_uvi` notes name WHO's RGB source.

### CI

- Main releases take their version from the tags, not `Cargo.toml` (#131).
  The Release workflow read the root `Cargo.toml` version, which is the
  `bundu-vocab` crate's own (0.7.0 on `main`, 0.2.0 on `staging`); the staging
  patch tags had passed it, so every release to `main` failed the org's
  version check ("Version 0.7.0 is not allowed after 0.22.1 on main: the
  policy allows 0.23.0"), and the org's `auto-release.yml` tagged the release
  instead. The workflow now computes the next minor above the highest tag with
  the org's `next-version` action, skips a commit that is already tagged, and
  takes its notes from the version's section here or from `## Unreleased`. It
  is renamed `main-release.yml`, the name `auto-release.yml` looks for, so a
  release is tagged once, here.
- A merge is blocked while anything is red or orange (owner, 2026-11-17).
  A new check, "All checks green", waits until every other check on the commit
  has finished, then passes only if each passed or was skipped; failed,
  cancelled, timed out, neutral, action required and pending all block. It
  runs on pull requests and in the merge queue, and CI now runs in the merge
  queue too (`merge_group`), so the commit that merges is the commit that was
  tested. Making this one check required on `staging` and `main` is a setting
  only an admin can change.
- CI moves from Node and inline Python to Deno, the first repository in the owner's
  Deno-CI pilot (2026-11-16). The standards endpoint job installs, tests and builds
  `workers/standards` with Deno (`deno install`, `deno task test`, `deno task build`); its
  25 tests run unchanged on Deno's `node:test` support. The vocabulary contract check is
  one script, `tools/contract.ts`, in place of the inline Python and curl. It checks the
  same things: every term as JSON-LD and HTML, JSON-LD by default, and 404 for an unknown
  term. `package-lock.json` stays, because Cloudflare Workers Builds deploys the site from it.
  The register tools are still Python for now.

### Added

- **standards.bundu.org can be read as text: `/llms.txt` and `/llms-full.txt`** (#160). Assistants that
  read our sites live at question time (Shamwari among them) read a site's `/llms-full.txt`; both
  answered 404 before. `/llms-full.txt` is every page (the home page, the register's two tabs,
  the accessibility statement, our six standards and the register entry of every standard) in the
  layout docs.bundu.org serves: `# Title`, a blank line, `Source: <the page's absolute URL>`, the
  page's description, then its body as Markdown with its headings. A page's body is what its
  "Copy this page as Markdown" control gives (the rules of `copy.js`, ported to Rust in
  `workers/standards-api/src/llms.rs`); our own standards are their README as written, with
  relative links made absolute. `/llms.txt` is the index (register `llms_txt`, adopted): the
  site's name, a one-line description and a `- [Title](url): description` line for every page.
  Both are built once from the rendered pages, served as `text/plain; charset=utf-8` and open to
  any origin, and are in `openapi.json`; a test holds `/llms-full.txt` to every page the OpenAPI
  crawl finds.

- **standards.bundu.org publishes an OpenAPI description** at `/openapi.json`
  and `/.well-known/openapi.json` (OpenAPI 3.0.3, for Cloudflare API Shield
  schema validation), linked from every page's `<head>` as `service-desc`. It
  is `workers/standards-api/openapi.json`; `cargo test` fails when a route the
  Worker serves is missing from it, or a path in it is not served.

- **Nine vocabulary terms for the Bundu Conversation Interchange** (pending,
  published as `testing`), under a new subject area, "Conversations and
  assistants": the classes `Project` (extends `schema:CreativeWork`, since
  `schema:Project` is an Organization), `Artifact` (`schema:CreativeWork`;
  its definition maps it to the A2A Artifact rather than renaming it) and
  `MemoryEntry` (`schema:Statement`), and the properties `scope`
  (`personal` · `community` · `platform`), `pinned`, `instructions`,
  `skill`, `provenance` and `consent` (`stated` · `confirmed`). They are
  exactly the `bundu:` terms BCI's `context.jsonld` names, and a test fails
  if the two drift apart or the value sets stop matching `bci.schema.json`.
  48 terms (38 stable, 10 testing). This answers BCI open question 2.
- **OpenSandbox, proposed** (register id `opensandbox`): the sandbox lifecycle
  and execution APIs of an Agentic AI Foundation project (Apache-2.0;
  Lifecycle API 0.1.0, pre-v1; Execd API 1.0.0), read at source 2026-11-17.
  Adoption is the owner's decision.
- **The harness conformance checklist is complete** (`standards/harness-checklist/`).
  Section 1 names each row's register entry and status. Section 3's gaps were
  checked at source on 2026-11-17:
  - context policy and permission grants are partly covered (Open Responses
    truncation and compaction; MCP's human-in-the-loop rules; A2A
    `TASK_STATE_AUTH_REQUIRED`);
  - tool-call dialects remain a gap across DeepSeek, Qwen, GLM, Codex CLI,
    Gemini CLI, OpenHands and goose;
  - the session log stays decided (ATIF).
    It is still a checklist, not a standard, and is not published.

- The ecosystem record lists the platform tokens (MIT, MXT, NST, NHC) as a `proposed` term:
  a future build-out, not in development, none issued (owner, 2026-11-17). `proposed` is a
  new status for terms; products cannot carry it. The sites read the same status.

- Bundu Cell (`.cell`) 0.1.0 draft (`standards/cell/`, register id `cell`,
  proposed): the personal data store format. A cell is JSON-LD with schema.org types
  and a CommonMark `text` that may name facts only as `{{field}}`, stored as the
  same bytes in a file or a database row keyed by `@id`, with a JCS hash, a Data
  Integrity proof and a version chain (#107).
- The ecosystem record (#106, part of #105): `ecosystem/ecosystem.yaml` is now the one place
  the Bundu ecosystem's identity, four pillars, shared foundations, terms and products are
  written down. `tools/ecosystem.ts` checks it and generates `ecosystem/ECOSYSTEM.md` and the
  schema.org JSON-LD served at `standards.bundu.org/ecosystem.jsonld`; CI fails when they are
  stale or when a banned term, a dangling reference, a fifth pillar or a missing engineering
  constraint appears. The Ubuntu doctrine and the seven constraints stay in Mzizi and are
  referenced by id.

- standards.bundu.org publishes our own standards. `/weather-colour-scales/`
  and `/conversation-interchange/` were linked from the register but answered
  404; each now serves its README as a page, with its status, a link to its
  register entry and the copy control (JSON copies the standard's data file),
  and its files beside it (`scales.json`, `results.md`, `bci.schema.json`,
  `context.jsonld`, `examples/minimal.ndjson`) with their own content types,
  open to any origin. The README is rendered when the Worker is built, so no
  Markdown parser ships to it. Scripts and tests in a standard's folder are
  not published. A register entry whose URL is a page on this site with no
  `standards/<slug>/README.md` behind it now fails the build, so the register
  cannot link to a missing page again.
- Both sites: every page has "Copy this page as" at the top, which copies the
  page as Markdown or, where the page has data, as JSON (JSON-LD on
  vocab.bundu.org). Markdown replaces HTML as the copyable text form. One
  script, `copy.js`, serves both sites; a test keeps its two copies identical.
  The control stays hidden without JavaScript, so it never shows a dead button,
  and a screen reader announces the result. The standards site's content
  security policy now allows `script-src 'self'` for it (no inline or
  third-party script).
- standards.bundu.org: the register has two tabs, Adopted and Proposed, as two
  pages (`/register/` and `/register/proposed/`) with the current one marked
  `aria-current="page"`. A standard's page links back to its own tab.
- The file endpoint of standards.bundu.org in Rust: `workers/standards-api`, a `workers-rs`
  Worker with the same routes, problems, headers and edge cache as `src/lib/files.js`. Its 12
  tests are the JS test cases, run natively, and CI builds it for wasm32. The Astro pages
  hand requests to it through a `STANDARDS_API` service binding, and fall back to the JS when
  the binding is absent, so nothing changes until the Worker is deployed and bound
  (`workers/standards-api/README.md`; #87).
- The pages of standards.bundu.org in Rust, in the same Worker: the home page, the register,
  each standard's page, the accessibility statement and `/register/index.json`, rendered on
  the server with Dioxus and Mzizi Roots (`mzizi-ui`'s `Badge` for each status). `build.rs`
  reads and checks `register/register.yaml` at build time. All 108 pages match the Astro
  build in elements, attributes and text, and the JSON matches byte for byte. Nothing changes
  until the custom domain moves to `bundu-standards-api`; the steps are in the README.

### Fixed

- Updated serde_json from 1.0.154 to 1.0.157. `cargo audit` flagged 1.0.154
  for RUSTSEC-2026-0659 (invalid UTF-8 in a `bool` map-key error),
  RUSTSEC-2026-0649 (`RawValue` from a map skipped JSON validation) and
  RUSTSEC-2026-0650 (stack overflow parsing nested `Value`). The audit is
  clean of those three advisories after the bump.
- **The Worker's tests draw a fresh CSP nonce** instead of the fixed
  `0123…cdef` value, which CodeQL reported as a hard-coded cryptographic value
  (`rust/hard-coded-cryptographic-value`, critical) on the OpenAPI drift tests
  and blocked the release. One test helper, `site::test_nonce`, now supplies a
  random 128-bit nonce to both test modules. The deployed Worker was not
  affected: it already draws every nonce from `crypto.getRandomValues`.

- **A broken link on /cell/**: the register entry linked
  `../../register/register.yaml`, which is a repository path and a 404 on the
  site. It now links the entry's page.

- standards.bundu.org's content security policy allows `connect-src 'self'`.
  With the nonce live, Cloudflare's bot detection ran but its report to
  `/cdn-cgi/challenge-platform/` on the same origin was blocked, because the
  policy allowed no connections at all. It may now connect to this origin and
  nowhere else.
- standards.bundu.org's content security policy now carries a fresh nonce on
  every page (128 bits from the Worker's cryptographic random source). Cloudflare
  reads it and stamps it on the inline script its bot detection injects, so Bot
  Fight Mode can run without being blocked by the policy, and without allowing
  inline scripts. Pages are sent `private` so no shared cache reuses a nonce.
- Two contradictions in published text. The register's `schema_org`
  commitment said 30.1 was released on 2026-10-02; schema.org's release notes
  give 2026-09-16, which its `current` field already said. The
  `enforcementLayer` term said its values "are fixed by" the Guardrails
  Standard, while its rationale said they are left open until the standard
  publishes them. It now says the standard sets the values and the vocabulary
  lists them once they are published. The meaning of the term is unchanged.
- standards.bundu.org: missing spaces in "103 adopted,2 proposed" and in the
  footer's "statement orreport a barrier", and between each standard's link and
  its status, which some screen readers ran together.
- vocab.bundu.org: a term's name and its type ran together ("Familyclass") for
  screen readers; backticks in definitions show as code instead of literally;
  long term names and URIs no longer push term pages off a 320px screen; the
  example request block takes the keyboard focus.
- Register text: long fields (38 of them) are split into paragraphs, and
  backticks in any field render as code. 17 wording fixes from a proofreading
  pass: missing full stops, subject-verb agreement ("The latest versions of the
  three series are"), stray capitals, "translation keys", the OGC API names
  written one way, and the Bundu AI Guardrails Standard's name on the
  `enforcementLayer` term.
- The home page reads "103 adopted, 2 proposed" in the Rust build, where Astro dropped the
  space after the comma.
- Cloudflare Workers Builds deploys standards.bundu.org again. Its build command runs the
  `test` script, which #88 had pointed at Deno; the build image has no Deno, so every build
  since failed and the live site stayed on the deploy from before #88. The `test` script runs
  the 25 tests on Node again, and CI runs them on Deno through `test:deno`.

### Shared UI and accessibility

- **One look for both sites: `site/` (`bundu-site`).** standards.bundu.org and vocab.bundu.org
  render in the same Mzizi-style shell (skip link, header, labelled nav, copy control, footer)
  and serve the same `/styles/site.css`; vocab no longer has its own inline CSS. vocab also now
  sends the same security headers and CSP as standards.
- **Accessibility tests ported from JavaScript to Rust, for both sites.** `bundu-site` has
  `audit` (markup) and `css_audit` (stylesheet, with APCA-W3 Lc computed from the CSS tokens and
  WCAG 7:1 as well, hit regions, spacing floors, focus, reduced motion), run over every page of
  each site in `cargo test`. They found two real defects, fixed: Markdown tables in the
  standards' pages had `th` without `scope`, and dark-theme `--muted` was only APCA Lc 56
  (now `#d6d2c8`, Lc 77).

- **No repeated words in titles and headings.** A page's title is `<page> — <site>` (the site
  name alone on the home page), with no word in both halves; the `h1` does not repeat the
  site name; a heading does not restate its parent. vocab's index was "The Bundu vocabulary
  — Bundu vocabulary" and is now "Bundu vocabulary"; vocab's "vocab.bundu.org /" crumb above each
  heading is gone (the header already names the site); standards' titles use "—" like vocab's,
  and the proposed register is "Proposed register — Bundu standards". The rule is checked on
  every page of both sites by `bundu-site`'s audit (the org name "Bundu", which starts every
  site name, is not counted as a repeat).

### Removed

- Every reference to a `staging` branch: `staging-version.yml` (it only tagged merges into
  `staging`), the `staging` target in Dependabot, CI and the docs. Work is trunk-based on `main`
  and every merge to `main` is a minor release. vocab's register entry now says it is served
  from a Docker build on self-hosted Coolify, not Fly (register and seed regenerated).
- The retired Astro site `workers/standards` (its `wrangler.jsonc`, `package.json`, lockfile and
  JavaScript tests), `workers/standards-api/wrangler.toml`, the `worker` dependency and the
  wasm32 build. Its accessibility checks on the CSS colour pairs, focus styles and hit regions
  were JavaScript and are not ported yet.
- Fly.io deployment wiring: `fly.toml` and `.github/workflows/fly-deploy.yml`. The vocab server
  and its tests stay; it deploys to Coolify too (cutover of vocab.bundu.org from Fly pending).

## 0.7.0 - 2026-11-15

### Changed

- Weather colour scales: the label-contrast target rises from 4.5:1 to 7:1,
  the Bundu floor. A label goes on a swatch only where black or white text
  reaches 7:1; otherwise it sits beside it. `scales.py write` now records each
  band's `labelText`, `labelOnSwatch` and `outline` in `scales.json`, and CI
  fails if they are stale. Scales of ours must keep neighbouring bands at delta
  E 10 or more under typical vision and simulated protanopia, deuteranopia and
  tritanopia: the wind ramp now takes seven of ColorBrewer YlGnBu's nine classes
  (the 7-class scheme fell to 9.0 under protanopia; this pick holds 11.0).
- standards.bundu.org and vocab.bundu.org follow the Bundu pattern: copper, the
  stewardship mineral and Bundu's colour (Mzizi seven-minerals), replaces the
  green and purple accents. Links use copper's text tokens (#7E3B24 on light,
  #FFC3B0 on dark), and the adopted chip uses copper's container pair. Both
  sites meet the Bundu floor: 17px body on touch and 15px on a fine pointer,
  1.5 leading, no text under 14px, 49px and 28px hit regions in the site header,
  and 7:1 contrast for body and muted text (muted moves to #4D4A45 and #B0ACA2;
  it measured 5.29:1 to 6.94:1 before).
- Both sites use the official Bundu mark, the light and dark favicon pair from
  `www.bundu.org`, unchanged, chosen by `prefers-color-scheme`, plus the
  180px Apple touch icon and a theme-colour per scheme. The old icon was a
  single green SVG that did not follow the theme. vocab.bundu.org serves the
  same files from the binary, and a test keeps its copies identical to the
  standards site's.

### Fixed

- Updated tokio from 1.53.1 to 1.54.1 in the vocab server. `cargo audit`
  flagged 1.53.1 as unsound (RUSTSEC-2026-0386: `AsyncFd::new` and related
  constructors violate I/O safety; patched in 1.53.3 and later). The audit is
  now clean (82 crates, 1509 advisories, 2026-11-15).

### CI

- The 0.6.0 changelog is carried onto `staging`, so `main` and `staging` stop
  disagreeing on it. The 0.5.0 and 0.6.0 releases copied staging's tree onto
  `main` without its history, which made every automatic release PR conflict
  (#64); the next release is a true merge of `staging` into `main`.
- `.github/dependabot.yml`: Dependabot opens its version and security PRs
  against `staging` (npm for `workers/standards`, cargo, GitHub Actions; Astro
  and `@astrojs/*` grouped), so its PRs follow the release flow instead of
  targeting `main` as #55 did. Version updates wait 7 days after a release
  (`cooldown`), as Semgrep's Dependabot rule requires; security updates do not
  wait. It takes effect once released to `main`, the
  branch Dependabot reads its configuration from.

## 0.6.0 - 2026-11-15

### Added

- Accessibility on standards.bundu.org and vocab.bundu.org, for people who use a
  keyboard, a screen reader, zoom or colour-blind vision. Every page now starts
  with a skip link to the main region and has a labelled main navigation that
  marks the current page, a footer with keyboard help and a link to report a
  barrier, and a visible 3px copper focus outline. Short links carry a full
  accessible name ("JSON", "Source"), a standard's status is read as "Status:
  adopted", decorative images are hidden, vocabulary tables have captions and
  row headers, the register has jump links to each group, and long text wraps at
  320px (400% zoom) instead of scrolling sideways. A new
  [accessibility statement](https://standards.bundu.org/accessibility/) explains
  the keys, what screen readers get and how to report a barrier. axe-core (WCAG
  2.2 AA and best practice) finds no violations on either site in light or dark
  mode. Tests on both sites fail if any of this regresses or a text colour drops
  under 7:1.
- Research notes 0002 and 0003, both open briefs with no findings yet:
  what each level of weather station should measure, from a homestead to an
  industrial or network station (`docs/research/0002-station-tiers.md`), and
  how hand-read rain gauges and manual stations across Africa can send their
  readings into the Bundu Weather Commons in one standard form
  (`docs/research/0003-analog-station-uploads.md`). Owner's direction,
  2026-11-14: "we should be researching what should be included in a
  different levels of stationkits, home to industrial to much larger. We
  should also be working on ways to support analog stations across Africa to
  upload data into the platform and how we standardize the uploads and find
  easier ways for people to provide data easily." Both name the standards that
  apply by register id and say what would close them.
- Weather data colour scales, 0.1.0 draft (`standards/weather-colour-scales/`,
  #39): six scales as data in `scales.json`. The US EPA AQI colours (May 2026
  Technical Assistance Document, with the EPA's own ColorVision Assist palette)
  and the WHO Global Solar UV Index colours are adopted unchanged; temperature,
  wind (Beaufort breakpoints), rainfall rate (WMO intensity classes) and cloud
  cover (oktas) are ours, with ColorBrewer ramps. `scales.py` generates
  `results.md`: legend text contrast (AA enforced), swatch contrast on light and
  dark surfaces, and neighbour separation under simulated colour-blindness.
  Register entry `weather_colour_scales`, proposed. Adopted the three external
  standards it uses: `us_epa_aqi` (EPA-403/B-26-003), `who_global_solar_uvi`
  (2002 guide) and `wmo_beaufort` (WMO-No. 8, Table 5.1). The owner approved
  the scope on 2026-11-14.
- Adopted the Agent Trajectory Interchange Format (ATIF-v1.8, register id
  `atif`) as the session log of an agent harness, on the owner's decision of
  2026-11-14 ("adopt ATIF"). The harness conformance checklist now names it in
  section 1 and records the decision in section 3; the BCI message stream maps
  onto ATIF steps instead of defining its own log (#48, #50).
- A draft harness conformance checklist (`standards/harness-checklist/`, #50).
  It lists what an agent harness should meet from the standards the register
  already adopts; it is a checklist, not a standard of its own. Shamwari's
  gateway and harness were the first two audits against it.

### Fixed

- Updated Astro, which builds standards.bundu.org, from 7.3.3 to 7.4.12. The
  patch releases tighten how `Host` and the `X-Forwarded-*` headers are
  validated against `security.allowedDomains`, among other fixes. This replaces
  Dependabot's PR #55, which targeted `main`; changes go to `staging`.
- `standards.bundu.org/register/latest` answered 502 ("The repository answered
  403") for a share of requests: it asked GitHub's REST API for the head of
  `main` without a token, and Cloudflare's shared egress addresses run out of
  that API's 60 requests an hour. When the API refuses, the endpoint now reads
  the head of `main` from git's own ref advertisement (`info/refs`), which is
  not held to that limit. Two tests cover the fallback and the case where
  neither names `main`.

### CI

- CI runs the weather colour scales check (`scales.py check`) and its tests,
  so `results.md` cannot drift from `scales.json`.

## 0.5.0 - 2026-11-14

### Changed

- Adopted ten standards that were proposed: H3, IPTC ninjs, IPTC Digital
  Source Type, Apache Avro, Activity Streams 2.0, SPDX, the Common Alerting
  Protocol (CAP 1.2), OGC API - Common, SD-JWT VC and the Legal Entity Identifier
  (ISO 17442). The decision is the owner's instruction of 2026-11-11 in the
  coordinator's chat: "all the proposed standards please release them, into a
  beta. if they are ones we are adopting then we fully adopt everything now",
  then "we fully adopt". Each entry quotes it in `decided`. The Agent Client
  Protocol stays proposed, as the owner decided earlier the same day (no
  foundation host is confirmed). Adopting CAP the standard does not settle the
  separate choice to push severe warnings only from an official CAP source,
  which is still open. Adopted 88 to 98, proposed 11 to 1. REGISTER.md and the
  integrations.standards seed are regenerated with `register.py write`; applying
  the seed to the live collection is a separate step. Merging to `staging`
  releases this to the live beta as the next patch.
- Re-read UCUM at its source on 2026-11-11 (still version 2.2, 2024-06-17) and
  recorded its licence in the entry: Regenstrief Institute's own UCUM Copyright
  Notice and License, version 1.1, which is neither open-source nor Creative
  Commons and bars modified copies and derivative works. UCUM was the eighth
  standard on nyuchi/data-infra#94; it was already adopted (2026-10-30), so it
  gets no new entry and stays adopted.
- Adopted three standards from the Agentic AI Foundation: Agent Skills, Open
  Responses and AGENTS.md. The decision recorded is the owner's instruction of
  2026-11-11 in the coordinator's chat ("Adopt the three AAIF projects, ACP
  stays proposed"). Each was read at its source on 2026-11-11. Agent Skills and
  AGENTS.md have no version (no tags, none stated on their pages), so a consumer
  pins the commit; Open Responses is versioned by immutable dated releases, the
  latest 2026-04-24, and a consumer pins that dated file, not the "latest" one,
  which differs from it. The licences are recorded as the repositories state
  them: Agent Skills code Apache-2.0 and documentation CC-BY-4.0, Open Responses
  code Apache-2.0 and documentation CC BY 4.0, AGENTS.md MIT. Applying the seed
  to the live `integrations.standards` collection is an owner step and was not
  done.

### Added

- Proposed seven standards that the October 2026 standards audit found in use
  on the data platform and not in the register (nyuchi/data-infra#94, tracked in
  #179): H3 (places, release 4.5.0), IPTC ninjs (news, version 3.2), IPTC
  Digital Source Type (news, released 2024-10-23), Apache Avro (streaming,
  release 1.12.2), Activity Streams 2.0 (communication, W3C Recommendations of
  2017-05-23), SPDX (open data, specification 3.0.1 and License List 3.29.0) and
  the Legal Entity Identifier (identity, ISO 17442-1:2020 and -2:2020). Each was
  read at its source on 2026-11-11, and its entry records the steward, the
  version, the licence of the specification and of any reference code, and where
  the platform uses it. They stay `proposed`, not adopted: #94 lists them and
  says that adding a standard is an owner decision. Two findings are recorded in
  the entries: ISO/IEC 5962:2021 is SPDX 2.2.1 and SPDX 3.0 is in ISO's final
  approval stage (50.20) and not yet published; IPTC's ninjs page still names 3.0
  as current while its repository and schema say 3.2. Applying the seed to the
  live `integrations.standards` collection is an owner step and was not done.
- Draft of Bundu Conversation Interchange 0.1.0 (`standards/conversation-interchange/`): a JSON
  Schema, JSON-LD context, an example stream and tests for how conversations, messages, projects,
  saved answers and memory are written down so a person can move them between assistants. A thin
  profile: a message holds an Open Responses item unchanged. Registered as `bci`, `proposed`. Not
  published until the owner approves its scope (#48).
- Proposed the Agent Client Protocol (ACP; protocol version 1 is the stable
  version and version 2 is in alpha), read at its source on 2026-11-11. It
  standardises how a code editor drives a coding agent. Its governance is
  interim, jointly Zed and JetBrains, and no foundation host is confirmed, so it
  stays `proposed` (the owner left it so on 2026-11-11). It is not IBM's Agent
  Communication Protocol, which merged into A2A.

### CI

- standards.bundu.org is deployed by Cloudflare Workers Builds, connected to
  this repository in the Cloudflare dashboard, instead of
  `.github/workflows/standards-endpoint-deploy.yml`, which is removed. That
  workflow failed at its Deploy step on every run from 2026-11-10, most likely
  because the `CLOUDFLARE_API_TOKEN` and `CLOUDFLARE_ACCOUNT_ID` secrets were
  never set, so the live site stayed at 78 standards. Only `main` deploys to
  the live site now; other branches, `staging` included, get preview versions.
  The post-deploy smoke test went with the workflow.
- The site builds and is tested on Node 24, in CI and on Workers Builds
  (`NODE_VERSION` 24): Node 22 is no longer supported. `workers/standards`
  requires Node 24 or later (`engines`).

## 0.4.0 - 2026-11-11

### Changed

- Adopted three device-domain standards: the OAuth 2.0 Device Authorization
  Grant (RFC 8628), the OAuth 2.0 Authorization Framework (RFC 6749) and
  Schema.org Product. The decision recorded is the owner's instruction of
  2026-11-11 in the coordinator's chat ("Go ahead and adapt the standards, push
  and release to production across the repos"), which the coordinator read as
  adopting these three; "adapt" is the owner's word, and the reading is
  recorded as a reading. Each was read at its source on 2026-11-11 (RFC 8628 and
  RFC 6749 are Proposed Standards, neither obsoleted; RFC 6749 is updated by
  RFC 8252, RFC 8996 and RFC 9700). Applying the seed to the live
  `integrations.standards` collection is an owner step and was not done.

### Fixed

- Removed an approval date (2022-03-24) from the OGC Tile Matrix Set entry: it
  could not be confirmed at the source (the Nyuchi Maps tile contract reads a
  different one), so the entry now states the status (Approved) and no date.

### Added

- Proposed three standards for the device domain (nyuchi/data-infra#96, the
  Mukoko Home pairing work, mukoko-dev/mukoko-home#24) under a new `devices`
  domain, "Devices and pairing": the OAuth 2.0 Device Authorization Grant (RFC
  8628), the OAuth 2.0 Authorization Framework (RFC 6749, for the paired
  device's rotating refresh token) and Schema.org Product (what a device is in
  JSON-LD). They were proposed on 2026-11-11 and adopted the same day (see
  Changed).
- Proposed the Common Alerting Protocol (CAP, version 1.2, OASIS Standard, 01
  July 2010), read at its source on 2026-11-04. The severe-weather alert rules
  in mukoko-weather (#289) read it, and a warning is pushed only from an
  official CAP source. It stays `proposed` until the owner adopts it.
- Proposed OGC API - Common, Part 1 Core (OGC 19-072, version 1.0), which OGC
  API - Tiles depends on (found in the Nyuchi Maps tile contract,
  nyuchi/maps#5). It stays `proposed` until the owner adopts it.
- Five map-tile standards for Nyuchi Maps (nyuchi/maps#4): OGC API - Tiles
  (Part 1 Core 1.0, OGC 20-057), the OGC Two Dimensional Tile Matrix Set and
  Tile Set Metadata (2.0, OGC 17-083r4), the Mapbox Vector Tile specification
  (2.1), TileJSON (3.0.0) and PMTiles (version 3). Each was read at its source
  on 2026-11-03, proposed that day and adopted by the owner on 2026-11-04. The
  base-map schema (OpenMapTiles or another) is not listed: it is not decided.

## 0.3.0 - 2026-11-02

### Changed

- Adopted eight standards (owner, 2026-10-30): UCUM (2.2), SOSA/SSN (W3C
  Recommendation 2017), OGC SensorThings (Part 1 1.1, Part 2 1.0), WMDR
  (WMO-No. 1192, 2019 edition), WIS2 (Manual on WIS, Volume II), OGC API -
  Features (Part 1 corrigendum 1.0.1, ISO 19168-1:2020), SDMX (3.1, May 2025)
  and OCHA COD-AB. Each version was read at its source on that day. `sd_jwt_vc`
  stays proposed.
- Corrected the links for WMDR and WIS2, which pointed at WMO pages that return
  404, and for SDMX and OCHA COD, which now point at the standard itself.

### Fixed

- The seed no longer calls a proposed standard "Adopted": its adoption rationale
  starts "Proposed:" when the register says proposed.
- Removed a note on GeoJSON that said it was the one document in
  `integrations.standards`, which stopped being true when the register was loaded.

### Added

- `register/`: the register of external standards the platform adopts
  (`register.yaml`), moved here from `nyuchi/data-infra` `standards/` so that
  standards have one home. It generates `REGISTER.md` and
  `seed/integrations.standards.json`, and `register/tools/register.py live`
  compares the MongoDB `integrations.standards` collection with it.
- `docs/where-things-live.md`: what lives where, and the rules that keep copies
  from drifting.
- `AGENTS.md`: the rule that standards are adopted or built and published, never
  invented per provider, and how to apply it.
- Eight proposed standards the weather and agriculture work needed and the
  register lacked: UCUM, SOSA/SSN, OGC SensorThings, WMDR, WIS2, OGC API -
  Features, SDMX and OCHA COD P-codes. Listed as proposed (seeded inactive) and
  not yet checked at source.
- `workers/standards/`: `standards.bundu.org`, built on Astro for Cloudflare
  Workers. It publishes the register as pages (one per standard, with
  schema.org `DefinedTerm` JSON-LD) and `/register/index.json`, and serves
  four files of `register/` at a commit (nothing else), with RFC 9457 errors
  and immutable caching for a commit. The register is read at build time from
  `register/register.yaml`, so the pages cannot drift from it.
- `register.py lock`: prints the sha256 of each published file, for a consumer's
  lock. A test pins the Worker's file list to the tool's.
- A `Standards endpoint` CI job, and a deploy workflow (on `main` and `staging`, when the site or register changes) that fails loudly when
  its Cloudflare secrets are missing.

### Found

- Drift measured on 2026-10-29, the first time the live collection was compared
  with the register: the register had 70 standards, the database 66. Missing
  from the database: `bags`, `csvw`, `nist_sp_800_63_4` and `sd_jwt_vc`
  (proposed, so seeded inactive). The register's own page said the database held
  one document. The database still named the old `bundu-labs/vocab` repository.
  The old register page described vocab.bundu.org as version 0.1.2; this
  repository is at 0.2.0.

### CI

- Production deploys move to `.github/workflows/fly-deploy.yml`, which runs
  when `CI` passes on a push to `main` and deploys the commit CI tested to the
  Fly app `bundu-vocab`, then smoke-tests vocab.bundu.org. Without the
  `FLY_API_TOKEN` secret it skips with a notice. The tag-and-release job stays
  on its own as `.github/workflows/release.yml` (the Release workflow), which
  no longer deploys.

## 0.2.0 (2026-10-05)

The first release of `staging` to `main` under the org versioning policy.

### Changed

- **`verificationTier` is the platform's 0-4 ladder** (#24). The term said
  0-3 (unclaimed, claimed, verified, fully verified). Every system that
  writes it uses 0-4: 0 = unverified, 1 = community, 2 = contact verified (a
  one-time passcode), 3 = government, 4 = licensed (api-gateway
  `gateway/lib/verification.py`, Kweli). Kweli's ActivityPub actors now
  emit it (owner decision Q6, 2026-10-04, mukoko-dev/kweli#171), so the
  published definition has to match.

### CI

- Merges into `staging` are tagged as patches and CI runs on `staging`
  (#22). The Fly beta (`bundu-vocab-beta`) that #22 added was removed again
  (#23).

## 0.1.4 (2026-10-04)

### Added

- **`notificationPreference`** (pending, published as `testing`). A person's
  choice about optional notifications, one boolean per channel (today
  `email`), off until the person turns it on. Security and account notices
  are always sent and no preference covers them. schema.org has no consent
  or notification-preference property. Asked for by the canonical schema
  (nyuchi/data-infra) and the Nyuchi API (nyuchi/api-gateway#186).

## 0.1.3 (2026-10-04)

### Changed

- **The AI guardrail terms are stable.** The Bundu AI Guardrails Standard
  (BAGS) 1.0.0 was published on bundu.org on 2026-10-04
  ([bundu.org/research/standards/ai-guardrails](https://www.bundu.org/research/standards/ai-guardrails)), with its versioned
  snapshot in `standards/ai-guardrails/bags-1.0.0.json`. Every term in the AI
  guardrails group (`AIGuardrail`, `PlatformGuardrail`, `EntityGuardrail`,
  `GuardrailCategory`, `guardrailCategory`, `guardrailSeverity`,
  `appliesToSurface`, `enforcementLayer`, `isCoreGuardrail`,
  `standardVersion`, `BAGS` and `BAGS-01` to `BAGS-12`) now publishes
  `vs:term_status` `stable`, and its meaning is fixed.

### Added

- **Deploy on merge.** `.github/workflows/deploy.yml` deploys `main` to the
  Fly app `bundu-vocab` after format, clippy and the tests pass, then
  smoke-tests vocab.bundu.org. It uses the repository secret `FLY_API_TOKEN`
  (a deploy token scoped to the app), and skips with a notice if it is not
  set.

## 0.1.2 (2026-10-04)

### Added

- **BAGS 1.0.0 rule terms.** The rule codes are final (owner-approved
  2026-10-04). `BAGS` is the standard's set of rules (`schema:DefinedTermSet`).
  `BAGS-01` to `BAGS-12` are its twelve core rules, each a
  `schema:DefinedTerm` and a `PlatformGuardrail` with its `schema:termCode`,
  set, category, severity and standard version. A rule's wording stays in the
  standard (CC BY 4.0) and is not copied into this CC0 vocabulary.
- `guardrailCategory`, whose values are the twelve BAGS 1.0.0 category keys.
- A new kind of term, the **individual**: a named instance such as a rule,
  published with its own types.

### Changed

- `AIGuardrail` (pending) is now a subclass of `schema:DefinedTerm`, not
  `schema:CreativeWork`. That is how the canonical schema (nyuchi/data-infra
  `shamwari.yaml`) models a guardrail: a coded term in a published set. The
  standard document itself is the CreativeWork.
- `GuardrailCategory` now says that its `termCode` is a `guardrailCategory`
  key.
- The standard is called the Bundu AI Guardrails Standard (BAGS) throughout.
- A term id may contain single hyphens between alphanumerics, so that a rule
  keeps its published code as its URI.

## 0.1.1 (2026-10-04)

The repository is renamed from `bundu-labs/vocab` to
`bundu-labs/bundu-standards`, the home for every Bundu standard. Term URIs
under `https://vocab.bundu.org/` are unchanged.

### Added

- **Term status.** Every term publishes `vs:term_status` (W3C vocabulary
  status): `stable`, or `testing` for a pending term whose standard is still
  being written. The term page and the index show it.
- **Canonical-schema terms** that the Nyuchi canonical schema
  (nyuchi/data-infra) and the Nyuchi API use and schema.org lacks, all stable:
  - `PublishingHouse` and `NewsDesk`, the `additionalType` terms for
    publishing groups and the desks inside a masthead (owner decision,
    2026-10-02).
  - `defaultFamily`, the family a person belongs to first (the family-first
    invariant).
  - `assuranceLevel` (0–4, with NIST SP 800-63-4 IAL as a reference mapping)
    and `attestation` (`community`, `business`, `domain`).
  - `kAnonymity` and `maxReidentificationRisk`, for the open research data
    given back when a person deletes their account. `kAnonymity` was already
    emitted by the Nyuchi API's open-data catalogue and did not resolve.
- **AI guardrail terms** for the Bundu AI Guardrails Standard, all pending:
  `AIGuardrail`, `PlatformGuardrail`, `EntityGuardrail`, `GuardrailCategory`,
  `guardrailSeverity`, `appliesToSurface`, `enforcementLayer`,
  `isCoreGuardrail` and `standardVersion`. Per-rule terms wait until the
  standard fixes stable rule identifiers.
- New subject areas: News and media, Open data, AI guardrails.
- Tests that every term resolves through the real handler as valid JSON-LD
  and as a rendered HTML page, that content negotiation holds, that every
  class's parent chain reaches schema.org, and that no definition points at
  a `bundu:` term that does not exist. The CI contract job now parses each
  term's JSON-LD and checks its HTML page names the term.

### Changed

- README, Cargo metadata and the CI badge point at
  `bundu-labs/bundu-standards`.
- The image build copies `Cargo.lock` and builds `--locked` on a Rust 1.90
  bookworm builder. Without the lockfile, each deploy resolved the newest
  crates, and one that needs edition 2024 broke the build on Rust 1.83.

## 0.1.0

The first release: `Family`, `Community`, `PlaceOwner`, `recognitionBasis`,
`verificationTier`, `ubuntuScore`, `communityVouches` and `isInformal`.
