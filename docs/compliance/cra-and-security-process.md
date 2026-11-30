# Cyber Resilience Act and security process

Regulation (EU) 2024/2847 (CRA), in force since 10 December 2024. Engineering analysis, not legal advice. Related: [SECURITY.md](../../SECURITY.md), [security](../technical/security.md), [build-and-release](../technical/build-and-release.md).

## Timeline (Art. 71)

| Date | What applies |
|---|---|
| 10 Dec 2024 | Entry into force |
| 11 Jun 2026 | Provisions on notification of conformity assessment bodies |
| **11 Sep 2026** | **Manufacturers' reporting obligations (Art. 14)**: already applicable at the date of this document |
| **11 Dec 2027** | All other obligations (Art. 13, Annexes I and VII, conformity assessment, CE marking) |

Products placed on the market before 11 Dec 2027 are in scope of the full regime only if they undergo a substantial modification afterwards; Art. 14 reporting nevertheless covers all products with digital elements placed on the market, including earlier ones.

## Scope and role

- PocketPharma is a "product with digital elements" (software placed on the market) and the publisher is the **manufacturer** (Art. 3, Art. 13).
- *Judgment call:* the CRA applies to products made available "in the course of a commercial activity". A free app from a company that sells nothing in-app may or may not qualify; plan as if in scope (the cost is low because the controls are good practice anyway).
- Category: not in Annex III (important) or Annex IV (critical); expected conformity route is **internal control (Module A)** with technical documentation (Annex VII) and an EU declaration of conformity and CE marking from 11 Dec 2027.
- If the product were qualified as a medical device under the MDR it would be excluded from the CRA (Art. 2(2)(a)): see [mdr-intended-purpose](mdr-intended-purpose.md).

## Reporting obligations (Art. 14) already in force

For an **actively exploited vulnerability** or a **severe incident** affecting security of the product, the manufacturer must notify the CSIRT designated as coordinator and ENISA via the single reporting platform:

| Step | Deadline |
|---|---|
| Early warning | within 24 hours of becoming aware |
| Vulnerability notification | within 72 hours |
| Final report | within 14 days after a corrective measure is available (vulnerability) / within one month of the notification (incident) |

Internal runbook: a named security contact, a template for each step, and a decision log. Users are informed of the vulnerability and of mitigations without undue delay (Art. 14(8)).

## Essential requirements (Annex I) mapped to the project

| Requirement | Status in PocketPharma |
|---|---|
| Secure by design and default; minimal attack surface | No server, no account, no analytics; encryption at rest; map opt-in |
| Protection of confidentiality (encryption of data at rest) | Argon2id + XChaCha20-Poly1305 ([security](../technical/security.md)) |
| Integrity; data minimisation | AEAD; only needed data |
| Security updates, automatic by default, free of charge | Desktop signed updater; Play and App Store; web service worker |
| No known exploitable vulnerabilities at release | Dependency audit in CI (`cargo audit` / `cargo deny`), fix before tag |
| Secure default configuration; ability to reset | Erase everything; auto-lock default 5 min |
| Vulnerability handling (Part II) | See below |

## Vulnerability handling (Annex I Part II)

1. **Intake**: private reports through GitHub Security Advisories ([SECURITY.md](../../SECURITY.md)); 90-day coordinated disclosure.
2. **Triage** within 5 working days; severity with CVSS; reproduce on supported branches (current and previous stable).
3. **Fix** on the oldest affected stable branch, `[SEC]` commit, forward-port ([git-workflow](../technical/git-workflow.md)).
4. **Release** a patch version through the normal pipeline; signed.
5. **Publish** a security advisory (GitHub Advisory, CVE where applicable) after the fix is available; credit reporters.
6. **Report** under Art. 14 if actively exploited.
7. **Retrospective**: add a regression test; update the threat model.

## SBOM

Annex I Part II(1) requires documenting components, including an SBOM in a commonly used machine-readable format covering at least top-level dependencies. The project generates **one SBOM per release** in CI (for example CycloneDX from `Cargo.lock` and `package-lock.json`) and attaches it to the GitHub Release. Keep the SBOM for the support period.

## Support period and records

- Support period: at least **five years**, unless the product is expected to be used for a shorter time (Art. 13(8)). State it in `SECURITY.md` and the store listing. Stable branches in support receive security patches.
- Technical documentation and the declaration of conformity are kept for at least **ten years** after placing on the market or for the support period, whichever is longer (Art. 13(13)).
- Provide users with the manufacturer's contact point for vulnerability reports and instructions for secure use.

## Signed updates and supply chain

- Desktop updater artefacts are signed (`TAURI_SIGNING_PRIVATE_KEY`); the public key is embedded; unsigned or invalid artefacts are rejected.
- Android release is signed through Play App Signing; iOS by Apple.
- Pin GitHub Actions to commit SHAs, least-privilege tokens, protected release environment, 2FA for maintainers, reviews for `crypto.rs`, `share.rs`, Tauri capabilities.
- Dependencies: `Cargo.lock` committed; review new crates; license check in `THIRD_PARTY_NOTICES.md`.

## Related: Product Liability Directive

Directive (EU) 2024/2853 extends strict liability to software and applies to products placed on the market after **9 December 2026**. Keep security-update policy, documentation and the disclaimers consistent with it.
