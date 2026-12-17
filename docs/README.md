# Documentation index

Each topic has one authoritative document. Other documents link to it instead of repeating it.

## How to read these documents

Every document opens with a status line. **Approved** means the product owner stated it in a development prompt or approved it in the decision log. **Proposed** means it is a recommendation that still needs a decision. Status words are defined in [PROJECT_STATUS](10-project-governance/PROJECT_STATUS.md).

Identifiers used throughout:

| Prefix | Meaning | Authoritative document |
|---|---|---|
| FR, NFR, SEC, FIN | Requirements | [PRODUCT_REQUIREMENTS](01-product/PRODUCT_REQUIREMENTS.md) |
| M01 to M20, X01 to X05 | Modules and other experiences | [MODULE_REGISTER](01-product/MODULE_REGISTER.md) |
| P00 to P15 | Phases | [DEVELOPMENT_ROADMAP](07-development/DEVELOPMENT_ROADMAP.md) |
| D | Decisions | [DECISION_LOG](10-project-governance/DECISION_LOG.md) |
| R | Risks | [RISK_REGISTER](10-project-governance/RISK_REGISTER.md) |
| GAP | Missing information or assets | [GAP_REGISTER](10-project-governance/GAP_REGISTER.md) |
| DEP | External dependencies | [DEPENDENCY_REGISTER](10-project-governance/DEPENDENCY_REGISTER.md) |
| T | Threats | [THREAT_MODEL](06-security-and-compliance/THREAT_MODEL.md) |
| C | Compliance items | [COMPLIANCE_REGISTER](06-security-and-compliance/COMPLIANCE_REGISTER.md) |
| TD | Accepted technical debt | [TECHNICAL_DEBT_REGISTER](10-project-governance/TECHNICAL_DEBT_REGISTER.md) |
| P001 §n to P005 §n, IMG-nn | Source material | [PROMPT_REGISTER](10-project-governance/PROMPT_REGISTER.md), [REQUIREMENTS_TRACEABILITY](10-project-governance/REQUIREMENTS_TRACEABILITY.md) |

## 01 Product

| Document | Authoritative for |
|---|---|
| [PRODUCT_VISION](01-product/PRODUCT_VISION.md) | Purpose, positioning, principles |
| [MASTER_PRODUCT_SCOPE](01-product/MASTER_PRODUCT_SCOPE.md) | Experiences, extensions, event types, scope boundaries |
| [PRODUCT_REQUIREMENTS](01-product/PRODUCT_REQUIREMENTS.md) | Numbered requirements |
| [MODULE_REGISTER](01-product/MODULE_REGISTER.md) | Modules, phases and status |
| [USER_PERSONAS](01-product/USER_PERSONAS.md) | Who uses the product |
| [USER_JOURNEYS](01-product/USER_JOURNEYS.md) | End-to-end flows |
| [MVP_SCOPE](01-product/MVP_SCOPE.md) | First release boundary |

## 02 Business

| Document | Authoritative for |
|---|---|
| [BUSINESS_MODEL](02-business/BUSINESS_MODEL.md) | Revenue streams and funds-flow options |
| [MANAGEMENT_PROPOSAL](02-business/MANAGEMENT_PROPOSAL.md) | Summary case for SyncScore management |
| [FINANCIAL_MODEL](02-business/FINANCIAL_MODEL.md) | Illustrative three-year model and its checks |
| [MARKET_ANALYSIS](02-business/MARKET_ANALYSIS.md) | Segments and research plan |
| [PRICING_STRATEGY](02-business/PRICING_STRATEGY.md) | Illustrative plans and pricing rules |
| [GO_TO_MARKET](02-business/GO_TO_MARKET.md) | Pilot and launch approach |

## 03 Brand and design

| Document | Authoritative for |
|---|---|
| [BRAND_GUIDELINES](03-brand-and-design/BRAND_GUIDELINES.md) | Name, slogan, logo rules, voice |
| [DESIGN_SYSTEM](03-brand-and-design/DESIGN_SYSTEM.md) | Components and theming |
| [DESIGN_TOKENS](03-brand-and-design/DESIGN_TOKENS.md) | Colour, type and spacing values; contrast results |
| [EVENT_DESIGN_STUDIO](03-brand-and-design/EVENT_DESIGN_STUDIO.md) | Patterns for organizer designs: surfaces, QR codes, logos, colour and type |
| [RESPONSIVE_DESIGN](03-brand-and-design/RESPONSIVE_DESIGN.md) | Layout rules and responsive acceptance criteria |
| [ACCESSIBILITY](03-brand-and-design/ACCESSIBILITY.md) | WCAG 2.2 AA criteria |
| [BRAND_ASSET_REGISTER](03-brand-and-design/BRAND_ASSET_REGISTER.md) | Assets held and missing |

## 04 Architecture

| Document | Authoritative for |
|---|---|
| [SYSTEM_ARCHITECTURE](04-architecture/SYSTEM_ARCHITECTURE.md) | Overall structure and runtime components |
| [TECHNOLOGY_STACK](04-architecture/TECHNOLOGY_STACK.md) | Core stack and evaluated libraries |
| [APPLICATION_STRUCTURE](04-architecture/APPLICATION_STRUCTURE.md) | Repository and code layout |
| [DATABASE_ARCHITECTURE](04-architecture/DATABASE_ARCHITECTURE.md) | Conventions, concurrency, migrations |
| [DATA_DICTIONARY](04-architecture/DATA_DICTIONARY.md) | Entities and states |
| [API_STANDARDS](04-architecture/API_STANDARDS.md) | API conventions |
| [MULTI_TENANCY](04-architecture/MULTI_TENANCY.md) | Tenant isolation |
| [INTEGRATION_ARCHITECTURE](04-architecture/INTEGRATION_ARCHITECTURE.md) | External providers and webhooks |
| [PWA_STRATEGY](04-architecture/PWA_STRATEGY.md) | Installable apps, service worker rules, camera |
| [GLOBALIZATION](04-architecture/GLOBALIZATION.md) | Currency, locale, time, market rules |

