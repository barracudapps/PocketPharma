# Contributing to PocketPharma

The source is publicly visible but proprietary (see LICENSE). Contributions are accepted only from people authorised by BarracudApps; by contributing you assign the rights on your contribution to BarracudApps. Scope is defined by [docs/PRODUCT_SPEC.md](docs/PRODUCT_SPEC.md): a change that adds a feature outside it needs a specification change first.

## Setup

```bash
rustup target add wasm32-unknown-unknown
cargo install trunk
npm install
cargo test -p pp-core          # domain tests
cd crates/pp-ui && trunk serve # web UI
npm run tauri dev              # desktop app
```

Android and release details: [docs/technical/build-and-release.md](docs/technical/build-and-release.md). Architecture: [docs/technical/architecture.md](docs/technical/architecture.md).

## Branch model

Odoo style. `main` is the development branch; `1.0`, `1.1`, ... are stable version branches that receive only fixes. Fix on the **oldest affected stable branch**, then forward-port upwards with a merge. Work in short-lived branches named `<target>-<kind>-<topic>-<initials>`, for example `1.0-fix-merge-photos-ab`. Full rules: [docs/technical/git-workflow.md](docs/technical/git-workflow.md).

## Commit messages

```
[TAG] scope: short summary in the imperative

Body explaining WHY: the problem, the change, trade-offs.
```

| Tag | Use |
|---|---|
| `[FIX]` | Bug fix |
| `[REF]` | Refactoring, no behaviour change |
| `[ADD]` | New feature or file |
| `[REM]` | Removal |
| `[REV]` | Revert |
| `[MOV]` | Move or rename |
| `[REL]` | Release (version bump) |
| `[IMP]` | Improvement of an existing feature |
| `[MERGE]` | Forward-port or integration merge |
| `[CLA]` | Contributor agreement |
| `[I18N]` | Translations |
| `[PERF]` | Performance |
| `[SEC]` | Security fix |

Scopes: `core`, `ui`, `tauri`, `ci`, `docs`, `i18n`, `catalogue`, `store` (or `core/merge`-style submodule). CI checks `^\[(FIX|REF|ADD|REM|REV|MOV|REL|IMP|MERGE|CLA|I18N|PERF|SEC)\] [a-z0-9/_-]+: .+`.

## Rules

1. **Tests.** Every change to `pp-core` comes with a unit test. Run `cargo fmt --all`, `cargo clippy --workspace --all-targets -- -D warnings` and `cargo test --workspace` before pushing.
2. **i18n.** Every new key goes in **all 7 files** (`crates/pp-core/locales/{fr,nl,en,de,it,pt,es}.json`), English first, placeholders `{name}` unchanged. The parity tests fail otherwise. See [docs/technical/i18n.md](docs/technical/i18n.md).
3. **Safety content.** Changes to `crates/pp-core/data/kb.json` or to `warn.*`, `cond.*`, `sym.*` texts require review by a health professional; cite sources in the pull request ([docs/technical/self-medication-kb.md](docs/technical/self-medication-kb.md)).
4. **Privacy.** No analytics, no tracker, no network call beyond those listed in the specification. No logging of vault content. New permissions need a justification in `docs/compliance/eprivacy-and-stores.md`.
5. **Security-sensitive files** (`crypto.rs`, `share.rs`, Tauri commands and capabilities) need two reviewers. Do not change crypto parameters without updating [docs/technical/security.md](docs/technical/security.md).
6. **Documentation.** Update `docs/` in the same pull request as the behaviour change; the doc tree is versioned with the branch.
7. **Claims.** Do not add wording that suggests diagnosis, treatment recommendation or "safe" use ([docs/compliance/mdr-intended-purpose.md](docs/compliance/mdr-intended-purpose.md)).
8. **Dependencies.** Prefer none; justify new crates, check their licence, update `THIRD_PARTY_NOTICES.md`.
9. **Accessibility.** UI changes meet the checklist in [docs/compliance/accessibility.md](docs/compliance/accessibility.md).
10. **Secrets** never go into the repository. Report accidental commits immediately.

## Pull requests

One topic per PR. The description states why, how it was tested, screenshots for UI, and ticks: tests, docs, i18n (7 files), changelog entry under "Unreleased" for user-visible changes.

## Vulnerabilities

Do not open public issues. See [SECURITY.md](SECURITY.md).
