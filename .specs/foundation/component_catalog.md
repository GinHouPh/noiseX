---
tier: 0
role: planning-component-catalog
depends-on: foundation/brief.md
feeds-into: agents/planning_pipeline.md
owner: methodology — project agents select from it in P0, humans may edit
sync-rule: Add a row when a new component type is needed; never delete rows.
updated: 2026-12-15
---

# Planning Component Catalog

> AI instruction: In P0, after setting the project profile, use this catalog to decide which spec files and sections to create. Create **only** what the profile requires (`●`), plus any `○` item whose condition applies. Do not leave empty template files in the repository: a missing file means "not needed for this profile".
> Never invent a component not listed here without adding a row and recording why.

**Legend:** `●` required · `○` only if relevant (condition in the Location/notes column) · `–` not needed. **L** = Light, **S** = Standard, **D** = Deep.

---

## 1. Discovery & strategy

| Component | Location | L | S | D |
|---|---|:-:|:-:|:-:|
| Project brief, vision, problem statement | `foundation/brief.md` | ● | ● | ● |
| Objectives and KPIs (measurable) | `domain/capabilities.md` §Objectives | ● | ● | ● |
| Assumptions register | `foundation/assumptions.md` | ● | ● | ● |
| Constraints (budget, time, tech, law, team) | `foundation/brief.md` §Constraints | ● | ● | ● |
| Scope statement and non-goals | `domain/capabilities.md` §Scope | ● | ● | ● |
| Glossary / domain dictionary | `foundation/glossary.md` | ○ domain terms exist | ● | ● |
| Stakeholder register | `foundation/brief.md` §Stakeholders | – | ○ >1 decision maker | ● |
| Market and competitor analysis | `foundation/research.md` §Market | – | ● | ● |
| Reference implementations, build-vs-buy | `foundation/research.md` §Build vs adopt | ○ | ● | ● |
| Feasibility (technical, financial, legal) | `foundation/research.md` §Feasibility | – | ○ | ● |
| Risk register | `foundation/risks.md` | ○ top 3 | ● | ● |
| Business model, pricing, go-to-market | `foundation/brief.md` §Business | – | ○ commercial product | ● |

## 2. Product definition

| Component | Location | L | S | D |
|---|---|:-:|:-:|:-:|
| Personas / user types | `domain/user_stories.md` §Personas | ○ | ● | ● |
| User journeys, jobs-to-be-done | `domain/user_stories.md` §Journeys | – | ● | ● |
| User stories with acceptance criteria | `domain/user_stories.md` | ● | ● | ● |
| Capability map, MoSCoW, MVP definition | `domain/capabilities.md` | ● | ● | ● |
| Release plan / roadmap | `domain/capabilities.md` §Roadmap | – | ● | ● |
| Feature specifications (complex features) | `domain/workflows.md` or `domain/user_stories.md` | ○ | ○ | ● |

## 3. Requirements

| Component | Location | L | S | D |
|---|---|:-:|:-:|:-:|
| Functional requirements (as stories + rules) | `domain/user_stories.md`, `domain/domain_rules.md` | ● | ● | ● |
| Non-functional requirements with numbers | `domain/nfr.md` | ○ | ● | ● |
| Business rules | `domain/domain_rules.md` | ● | ● | ● |
| Role and permission matrix | `architecture/security_model.md` §Permission matrix | ○ multi-role | ● | ● |
| Workflows and state machines | `domain/workflows.md` | ○ | ● | ● |
| Validation rules, error and exception catalog | `domain/workflows.md` §Error catalog; `contracts/api_contracts.md` §Standard error codes | ○ | ● | ● |
| Service-level objectives | `domain/nfr.md` §SLOs | – | ○ | ● |
| Compliance requirements | `domain/nfr.md` §Compliance | – | ○ regulated data | ● |
| Accessibility, localization requirements | `domain/nfr.md` §Accessibility, §Localization | ○ | ● | ● |
| Reporting and analytics requirements | `domain/nfr.md` §Reporting | – | ○ | ● |
| Requirements traceability matrix | `state/traceability.md` (generated) | ○ | ● | ● |

## 4. Architecture

