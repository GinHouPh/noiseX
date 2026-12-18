---
tier: guide
role: authoring-guide
area: architecture
produces: architecture/system_design.md · architecture/module_map.md · state/decisions_log.md · state/known_issues.md (tech debt) · foundation/research.md (build vs buy)
read-by: architect and critic in Plan mode (P4). Build sessions never read this file.
updated: 2026-12-15
---

# Authoring guide — Architecture

> AI instruction: Use this guide to write `architecture/system_design.md`. It lists every architecture component, what a good answer contains, and which profiles need it. For each component, either write the section or mark it `n/a` with a reason in the **Coverage** table at the top of `system_design.md`. Never skip silently. Do not copy this guide's text into the spec; write the project's answer.
>
> Profile markers: ● required · ○ optional (write if it applies) · – not expected. The profile is in `state/current_state.md`. Light needs about 8 components, Standard about 17, Deep all 26.
>
> Depth rule: a section is `done` when a builder who has never seen the project could implement from it without guessing. One precise paragraph or table beats a page of general advice. Every choice names the alternative that was rejected (or points to the ADR that does).

## Order of work (P4)

1. Read `brief.md`, `capabilities.md`, `user_stories.md`, `nfr.md`, `risks.md`, `research.md`, spike results.
2. Write ARCH-02 (style) and ARCH-10 (stack) **as options with trade-offs first** — these go to Gate G2.
3. Draw the context and container views (ARCH-03/04), then the modules (ARCH-06/09).
4. Write the cross-cutting strategies (ARCH-18 to ARCH-24) against the NFRs.
5. Write quality scenarios (ARCH-13) last: they test everything above.
6. Run `specs.sh check` and the critic checklist in `agents/plan_validation.md`.

---

## Components

### ARCH-01 Architecture overview — L● S● D●
- **Purpose:** One page that lets a newcomer understand the system's shape.
- **Contains:** What the system does in two sentences; the main parts and how they relate; the style in one line; the three most important decisions; pointer to each view below.
- **Good looks like:** Fits on one screen; every part named here appears later in the containers or modules; no technology names that are not in the stack table.
- **Mistakes:** Marketing language; restating the brief; describing parts that do not exist.

### ARCH-02 Architectural style — L● S● D●
- **Contains:** The chosen style (monolith, modular monolith, services, serverless, event-driven, or a hybrid), communication style, rendering mode; 2–3 options considered; the reason tied to team size, NFRs and risk; the condition under which you would change style.
- **Good looks like:** The reason cites a requirement or constraint by ID. Reversibility is stated (record an ADR).
- **Mistakes:** Choosing microservices for a small team without a stated need; no rejected alternative.

### ARCH-03 System context — L● S● D●
- **Contains:** A diagram of the system as one box, with every actor (user roles) and every external system, and the data or request that crosses each line.
- **Format:** Mermaid `flowchart` (C4 level 1).
- **Good looks like:** Every external system here also appears in Integration architecture; every actor appears in the permission matrix.
```mermaid
flowchart LR
  user([Customer]) -->|uses| sys[[This system]]
  sys -->|sends email| mail[(Email provider)]
```
- **Mistakes:** Internal components in the context view; missing external systems (auth, payment, email, analytics, AI providers).

### ARCH-04 Containers — L○ S● D●
- **Contains:** Each deployable or runnable unit (web app, API, worker, database, queue, cache, file store), its technology, what it owns, and how containers talk (protocol, sync or async).
- **Format:** Mermaid `flowchart` (C4 level 2) plus a table: container · technology · responsibility · scales by · state it holds.
- **Good looks like:** Every data store has exactly one owning container. Light projects with a single deployable may state "one container" and list its parts.
- **Mistakes:** Two containers writing the same tables; unlabeled arrows.

