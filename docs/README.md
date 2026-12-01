# PocketPharma documentation

This tree is versioned with the code: every stable branch (`1.0`, `1.1`, ...) carries the documentation that matches its code, as in `odoo/documentation`. When you read this on `main`, you read the documentation of the development version. See [git-workflow](technical/git-workflow.md).

Scope source of truth: [PRODUCT_SPEC.md](PRODUCT_SPEC.md). If a document contradicts it, the specification wins and the document is a bug.

## Functional (users)

| Document | Language |
|---|---|
| [Guide utilisateur](functional/guide-utilisateur.fr.md) | Français |
| [User guide](functional/user-guide.en.md) | English |

Screenshots referenced by the guides live in `assets/screenshots/` (`onboarding`, `dashboard`, `pharmacy`, `item-edit`, `scan`, `regimen`, `symptoms`, `map`, `contacts`, `share`, `pro-patients`, `settings`).

## Technical (developers, English)

| Document | Content |
|---|---|
| [architecture](technical/architecture.md) | Workspace, WebAssembly core, Tauri bridge, web fallback, diagrams |
| [data-model](technical/data-model.md) | `Vault` and its entities |
| [security](technical/security.md) | Threat model, cryptography, PIN policy, limits |
| [health-integrations](technical/health-integrations.md) | Health Connect / HealthKit plugin, FHIR IPS export and import, consent model, data mapping |
| [sharing-protocols](technical/sharing-protocols.md) | `PPA1` / `PPU1` / `PPH1` / `PPT1` formats, transfer handshake, merge |
| [alerts-and-scheduling](technical/alerts-and-scheduling.md) | Computed alerts, doses, reminders |
| [self-medication-kb](technical/self-medication-kb.md) | Knowledge base structure and review process |
| [dosing-engine](technical/dosing-engine.md) | Weight-based dose calculation, interaction checks, intake history (MDR class IIa functions) |
| [clinical-data](technical/clinical-data.md) | Sources and conventions of `dosing.json` and `interactions.json` |
| [catalogue](technical/catalogue.md) | Official data sources, GS1 parsing, GTIN normalisation |
| [i18n](technical/i18n.md) | Locale catalogues, parity tests, adding a language |
| [build-and-release](technical/build-and-release.md) | Build, release, auto-update, secrets |
| [git-workflow](technical/git-workflow.md) | Odoo-style commits, branches, forward-port, tags |

## Compliance (English)

| Document | Topic |
|---|---|
| [gdpr](compliance/gdpr.md) | Roles, Art. 9 data, privacy by design, DPIA-lite |
| [mdr-intended-purpose](compliance/mdr-intended-purpose.md) | Intended purpose, MDR qualification risk |
| [accessibility](compliance/accessibility.md) | EAA, EN 301 549, WCAG 2.2 AA checklist |
| [cra-and-security-process](compliance/cra-and-security-process.md) | Cyber Resilience Act, SBOM, vulnerability handling |
| [eprivacy-and-stores](compliance/eprivacy-and-stores.md) | ePrivacy, Google Play and App Store declarations |

Compliance documents are engineering analyses, not legal advice. Points marked "judgment call" need review by a qualified lawyer or regulatory consultant before public claims are made.

## Elsewhere in the repository

| Path | Content |
|---|---|
| [`../store/`](../store/) | Store listings and privacy policy texts (must stay consistent with the specification) |
| [`../tools/catalogue-builder/README.md`](../tools/catalogue-builder/README.md) | Building the per-country medicine catalogues |
| [`../CONTRIBUTING.md`](../CONTRIBUTING.md) | Contribution rules |
| [`../SECURITY.md`](../SECURITY.md) | Vulnerability reporting |
| [`../CHANGELOG.md`](../CHANGELOG.md) | Release notes |
| [`../THIRD_PARTY_NOTICES.md`](../THIRD_PARTY_NOTICES.md) | Data and library attributions |
