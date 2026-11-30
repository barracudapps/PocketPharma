# Security policy

## Supported versions

Security fixes are provided for the current stable branch and the previous one. Each release is supported for at least five years from its release date, subject to the Cyber Resilience Act support-period rules ([docs/compliance/cra-and-security-process.md](docs/compliance/cra-and-security-process.md)).

| Version | Supported |
|---|---|
| 1.0.x | Yes |
| Development (`main`) | Best effort, not for production |
| Prototype versions before 1.0 (Flutter) | No |

## Reporting a vulnerability

Please **do not open a public issue**. Report privately with **GitHub Security Advisories**: *Security* tab of the repository, *Report a vulnerability*.

Include: affected version and platform, description and impact, steps or proof of concept, and whether the issue is already public. Do not include real personal or health data.

What to expect:

| Step | Target |
|---|---|
| Acknowledgement | 5 working days |
| Initial assessment and severity (CVSS) | 10 working days |
| Fix and patch release | Depending on severity; critical issues first |
| Advisory and credit | After the fix is available |

## Coordinated disclosure

We follow a **90-day** disclosure policy: details are published when a fix is released or 90 days after the report, whichever comes first, unless both parties agree on another date. If a vulnerability is being actively exploited, we may publish earlier and are required to notify the competent authorities within the deadlines of Regulation (EU) 2024/2847 Art. 14.

## Scope

In scope: encryption and key handling, share-code and transfer parsing, the Tauri bridge, the updater, the web build and service worker, dependencies, and data leaks (including through notifications, logs or backups).

Out of scope: attacks needing a rooted or jailbroken device or physical memory access while unlocked; brute-force of a weak user PIN with a copy of the vault file (documented limit, see [docs/technical/security.md](docs/technical/security.md)); social engineering; denial of service by sending oversized codes to oneself; findings in third-party map services.

## Safe harbour

Good-faith research that respects this policy, avoids accessing other people's data and gives us time to fix will not be pursued legally.

## Verifying releases

Desktop updates are signed; the updater verifies the signature with the public key embedded in the app. Each release ships an SBOM.
