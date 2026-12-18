# Changelog

## 2.0.0

### Added
- **Planning pipeline** (Plan mode P0–P7), human gates G1–G4, autonomy levels, profiles (Light/Standard/Deep): `agents/planning_pipeline.md`, `human_gates.md`, `roles.md`, `plan_validation.md`.
- **Planning-component catalog** (~120 components mapped to files and profiles): `foundation/component_catalog.md`.
- New spec files: `foundation/{assumptions,risks,research}.md`, `domain/{capabilities,nfr,workflows}.md`, `architecture/module_map.md`, `contracts/{design_system,user_flows}.md`, `execution/{milestones,spikes}.md`, `operations/{release_plan,runbook,handoff}.md`, `state/{traceability,change_requests,learning_log}.md`.
- `AGENTS.md` (universal entry) and `CLAUDE.md`.
- `tools/specs.sh`: optional helper (`check status next claim renew release scope messages`).
- Extended sections in existing files: options/cross-cutting/integrations/AI in `system_design`; threat model, secrets, privacy in `security_model`; lifecycle and classification in `data_model`; integrations and CLI contract in `api_contracts`; test data and non-functional tests in `testing_strategy`; observability, backup, release in `infrastructure`.

### Pilot: guides and coverage tables
- `guides/architecture.md`: authoring guide for 26 architecture components (what to write, what good looks like, mistakes, profile markers, critic checklist). Read only in Plan mode.
- `architecture/system_design.md` restructured around a Coverage table with a section for every component.
- `specs.sh check` verifies coverage tables (`--strict` at gates and in CI); profile read from `state/current_state.md` or `SPECS_PROFILE`.

### Changed
- **Claims are atomic**: `claim/TASK-NNN` branch instead of editing a shared file.
- **Task state is derived** from git (claim branch, `state/completed/TASK-NNN.md`); `tasks.md` holds definitions only; `task_board.md` is a generated snapshot.
- **No shared mutable tables**: per-session files in `coordination/sessions/`, per-session message streams.
- **Merge authority** defined (integrator); baseline tags are human-only.
- **Task contracts** now include slice, lane, objective, context pack, tests first, execution mode, budget, risk. Sample tasks are vertical slices with parallel lanes instead of a serial layer chain.
- **Stack-agnostic**: build/test/run commands defined once in `implementation/infrastructure.md` → Project commands.
- Regeneration rules extended to every upstream/downstream pair in `_index.md`; "Tier" (document layer) and "Profile" (project size) are now distinct terms.
- ADR format adds reversibility, driving requirements and revisit triggers; ADR-002 revised; ADR-003 added.
- User stories use Given/When/Then, a negative case and a capability link.

### Fixed
- Concurrent-claim race and merge conflicts on coordination files.
- Done/claimed status stored in three places.
- Hard-coded npm/TypeScript commands in generic runbooks.
- Missing planning coverage (discovery, risks, NFRs, release, handoff, change control).

### Migration from v1
1. Move any live claims out of `tasks.md`/`task_board.md`: for each in-progress task, push `claim/TASK-NNN`; for each finished task, add `state/completed/TASK-NNN.md`.
2. Replace per-agent rows in the old registry with files in `coordination/sessions/`.
3. Move your stack's commands into the Project commands table.
4. Add `Execution mode`, `Done when`, and `Tests first` to existing tasks (`specs.sh check` lists what is missing).
5. Set Profile, Autonomy and budgets in `foundation/brief.md`.