| Component | Location | L | S | D |
|---|---|:-:|:-:|:-:|
| Architecture overview and style choice | `architecture/system_design.md` | ● | ● | ● |
| Technology stack selection | `architecture/system_design.md` §Stack + ADR | ● | ● | ● |
| Architecture decision records | `state/decisions_log.md` | ● | ● | ● |
| System context, containers, components | `architecture/system_design.md` §Diagrams | ○ | ● | ● |
| Module map, dependency rules, owned paths | `architecture/module_map.md` | ● | ● | ● |
| Candidate architectures and trade-off analysis | `architecture/system_design.md` §Options considered | – | ● | ● |
| Integration architecture | `architecture/system_design.md` §Integrations | ○ | ○ | ● |
| Event / messaging architecture | `architecture/system_design.md` §Events | ○ | ○ | ○ |
| Multi-tenancy strategy | `architecture/system_design.md` §Cross-cutting | ○ SaaS | ○ SaaS | ● |
| Scalability, caching, resilience strategy | `architecture/system_design.md` §Cross-cutting | – | ○ | ● |
| Concurrency model, offline/sync strategy | `architecture/system_design.md` §Cross-cutting | ○ | ○ | ○ |
| Extensibility / plugin architecture | `architecture/system_design.md` §Cross-cutting | ○ | ○ | ○ |
| Capacity and load model, performance budget | `domain/nfr.md` §Performance | – | ○ | ● |
| Technical debt register | `state/known_issues.md` §Tech debt | ● | ● | ● |

## 5. Data and database

| Component | Location | L | S | D |
|---|---|:-:|:-:|:-:|
| Conceptual and logical data model, ERD | `architecture/data_model.md` | ● | ● | ● |
| Physical schema, indexes, constraints | `contracts/database_schema.md` | ● | ● | ● |
| Migration strategy | `contracts/database_schema.md` §Migration strategy | ● | ● | ● |
| Seed and reference data | `contracts/database_schema.md` §Seed data | ○ | ● | ● |
| Data dictionary | `architecture/data_model.md` (entity fields) | ● | ● | ● |
| Data lifecycle, retention, classification | `architecture/data_model.md` §Lifecycle and classification | – | ○ personal data | ● |
| Audit trail design | `architecture/data_model.md` §Lifecycle and classification | – | ○ | ● |
| Backup, restore, replication | `implementation/infrastructure.md` §Backup and recovery | ○ | ● | ● |
| Data import/export, ETL, data migration | `domain/workflows.md` §Data flows | ○ | ○ | ○ |
| Vector / search / analytics stores | `architecture/data_model.md` §Additional stores | ○ | ○ | ○ |

## 6. API and integration

| Component | Location | L | S | D |
|---|---|:-:|:-:|:-:|
| API style and conventions (errors, pagination, versioning) | `contracts/api_contracts.md` §Conventions | ● | ● | ● |
| Endpoint catalog with request/response schemas | `contracts/api_contracts.md` | ● | ● | ● |
| API authentication and authorization | `contracts/api_contracts.md` §Auth endpoints | ● | ● | ● |
| Rate limits and quotas | `contracts/api_contracts.md` §Conventions | – | ○ public API | ● |
| Webhooks and third-party integration specs | `contracts/api_contracts.md` §Integrations | ○ | ○ | ○ |
| Contract testing plan | `implementation/testing_strategy.md` §Contract tests | – | ○ | ● |

## 7. UI/UX and frontend

| Component | Location | L | S | D |
|---|---|:-:|:-:|:-:|
| Route map, pages, components | `contracts/ui_contracts.md` | ● | ● | ● |
| User flows | `contracts/user_flows.md` | ○ | ● | ● |
| Information architecture / navigation | `contracts/user_flows.md` §Navigation | ○ | ● | ● |
| Design system and tokens | `contracts/design_system.md` | ○ | ● | ● |
| Empty, loading, error states | `contracts/ui_contracts.md` (per page) | ● | ● | ● |
| Accessibility and responsive rules | `contracts/design_system.md` §Accessibility, §Responsive | ○ | ● | ● |
| i18n design | `contracts/design_system.md` §Localization | – | ○ | ○ |
| Frontend architecture, state management | `implementation/frontend_guide.md` | ● | ● | ● |
| Mobile platform plan | `architecture/system_design.md` §Platforms | ○ | ○ | ○ |

## 8. Backend design