## 05 Functional modules

Start at the [module documentation guide](05-functional-modules/README.md), which lists every specification and the template.

## 06 Security and compliance

| Document | Authoritative for |
|---|---|
| [SECURITY_ARCHITECTURE](06-security-and-compliance/SECURITY_ARCHITECTURE.md) | Controls and acceptance criteria |
| [THREAT_MODEL](06-security-and-compliance/THREAT_MODEL.md) | Threats, mitigations, verification |
| [ROLES_AND_PERMISSIONS](06-security-and-compliance/ROLES_AND_PERMISSIONS.md) | Roles and permission model |
| [DATA_PRIVACY](06-security-and-compliance/DATA_PRIVACY.md) | Personal data handling |
| [COMPLIANCE_REGISTER](06-security-and-compliance/COMPLIANCE_REGISTER.md) | Legal items needing professional validation |
| [INCIDENT_MANAGEMENT](06-security-and-compliance/INCIDENT_MANAGEMENT.md) | Incident response |

## 07 Development

| Document | Authoritative for |
|---|---|
| [DEVELOPMENT_ROADMAP](07-development/DEVELOPMENT_ROADMAP.md) | Phases, dependencies, sequencing |
| [PHASE_01_PLAN](07-development/PHASE_01_PLAN.md) | Phase 01, approved |
| [PHASE_02_PLAN](07-development/PHASE_02_PLAN.md) | Phase 02: plan and amendment |
| [PHASE_02_REPORT](07-development/PHASE_02_REPORT.md) | Phase 02: results, gaps and screenshots |
| [PHASE_03_PLAN](07-development/PHASE_03_PLAN.md) | Current phase |
| [PHASE_04_PLAN](07-development/PHASE_04_PLAN.md) | Phase 04: approved, not started |
| [ENGINEERING_STANDARDS](07-development/ENGINEERING_STANDARDS.md) | Code standards |
| [DEVELOPMENT_WORKFLOW](07-development/DEVELOPMENT_WORKFLOW.md) | The 16-step workflow |
| [GIT_WORKFLOW](07-development/GIT_WORKFLOW.md) | Branches, commits, protection |
| [DEPENDENCY_POLICY](07-development/DEPENDENCY_POLICY.md) | Adopting libraries |
| [DEFINITION_OF_DONE](07-development/DEFINITION_OF_DONE.md) | Quality gates |

## 08 Quality assurance

| Document | Authoritative for |
|---|---|
| [QA_STRATEGY](08-quality-assurance/QA_STRATEGY.md) | Test levels and tooling |
| [TEST_PLAN](08-quality-assurance/TEST_PLAN.md) | Critical test scenarios by phase |
| [RESPONSIVE_TEST_MATRIX](08-quality-assurance/RESPONSIVE_TEST_MATRIX.md) | Widths, devices, checks |
| [SECURITY_TEST_PLAN](08-quality-assurance/SECURITY_TEST_PLAN.md) | Security verification |
| [UAT_ACCEPTANCE_CRITERIA](08-quality-assurance/UAT_ACCEPTANCE_CRITERIA.md) | User acceptance |
| [BUG_REGISTER](08-quality-assurance/BUG_REGISTER.md) | Defects |
| [REGRESSION_TEST_REGISTER](08-quality-assurance/REGRESSION_TEST_REGISTER.md) | Permanent regression checks |

## 09 Infrastructure

| Document | Authoritative for |
|---|---|
| [ENVIRONMENT_STRATEGY](09-infrastructure/ENVIRONMENT_STRATEGY.md) | Environments and configuration |
| [RAILWAY_DEPLOYMENT](09-infrastructure/RAILWAY_DEPLOYMENT.md) | Hosting design and constraints |
| [CI_CD_STRATEGY](09-infrastructure/CI_CD_STRATEGY.md) | Pipelines |
| [OBSERVABILITY](09-infrastructure/OBSERVABILITY.md) | Logs, metrics, alerts |
| [BACKUP_AND_RECOVERY](09-infrastructure/BACKUP_AND_RECOVERY.md) | Recovery targets and drills |
| [RELEASE_MANAGEMENT](09-infrastructure/RELEASE_MANAGEMENT.md) | Versioning, release, rollback |

## 10 Project governance

| Document | Authoritative for |
|---|---|
| [PROJECT_STATUS](10-project-governance/PROJECT_STATUS.md) | Where the project stands |
| [SESSION_HANDOVER](10-project-governance/SESSION_HANDOVER.md) | What the next session needs |
| [DECISION_LOG](10-project-governance/DECISION_LOG.md) | Decisions made and pending |
| [PROMPT_REGISTER](10-project-governance/PROMPT_REGISTER.md) | Development prompts by reference, and where each section is handled |
| [RISK_REGISTER](10-project-governance/RISK_REGISTER.md) | Risks |
| [GAP_REGISTER](10-project-governance/GAP_REGISTER.md) | Missing information |
| [DEPENDENCY_REGISTER](10-project-governance/DEPENDENCY_REGISTER.md) | External dependencies |
| [REQUIREMENTS_TRACEABILITY](10-project-governance/REQUIREMENTS_TRACEABILITY.md) | Requirement to evidence mapping, sources |
| [TECHNICAL_DEBT_REGISTER](10-project-governance/TECHNICAL_DEBT_REGISTER.md) | Accepted shortcuts |
| [Architecture decision records](adr/README.md) | ADR process and queue |
