# Self-medication knowledge base

Sources: `crates/pp-core/data/kb.json` (data), `crates/pp-core/src/kb.rs` (logic). Regulatory context and the open risk are in [mdr-intended-purpose](../compliance/mdr-intended-purpose.md). Read it before changing this file.

Weight-based dosing, interaction rules and their plain-language texts (separate data files, with sources and caveats) are documented in [clinical-data](clinical-data.md).

The helper gives **general information**: it lists active ingredients that public leaflets of non-prescription products mention for a symptom, filters them by age and declared conditions, shows warnings and red flags. It does not diagnose, rank by efficacy, or compute a dose for a person.

## Structure of `kb.json`

```json
{
  "_source": "Curated from EU/BE/FR public patient leaflets ...",
  "symptoms":    [ { "id": "fever", "ingredients": ["paracetamol", "ibuprofen"], "emergency": false } ],
  "ingredients": [ { "id": "paracetamol", "aliases": ["doliprane", "dafalgan"], "atc": "N02BE01",
                     "min_age": 0, "max_daily_mg_adult": 3000,
                     "warnings": ["liver_max_dose"], "avoid_if": ["liver_disease", "alcohol"] } ],
  "conditions":  ["pregnancy", "child", "liver_disease", "..."]
}
```

| Field | Meaning |
|---|---|
| `symptoms[].id` | Stable id; also the i18n key suffix |
| `symptoms[].ingredients` | Ingredient ids, in presentation order |
| `symptoms[].emergency` | `true` means: show only "call 112", no suggestion. Invariant: `emergency` is true exactly when `ingredients` is empty |
| `ingredients[].id` | Stable id (snake_case). Also matched against item ingredient names (`_` replaced by space) |
| `ingredients[].aliases` | Lower-case brand and language variants used to recognise cabinet items (accent-folded substring match on name + ingredients) |
| `atc` | ATC code, empty for non-drug items (honey) |
| `min_age` | Minimum age in years; a younger person gets `min_age` in `blocked_by` |
| `max_daily_mg_adult` | Used by the mg/24 h alert and displayed; `null` when not applicable (topicals, lozenges) |
| `warnings[]` | Keys, text in `warn.<key>` |
| `avoid_if[]` | Condition ids that block the suggestion. Must be in `conditions` |
| `conditions[]` | Declarable conditions. `child` (age < 16) and `asthma_nsaid` (derived from `asthma`) are derived and hidden from the user list (`Kb::user_conditions`) |

## How `advise()` works

1. Collect ingredients of all selected symptoms. If any symptom is an emergency, return `emergency = true` and no suggestions.
2. Order ingredients by the number of selected symptoms they serve.
3. For each ingredient: `blocked_by` = `avoid_if` entries that apply to the situation (age and conditions) plus `min_age` if the person is too young; `in_stock` = cabinet items that are not expired, have quantity > 0 and contain the ingredient.
4. Sort: not blocked first, then in stock first.

Blocked ingredients are still shown, with the reason, rather than hidden, so the user understands why.

## Required i18n keys

Every id added to `kb.json` needs English text (and the six other languages; see [i18n](i18n.md)). The unit test `kb_is_consistent` fails otherwise.

| Key | Used for |
|---|---|
| `sym.<id>` | Symptom label |
| `sym.<id>.keywords` | Search synonyms (space separated, free text) |
| `sym.<id>.red_flags` | Signs that mean "see a professional" for this symptom (also required for emergency symptoms) |
| `ing.<id>` | Ingredient display name / short description |
| `warn.<key>` | One entry per distinct key in any `warnings` array |
| `cond.<key>` | One entry per entry in `conditions` |

Symptom search (`search_symptoms`) matches the folded query against the label, keywords in the user's language and the English label.

## Adding a symptom

1. Check it is minor, self-limiting and covered by non-prescription products. Anything that can signal a serious condition belongs in `emergency` or is out of scope.
2. Add `{ "id": "...", "ingredients": [...], "emergency": false }` to `symptoms`.
3. Add `sym.<id>`, `sym.<id>.keywords`, `sym.<id>.red_flags` in all 7 locale files.
4. `cargo test -p pp-core` (consistency and parity).
5. Document the sources and reviewer in the pull request.

## Adding an ingredient

1. Add the object to `ingredients` with a justified `min_age`, `max_daily_mg_adult` and `avoid_if` taken from the product information (SmPC section 4.2/4.3/4.4) of non-prescription products.
2. Reuse existing `warnings`/`conditions` where possible; new keys need `warn.<key>` / `cond.<key>` in all locales.
3. Add brand aliases in the markets served (FR, BE, ES, IT, NL, DE, PT). Short or common words are risky (they match any item containing the substring); prefer distinctive names.
4. Reference it from the relevant symptoms and add `ing.<id>`.
5. Run tests.

## Sources

The `_source` field states: public patient leaflets and SmPC section 4 of non-prescription products, checked against EMA product information, FAMHP/AFMPS notices, the ANSM list "medicaments en acces direct" and the BCFI/CBIP repertory. Record in the pull request the exact documents and dates used for each change.

## Review process

- Every change to `kb.json` or its `warn.*`, `cond.*`, `sym.*` texts is reviewed by a **healthcare professional** (pharmacist or physician) in addition to a code review; record the reviewer's name and date in the pull request description.
- Translations of safety texts are reviewed by a native speaker with a health background, not machine-only.
- Re-review the whole knowledge base at least yearly and whenever a regulator issues a safety communication on an included ingredient (for example paracetamol maximum dose, NSAIDs in pregnancy, dextromethorphan in children).
- Keep the list short. Every added ingredient increases the clinical-claim surface (see the MDR document).

## Known limitations

- `max_daily_mg_adult` values are single adult maxima for self-medication. They are not individualised (weight, renal function, duration).
- Aliases are substring matches on text; an item named unusually may not be recognised.
- The mg alert treats people without a birth date as adults, and applies from age 12 while the `child` condition uses 16.