| Component | Location | L | S | D |
|---|---|:-:|:-:|:-:|
| Layering and business logic design | `implementation/backend_guide.md` | ● | ● | ● |
| Authentication flow, session handling | `architecture/security_model.md` | ● | ● | ● |
| Background jobs, schedulers, queues | `architecture/system_design.md` §Cross-cutting | ○ | ○ | ○ |
| Notification, payment/billing, file storage, search services | `architecture/system_design.md` §Services | ○ | ○ | ○ |
| Logging and error conventions | `implementation/backend_guide.md` | ● | ● | ● |

## 9. Security and privacy

| Component | Location | L | S | D |
|---|---|:-:|:-:|:-:|
| Security requirements, authN/authZ strategy | `architecture/security_model.md` | ● | ● | ● |
| Threat model | `architecture/security_model.md` §Threat model | – | ● | ● |
| Secrets management | `architecture/security_model.md` §Secrets and keys | ● | ● | ● |
| Encryption plan | `architecture/security_model.md` §Secrets and keys | ○ | ● | ● |
| Dependency and supply-chain security | `implementation/infrastructure.md` §CI/CD gates | ○ | ● | ● |
| Privacy impact, consent, data-subject rights | `architecture/security_model.md` §Privacy and compliance | – | ○ personal data | ● |
| Compliance mapping (GDPR, HIPAA, PCI, SOC 2) | `architecture/security_model.md` §Privacy and compliance | – | ○ | ● |
| Incident response plan | `operations/runbook.md` §Incidents | – | ○ | ● |
| AI safety and guardrails (AI features) | `architecture/security_model.md` §AI safety | ○ | ○ | ● |

## 10. Infrastructure and operations

| Component | Location | L | S | D |
|---|---|:-:|:-:|:-:|
| **Project commands** (install, build, lint, test, e2e, migrate) | `implementation/infrastructure.md` §Project commands | ● | ● | ● |
| Hosting, environments, configuration schema | `implementation/infrastructure.md` | ● | ● | ● |
| CI/CD pipeline and quality gates | `implementation/infrastructure.md` §CI/CD gates | ● | ● | ● |
| Deployment and rollback strategy | `implementation/infrastructure.md` §Release and rollback | ○ | ● | ● |
| Observability: logs, metrics, traces, alerts | `implementation/infrastructure.md` §Observability | ○ | ● | ● |
| Disaster recovery (RTO/RPO) | `implementation/infrastructure.md` §Backup and recovery | – | ○ | ● |
| Cost estimate / budget | `foundation/brief.md` §Budgets | ○ | ● | ● |
| Runbooks | `operations/runbook.md` | ○ | ● | ● |

## 11. Quality and testing

| Component | Location | L | S | D |
|---|---|:-:|:-:|:-:|
| Test strategy, pyramid, naming | `implementation/testing_strategy.md` | ● | ● | ● |
| Domain rule test matrix | `implementation/testing_strategy.md` §Domain rule test matrix | ● | ● | ● |
| Test data strategy | `implementation/testing_strategy.md` §Test data | ○ | ● | ● |
| Non-functional tests (performance, accessibility, security, resilience) | `implementation/testing_strategy.md` §Non-functional tests | – | ○ | ● |
| Definition of done / ready | `agents/verification.md` §1–2 | ● | ● | ● |
| Code review standard | `agents/verification.md` §4 | ● | ● | ● |
| Acceptance / UAT plan | `operations/release_plan.md` §UAT | ○ | ● | ● |

## 12. Planning and delivery

| Component | Location | L | S | D |
|---|---|:-:|:-:|:-:|
| Milestones with exit criteria | `execution/milestones.md` | ● | ● | ● |
| Vertical slices | `execution/milestones.md` + `execution/tasks.md` | ● | ● | ● |
| Task contracts | `execution/tasks.md` | ● | ● | ● |
| Dependency graph, critical path, parallel lanes | `execution/dependency_graph.md` | ○ | ● | ● |
| Spike plan | `execution/spikes.md` | ○ | ● | ● |
| Walking skeleton | `execution/milestones.md` §M0 | ● | ● | ● |
| Estimates with confidence | `execution/tasks.md` (per task), `execution/sprint_plan.md` | ○ | ● | ● |
| Execution mode assignment (human / AI) | `execution/tasks.md` (per task) | ● | ● | ● |
| Iteration / sprint plan | `execution/sprint_plan.md` | ○ | ● | ● |
| Change management | `state/change_requests.md` | ○ | ● | ● |
| Decision log | `state/decisions_log.md` | ● | ● | ● |
| Baseline and versioning of the plan | git tags `baseline/vN` | ● | ● | ● |

