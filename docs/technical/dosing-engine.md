# Dosing and interaction engine

Sources: `crates/pp-core/src/{dosing,interactions,history}.rs`, data in `crates/pp-core/data/{dosing,interactions}.json`, texts in `clinical_texts.json` (merged into the locales). The data and how it was transcribed are described in [clinical-data](clinical-data.md); this page describes what the **code** does with it.

**Regulatory status.** These functions compute a dose from a weight and raise interaction alerts for one person. The owner accepted that this makes PocketPharma medical-device software (MDR class IIa, Rule 11). See [mdr-intended-purpose](../compliance/mdr-intended-purpose.md): until the conformity assessment is done, a release that contains them must not carry the "not a medical device" statements.

## Principles

1. **Refuse rather than guess.** `dosing::Refusal` lists every reason for giving no dose (no data, combination product, unsupported form, unknown strength, weight missing / undated / outdated, birth date needed, below minimum age or weight, above maximum weight, no rule for this weight, dose smaller than the smallest measurable amount, declared condition). Each has a locale key `dose.refuse.*` and a plain-language message. The UI shows it instead of a figure.
2. **Never round up.** Doses are cut down to 0.5 tablet / 0.5 ml (liquids) or whole units (capsule, sachet, suppository, lozenge); maximum mg per day is cut down to whole mg; displayed numbers are cut, not rounded.
3. **Explain.** `DoseAdvice.explanation` holds the weight and its date, the age, the rule used (per kg, band, adult), the limits that lowered the result, the notes, the source text and URL. The medicine sheet shows them under "How this was calculated".
4. **Warn, do not block.** Alerts and checks inform; the user can always record an intake or save a treatment. The only extra step is a confirmation when a treatment is flagged "contraindicated".

## Inputs

* **Weight**: the latest dated weight on or before the reference day (`Person::weight_on`). It must be at most **3 months** old for a child (under 12, or birth date unknown and under 50 kg) and **12 months** for an adult. A legacy weight without a date is refused (`WeightUndated`).
* **Age** from the birth date, in months. A rule with `applies.min_age_months`, or an adult block with `from_age_years`, needs the birth date.
* **Strength per unit** (`unit_strength`): `strength_mg` or the strength text for tablets and similar; for syrups only the text "120 mg/5 ml" style is accepted (`parse_mg_per_ml`), and a contradicting `strength_mg` is refused. Creams, drops, sprays, patches... are refused (`UnsupportedForm`).
* **Ingredient**: one knowledge-base ingredient (or a declared name known to the dosing data). Two or more active ingredients: `CombinationProduct`.
* **Route**: the entry of `dosing.json` whose `route` matches the form (`route_of`: suppository -> `rectal`, everything else -> `oral`).
* **Declared conditions**: pregnancy (trimester from the due date, unknown = strictest), breastfeeding, kidney and liver impairment.

## Choosing the rule

1. Conditions first (`condition_hits`). Explicit notes of the data of the form `"<condition>:<effect>"` (conditions `pregnancy`, `pregnancy_t1..t3`, `breastfeeding`, `kidney_mild|moderate|severe`, `liver_...`, the declared level **or worse**; effects `caution`, `avoid`, `contraindicated`), or objects `{when, effect, text_key}`, plus the rules implied by the knowledge base's `avoid_if` (pregnancy -> avoid; kidney or liver disease -> caution when mild, avoid from moderate). `avoid` and `contraindicated` refuse the dose; `caution` computes it with a warning.
2. Weight, age, `applies` (minimum weight and age always; **maximum weight only for the child rules**, the adult block takes over above it).
3. **Adult** block when the weight is `>= from_weight_kg` (`>` with `from_weight_exclusive`, default 50 kg) and the age is `>= from_age_years` when present (a missing birth date is then refused). Otherwise:
4. A **band** with `min_kg <= weight <= max_kg` (`min_kg_exclusive` / `max_kg_exclusive` make an end strict). A weight below every band falls back to the per-kg calculation; a weight between or above bands has no rule (`NoRuleForWeight`, "ask a pharmacist").
5. **Per kg**: `dose_mg_per_kg` (upper) and `dose_mg_per_kg_min` (lower) times the weight. A `per_kg` block without `dose_mg_per_kg` is a ceiling only: it never produces a dose but still bounds bands.

The per-kg block's `max_single_mg_cap`, `max_mg_per_kg_day` and `max_mg_day_cap` also bound a band.

## Daily limit: the stricter wins

For a band or a per-kg dose, the number of doses per day is the smallest of the data's `max_per_day` / `max_doses_per_day`, `24 / interval`, and `floor(daily mg limit / dose)`; the daily mg limit is then lowered to that number of doses times the dose. Example: ibuprofen 29 kg, band 300 mg x 3 = 900 mg but the per-kg ceiling is 870 mg: 2 doses, 600 mg. Rectal paracetamol at 5 kg: 3 suppositories, not 4. The adult block keeps its own `max_mg_day`; `max_doses_per_day_at_dose_max` is shown as "at the highest dose".

## Checks built on the limits

| Function | Use |
|---|---|
| `dose_for(person, item, day)` | The "Dose for <person>" card. |
| `check_regimen(person, item, dose, frequency, day)` | Treatment form: dose above the maximum, too many doses per day, daily mg over the limit, interval shorter than the minimum. |
| `intake_issues(vault, person, item, amount, at)` | Before recording an intake: too soon after the previous dose, above the single maximum, would exceed the daily maximum (a confirmation dialog, never a block). |
| `alerts::clinical_alerts` | Interaction between two running regimens (and condition conflicts); a child above the weight-based daily maximum in 24 h; a dose given before the minimum interval (last 24 h). Only when the limits can be computed. |
| `history::entries` | Intake history with the interval since the previous dose and the flags late (> 2 h after the slot), too soon, over the maximum; `history::csv` exports it. |

## Interactions

`interactions::findings(vault, person, day, candidate, exclude_regimen)` checks the **running** regimens of one person (and optionally a candidate medicine against them). A medicine (`Drug`) matches a class when it is not vetoed (`atc_excludes` against its ATC codes, `name_excludes` as substrings of its folded name) and either an ATC prefix matches the ATC code of its knowledge-base ingredient, or a folded name of the class is a substring of its folded name or ingredients. `ingredient:<id>` rules match the knowledge-base id. A class of kind `substance_not_medicine` (alcohol) matches only the person's declared condition of the same id. A rule never pairs a product with itself; `duplicate` rules need two different products; two products with the same ingredient and no duplicate rule give the generic `ia.same_ingredient`. A rule with `also` fires only when three different medicines match its three references (the pairwise rules still fire). Severity order: contraindicated > avoid > duplicate > caution; the alert mapping is contraindicated -> critical, avoid and duplicate -> warning, caution -> info.

Alert ids: `ix:<person>:<regimen a>:<regimen b>:<rule>`, `cond:<person>:<regimen>:<condition>`, `maxkg:<person>:<ingredient>:<day>`, `toosoon:<person>:<ingredient>:<time>`.

## Tests

`cargo test -p pp-core` covers: exact band and weight edges (inclusive, exclusive, gaps), the 50 kg adult switch, caps, rounding down, weight freshness (3 / 12 months, leap day), minimum age, pregnancy by trimester, kidney and liver levels, the stricter daily limit, route selection, unit parsing, the interval and daily checks, interaction matching (accents, ATC, vetoes, substances, triples) and the real data files (every entry computes for a typical weight, every rule resolves to a known ingredient or class, every note and text exists in the 7 languages).
