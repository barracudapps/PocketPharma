# Git workflow (Odoo style)

PocketPharma uses Git the way Odoo does for its technical documentation and code: stable version branches, a development branch, forward-ported fixes, explicit commit tags, release tags, and documentation versioned next to the code.

## Branches

| Branch | Role |
|---|---|
| `main` | Development of the next version (the "master"). Receives new features and all forward-ported fixes. |
| `1.0`, `1.1`, ... | **Stable version branches.** One per minor series. Only fixes, translations, data refreshes and security patches; no features, no schema-breaking changes. |
| `<version>-<topic>-<initials>` | Short-lived working branches, e.g. `1.0-fix-merge-batch-ab`, `main-add-nl-guide-ab`. The prefix tells which branch to target. |

Rules:

- Target the **oldest stable branch that contains the bug**. Never fix a bug only on `main` if it exists in a released series.
- A branch is cut from `main` when a version is feature-complete (`1.1` from `main`); `main` then becomes the next version.
- Direct pushes to `main` and stable branches are disabled; changes arrive through reviewed pull requests, squashed or rebased so that each commit follows the message convention.

## Documentation per version

`docs/` lives in the repository and is branched with the code. The `1.0` branch carries the documentation of 1.0, `main` carries the documentation of the development version. A fix to behaviour includes its documentation change in the same commit or pull request (scope `docs` for pure documentation commits). The same forward-port rule applies to documentation.

## Commit messages

```
[TAG] scope: short summary in the imperative, 50 to 72 characters

Body: explain WHY, not just what. State the problem (before), the
change (after), and any trade-off. Wrap at 72-80 columns.

Reference tickets: fixes #123 / closes #124.
```

### Tags

| Tag | Use |
|---|---|
| `[FIX]` | Bug fix |
| `[REF]` | Refactoring without behaviour change |
| `[ADD]` | New feature, file, crate, document |
| `[REM]` | Removal of dead code, file or feature |
| `[REV]` | Revert; body names the reverted commit and why |
| `[MOV]` | Move or rename files, no content change |
| `[REL]` | Release commit (version bump, changelog) |
| `[IMP]` | Improvement of an existing feature |
| `[MERGE]` | Forward-port merge or integration merge |
| `[CLA]` | Contributor licence agreement signatures |
| `[I18N]` | Translation and locale file updates |
| `[PERF]` | Performance improvement |
| `[SEC]` | Security fix; apply the disclosure process of [SECURITY.md](../../SECURITY.md) before publishing details |

### Scopes

Crate or area names: `core`, `ui`, `tauri`, `ci`, `docs`, `i18n`, `catalogue`, `store`. For a finer scope use the module: `core/merge`, `core/crypto`.

### Examples

```
[FIX] core/merge: keep local photos when overwriting with incoming item

Overwrite replaced the whole local item, so a photo taken on this
device disappeared if the incoming copy (a PPH1 share strips photos)
had none. Fall back to the local attachment ids after the replace.

Fixes #42
```

```
[ADD] core: weekly frequency with ISO weekdays

Treatments such as "Monday and Thursday" could only be expressed as
"as needed". Add Frequency::Weekly and expand it in schedule::times_on.
Vault.schema is unchanged: the enum is internally tagged and old
vaults never contain the new variant.
```

```
[I18N] i18n: add Portuguese strings for self-medication warnings
```

```
[REL] 1.0.1
```

```
[SEC] core/crypto: raise default Argon2id memory to 64 MiB for new vaults

The KDF parameters are stored in the envelope, so existing vaults keep
opening with their own parameters and are upgraded on next PIN change.
```

```
[MERGE] forward-port 1.0 up to 1.1
```

Do not write "WIP", "fix stuff" or "update". A reader of `git log --oneline` should understand the change; a reader of the body should understand the reason.

## Pull requests

- One topic per pull request; title is the commit subject.
- Description: why, how it was tested, screenshots for UI, documentation updated, i18n keys present in all 7 files.
- A change touching `kb.json`, `warn.*`, `cond.*` or `sym.*` needs a health-professional review recorded in the description ([self-medication-kb](self-medication-kb.md)).
- A change touching `crypto.rs`, `share.rs` or the Tauri bridge needs a second reviewer.

## Forward-port

Fixes flow **up**: `1.0` to `1.1` to ... to `main`. Never down.

```mermaid
gitGraph
  commit id: "main dev"
  branch "1.0"
  commit id: "[REL] 1.0.0" tag: "v1.0.0"
  checkout main
  commit id: "[ADD] feature for 1.1"
  checkout "1.0"
  commit id: "[FIX] core: bug"
  commit id: "[REL] 1.0.1" tag: "v1.0.1"
  checkout main
  merge "1.0" id: "[MERGE] forward-port 1.0"
```

Procedure:

1. Fix on the oldest affected stable branch (`1.0`), with its test.
2. Release if needed (`[REL]`, tag `v1.0.1`).
3. Merge `1.0` into `1.1` with a merge commit `[MERGE] forward-port 1.0 up to 1.1`; resolve conflicts keeping the newer branch's structure. Then `1.1` into the next, finally into `main`.
4. Run the tests on each target branch. If the code diverged so much that the fix no longer applies, adapt it in the merge commit and explain why in its body.
5. Never cherry-pick down; never merge `main` into a stable branch.

## Release tags

- Annotated, signed tags `vX.Y.Z` on the stable branch, e.g. `v1.0.0`, `v1.0.1`, `v1.1.0`.
- The `[REL]` commit is the last commit before the tag: version bump through `scripts/bump-version.sh`, `CHANGELOG.md` section dated.
- Pushing the tag triggers the release pipeline ([build-and-release](build-and-release.md)). Tags are never moved; a faulty release is superseded by a new patch version.
- Minor versions (`1.1.0`) are tagged on a new stable branch `1.1` cut from `main`. Patch versions are tagged on the existing stable branch.

## Versioning

`MAJOR.MINOR.PATCH`. MAJOR: incompatible vault schema or share-code change without migration. MINOR: backwards-compatible features. PATCH: fixes. A change to a share-code prefix (`PPA1` to `PPA2`) is a deliberate, documented decision: old versions must still read old codes ([sharing-protocols](sharing-protocols.md)).

## Hooks and CI

CI should run on every pull request: format, clippy, tests (including i18n parity), and a commit-message check for the `[TAG] scope: summary` pattern. Keep the regular expression in one place in `.github/` and mirror it in [CONTRIBUTING](../../CONTRIBUTING.md).