## 13. Engineering standards and documentation

| Component | Location | L | S | D |
|---|---|:-:|:-:|:-:|
| Coding standards, repository layout, git conventions | `implementation/coding_standards.md` | ● | ● | ● |
| Dependency policy | `implementation/coding_standards.md`, `agents/task_execution.md` §4 | ● | ● | ● |
| API reference, architecture summary | generated from contracts and `system_design.md` | ○ | ● | ● |
| User guide, admin guide | `operations/handoff.md` §Documentation | ○ | ● | ● |
| Changelog and release notes | `operations/release_plan.md` §Release notes | ○ | ● | ● |

## 14. Release, operations, lifecycle

| Component | Location | L | S | D |
|---|---|:-:|:-:|:-:|
| Release checklist and goal scorecard | `operations/release_plan.md` | ● | ● | ● |
| Launch readiness / go-no-go | `operations/release_plan.md` §Readiness | ○ | ● | ● |
| Handoff pack | `operations/handoff.md` | ● | ● | ● |
| Support and onboarding model | `operations/handoff.md` §Support | – | ○ | ● |
| Analytics and telemetry plan | `domain/nfr.md` §Reporting | – | ○ | ● |
| Maintenance, versioning, deprecation policy | `operations/handoff.md` §Maintenance | ○ | ● | ● |
| Retrospective and learning log | `state/learning_log.md` | ○ | ● | ● |

## 15. Legal and governance (human-owned; not generated)

| Component | Location | L | S | D |
|---|---|:-:|:-:|:-:|
| Licensing strategy and third-party license compliance | `foundation/brief.md` §Constraints; license report at release | ○ | ● | ● |
| Terms, privacy policy, contracts, SLAs, DPAs | owned by the human outside this repository; link them in `foundation/brief.md` | – | ○ | ● |
| Regulatory approvals | `domain/nfr.md` §Compliance | – | ○ | ○ |

## 16. Specialized components (add only when the goal needs them)

| Component | Condition | Location |
|---|---|---|
| AI/ML design (models, prompts, evaluation sets, cost and latency budgets) | Product uses ML or LLMs | `architecture/system_design.md` §AI/ML; evaluation set in `implementation/testing_strategy.md` |
| Agent / tool-use design (tools, permissions, memory) | Product contains agents | `architecture/system_design.md` §Agents |
| Real-time systems (streaming, presence, conflict resolution) | Live collaboration or streaming | `architecture/system_design.md` §Cross-cutting |
| Embedded / IoT (firmware, device protocols, OTA) | Hardware involved | `architecture/system_design.md` §Platforms |
| Marketplace / multi-sided platform | Supply and demand sides | `domain/workflows.md` |
| E-commerce (catalog, checkout, inventory, shipping) | Selling goods | `domain/workflows.md` |
| CLI / developer tool (commands, flags, output formats) | Product is a CLI | `contracts/api_contracts.md` §CLI contract |
| Media pipeline, geospatial, game design, smart contracts | Domain-specific | Add a section to `system_design.md` or a new `domain/` file, and a row here |

---

## Authoring guides

Components in the Architecture group are specified in `guides/architecture.md` (26 components with profile markers). Other groups get guides in the same format; until then their spec files carry only a short instruction.

## Profile summary

| Profile | Typical goal | Depth | Spikes | Gates |
|---|---|---|---|---|
| **Light** | Script, small tool, single-purpose app | One-page scope, one milestone, a handful of tasks | 0–1 | G1, G3, G4 |
| **Standard** | Multi-screen app, API plus UI | Full pipeline, lean artifacts | 1–3 | G1–G4 |
| **Deep** | Multi-tenant SaaS, regulated, AI or real-time system | Adds threat model, compliance, load model, specialist reviews | 3+ | G1–G4 plus security review |

Score in P0 (`agents/planning_pipeline.md`): six factors 0–2 each; 0–3 Light, 4–8 Standard, 9+ Deep.