### ARCH-05 Components — L– S○ D●
- **Contains:** For each container with real internal structure, its main components, their responsibilities and relationships (C4 level 3). Write it only for containers where the module map alone is not enough.
- **Good looks like:** Each component has Owns / Does not own / Communicates with.
- **Mistakes:** Duplicating the module map; documenting trivial containers.

### ARCH-06 Module / package map — L○ S● D●
- **Lives in:** `architecture/module_map.md` → Modules.
- **Contains:** Every module with responsibility, owned paths, allowed dependencies and exposed interface. Every source path belongs to exactly one module.
- **Good looks like:** Task scope boundaries can be written from it directly. No path has two owners.

### ARCH-07 Layers — L○ S● D●
- **Contains:** The layers (presentation, application, domain, infrastructure or the project's equivalent), what belongs in each, and the direction of dependencies.
- **Good looks like:** Each layer has a one-line test for "does this code belong here?".
- **Mistakes:** Layers that exist only on a diagram; domain logic in controllers.

### ARCH-08 Domain map (DDD) — L– S○ D●
- **Contains:** Bounded contexts with their ubiquitous language, aggregates and their invariants, context relationships (shared kernel, customer-supplier, anti-corruption layer), and which context owns each entity in `data_model.md`.
- **Write it when:** the domain has several sub-areas with conflicting vocabulary or rules. Otherwise mark `n/a` with that reason.
- **Mistakes:** DDD vocabulary applied to plain CRUD.

### ARCH-09 Dependency rules — L○ S● D●
- **Lives in:** `architecture/module_map.md` → Dependency rules.
- **Contains:** Numbered rules (what may depend on what, no cycles, access only through exposed interfaces) that can be checked by a tool.

### ARCH-10 Technology stack — L● S● D●
- **Contains:** Per layer: choice, version policy, why, and the best rejected alternative. Mark what the human fixed in the brief versus what is proposed.
- **Good looks like:** Each choice links to an ADR or the brief. Versions are pinned or ranged on purpose. Anything not stated in the brief is `proposed` until Gate G2.
- **Mistakes:** Naming technologies by habit; mixing fixed and proposed choices.

### ARCH-11 Architecture decision records — L● S● D●
- **Lives in:** `state/decisions_log.md`.
- **Contains:** One ADR per significant decision with context, options, decision, consequences, **reversibility** and revisit trigger. Significant = hard to reverse, affects several modules, or was debated.
- **Good looks like:** Costly or irreversible decisions are flagged for the human at G2.

### ARCH-12 Architecture principles — L○ S● D●
- **Contains:** 5–10 short rules that settle future design arguments (for example "boring technology first", "one writer per table", "async over sync across modules"). Each has a one-line reason and an example of what it rules out.
- **Good looks like:** A principle can be used to reject a concrete proposal. Principles never contradict an NFR.
- **Mistakes:** Platitudes ("keep it simple") that rule nothing out.

### ARCH-13 Quality attribute scenarios — L○ S● D●
- **Contains:** For each `must` NFR, a scenario: **source → stimulus → environment → response → measure** (for example "1,000 concurrent users → search request → normal load → p95 under 300 ms"), the design element that satisfies it, and the test that proves it.
- **Good looks like:** Scenarios have numbers. Each links to an NFR ID and a test in `testing_strategy.md`.
- **Mistakes:** Scenarios without a measure; design elements that do not exist.

### ARCH-14 Trade-off analysis — L○ S● D●
- **Contains:** For each major decision, a comparison of 2–3 options against weighted criteria taken from the NFRs and constraints, with the result and sensitivity (what would change the result).
- **Format:** Table with criteria as rows, options as columns, scores and one-line reasons.
- **Mistakes:** Criteria chosen to favor a predetermined winner.

### ARCH-15 Build vs buy — L○ S● D●
- **Lives in:** `foundation/research.md` → Build vs adopt table, summarized here.
- **Contains:** For each non-trivial capability: build, adopt (library, service, open source) or reference only; license, maintenance health, cost, lock-in, exit path.

### ARCH-16 Integration architecture — L○ S● D●
- **Contains:** For every external system: direction, protocol, auth, data exchanged, rate limits, failure behavior (fail open or closed, retry, fallback), sandbox or test double, and the contract location in `api_contracts.md`.
- **Good looks like:** Matches every external system in the context view. Each has a failure mode.

### ARCH-17 Event architecture — L– S○ D○
- **Write it when:** the system uses queues, streams or domain events.
- **Contains:** Event catalog (name, producer, consumers, payload schema pointer), delivery guarantee, ordering, idempotency, retry, dead-letter handling, schema evolution.

### ARCH-18 Multi-tenancy — L– S○ D○
- **Write it when:** more than one customer or organization shares the system.
- **Contains:** Isolation model (shared schema, schema per tenant, database per tenant), how tenant identity travels through a request, noisy-neighbor controls, per-tenant configuration, backup and deletion per tenant, and the test that proves isolation.

### ARCH-19 Scalability — L○ S● D●
- **Contains:** Expected load and growth (from `nfr.md`), the first bottleneck for each container, how each scales (stateless horizontal, vertical, partition), what must change at 10× load, and the trigger metrics. Link scaling rules in `infrastructure.md`.
- **Mistakes:** Designing for 1000× the stated need; no bottleneck named.

### ARCH-20 Resilience — L○ S● D●
- **Contains:** Per dependency: timeout, retry (with backoff and a limit), circuit breaker, fallback or degraded mode, idempotency requirements; failure of each data store; what the user sees; recovery targets from `nfr.md`.
- **Good looks like:** Every integration in ARCH-16 has a row.

### ARCH-21 Caching — L– S○ D●
- **Contains:** What is cached, where (client, CDN, application, database), key design, expiry and invalidation rule, consistency risk, and what happens on a cache miss or outage.
- **Write it when:** a performance NFR needs it. Otherwise `n/a`: "no caching until measured".

### ARCH-22 Concurrency and threading — L– S○ D●
- **Contains:** How parallel work is handled (event loop, thread pool, worker processes), shared state rules, locking or optimistic concurrency for contested records, transaction boundaries, and ordering guarantees.
- **Write it when:** the product has background workers, real-time features or contested writes.

### ARCH-23 Offline and sync — L– S○ D○
- **Write it when:** clients must work without connectivity.
- **Contains:** What works offline, local storage, queued writes, sync protocol, conflict detection and resolution rule, and what the user sees.

### ARCH-24 Extensibility / plugins — L– S○ D○
- **Write it when:** third parties or future features must add behavior without changing the core.
- **Contains:** Extension points, interface and versioning, sandboxing and permissions, discovery and loading, and the compatibility promise.

### ARCH-25 Technical debt register — L○ S● D●
- **Lives in:** `state/known_issues.md` → Tech debt.
- **Contains:** Each deliberate shortcut: what was skipped, why, cost to fix, trigger to fix, owner. Start with debt knowingly accepted in the design (for example "single region for launch").

### ARCH-26 Architecture fitness functions — L○ S● D●
- **Lives in:** `architecture/module_map.md` → Architecture fitness functions.
- **Contains:** Automated checks that guard ARCH-09 and ARCH-13: forbidden imports, cycles, path ownership, dependency limits, performance budgets in CI. Each names the tool or command and where it runs.
- **Good looks like:** A rule that cannot be checked by a tool is rewritten until it can, or marked "review only" with a reviewer checklist item.

---

## Critic checklist (architecture)

1. Coverage table complete: every row `done` or `n/a` with a reason; every ● row for this profile is `done`.
2. Context and container views agree with each other, the integration list and the module map.
3. Every `must` NFR has a scenario, a satisfying design element and a test.
4. Every stack choice has a rejected alternative or an ADR; costly or irreversible decisions are flagged for G2.
5. No circular dependencies; every data store has one owner.
6. No section copies this guide's wording.
