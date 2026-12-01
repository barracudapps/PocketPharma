# Clinical data: weight-based dosing and interactions

Data files (no app code yet): `crates/pp-core/data/dosing.json`, `crates/pp-core/data/interactions.json`, `crates/pp-core/data/clinical_texts.json`. They extend the knowledge base described in [self-medication-kb](self-medication-kb.md); the ingredient ids are the ids of `kb.json`.

**Regulatory status.** Weight-based dose calculation and interaction alerts go beyond what [mdr-intended-purpose](../compliance/mdr-intended-purpose.md) describes (it lists "no weight-based or individualised dose calculation" and "interaction checks, dose suggestions" as features that likely cross the line). The owner has decided to add them and to accept the MDR class IIa implications (Rule 11). This dataset is therefore written to be auditable, but it does not by itself settle the qualification: the intended-purpose statement, the risk file and the clinical evaluation must be updated before release.

**Pharmacist review required.** Every value was transcribed from the official product information listed below by an AI assistant on 2026-12-01 and has not been reviewed by a pharmacist or physician. A pharmacist (ideally one per launch country) must check the whole dataset, the 7 language texts included, before any release (see [Review process](self-medication-kb.md#review-process)).

## Method

1. Start from the 25 `kb.json` ingredients. Keep an ingredient in `dosing.json` only if an official SmPC/leaflet states a dose by body weight (mg/kg, or bands defined in kg). Age-only dosing is not included.
2. Primary source: the SmPC (EU "RCP", "Fachinformation", "ficha tecnica") of a non-prescription product, section 4.2, with 4.3/4.4 for age/weight limits and maximum doses. National sources used: FAMHP/AFMPS (BE), ANSM/BDPM (FR), AEMPS CIMA (ES), Fachinformation (DE). MHRA/EMC (UK) is a cross-check and, for loratadine only, the primary source (see gaps).
3. Interactions: only what section 4.5 (or 4.3/4.4) of an SmPC states for the kb ingredient, mapped to a drug class by ATC prefix and by INN/brand names. Nothing is inferred from pharmacology; the one class analogy (SNRIs treated like SSRIs for bleeding and serotonin) is marked in the rule.
4. Where national texts differ, the most conservative value is used and the alternative is recorded in each entry's `cross_checks`/`source` and in the table below.
5. Texts are plain-language, one "what can happen" sentence and one "what to do" sentence, in fr, nl, en, de, es, it, pt. They are keyed by `text_key` (`ia.*`) and note key (`dose.*`).

The documents were read on 2026-12-01 ("date checked"). Dates in the table are the revision/approval dates printed in the document.

## Sources: dosing

| Ingredient (route) | URL | Section | Product, country, date of text | Checked |
|---|---|---|---|---|
| paracetamol (oral) | https://app.fagg-afmps.be/pharma-status/api/files/62bc70d21e5c015ab3f13935 | 4.2, 4.4 | Dafalgan Pediatrique 30 mg/ml, BE (FAMHP), approved 10/2025 | 2026-12-01 |
| paracetamol (oral), cross-checks | https://base-donnees-publique.medicaments.gouv.fr/medicament/66477582/extrait | 4.2, 4.4 | Doliprane 2.4% suspension, FR (ANSM), updated 05/10/2026 | 2026-12-01 |
| | https://cima.aemps.es/cima/dochtml/ft/58157/FichaTecnica_58157.html | 4.2 | Efferalgan pediatrico 30 mg/ml, ES (AEMPS), 01/2025 | 2026-12-01 |
| | https://www.medicines.org.uk/emc/product/6634/smpc | 4.2 | Calpol Infant 120 mg/5 ml, UK, 01/09/2026 | 2026-12-01 |
| | https://www.medicines.org.uk/emc/product/5164/smpc | 4.2 | Paracetamol 500 mg tablets, UK, 24/01/2025 | 2026-12-01 |
| paracetamol (rectal) | https://base-donnees-publique.medicaments.gouv.fr/medicament/66057393/extrait | 4.2 | Doliprane 100 mg suppositoire, FR (ANSM), updated 20/06/2025 | 2026-12-01 |
| | https://agence-prd.ansm.sante.fr/php/ecodex/rcp/R0301246.htm | 4.2, 4.4 | same product, older ANSM version, 26/07/2017 | 2026-12-01 |
| ibuprofen (oral) | https://app.fagg-afmps.be/pharma-status/api/files/62bc6fd31e5c015ab3ef64ca | 4.2 | Nurofen pour Enfants sans sucre 2%, BE (FAMHP), approved 09/2026 | 2026-12-01 |
| ibuprofen (adult) | https://app.fagg-afmps.be/pharma-status/api/files/64c3b728cf8faa692ba40cd4 | 4.2 | Nurofen Minicaps 400 mg, BE (FAMHP), approved 11/2025 | 2026-12-01 |
| ibuprofen, cross-checks | https://base-donnees-publique.medicaments.gouv.fr/medicament/67510932/extrait | 4.2 | Nurofenpro 20 mg/ml (archived), FR, updated 17/10/2024 | 2026-12-01 |
| | https://www.medicines.org.uk/emc/product/396/smpc | 4.2 | Nurofen for Children Orange, UK, 06/02/2025 | 2026-12-01 |
| | https://www.medicines.org.uk/emc/product/5936/smpc | 4.2 | Nurofen 200 mg tablets, UK, 16/06/2026 | 2026-12-01 |
| loratadine (oral) | https://www.medicines.org.uk/emc/product/13696/smpc | 4.2 | Clarityn Allergy 1 mg/ml syrup, UK, 12/06/2025 | 2026-12-01 |
| | https://www.medicines.org.uk/emc/product/3505/smpc | 4.2 | Clarityn Allergy 10 mg tablets, UK, 28/08/2018 | 2026-12-01 |
| dimenhydrinate (oral) | https://www.fachinfo.de/fi/pdf/009305 | 4.2, 4.3 | Vomex A Dragees 50 mg, DE, status 12/2020 | 2026-12-01 |

## Sources: interactions

| Ingredient(s) | URL | Section | Product, country, date of text |
|---|---|---|---|
| ibuprofen, NSAID class | https://www.medicines.org.uk/emc/product/5936/smpc | 4.5 | Nurofen 200 mg, UK, 16/06/2026 |
| | https://agence-prd.ansm.sante.fr/php/ecodex/rcp/R0425850.htm | 4.3, 4.5 | Nurofen 400 mg, FR (ANSM), updated 17/10/2024 |
| acetylsalicylic acid | https://agence-prd.ansm.sante.fr:443/php/ecodex/rcp/R0411311.htm | 4.3, 4.5 | Aspirine du Rhone 500 mg, FR (ANSM), updated 20/10/2023 |
| | https://www.medicines.org.uk/emc/product/8627/smpc | 4.3, 4.5 | Aspirin 300 mg (discontinued), UK |
| diclofenac_gel | https://www.medicines.org.uk/emc/product/8773/smpc | 4.4, 4.5 | Voltarol Pain-eze Emulgel, UK, 11/08/2026 |
| paracetamol | https://www.medicines.org.uk/emc/product/5164/smpc | 4.4, 4.5 | Paracetamol 500 mg, UK, 24/01/2025 |
| dextromethorphan | https://www.medicines.org.uk/emc/product/1523/smpc | 4.3, 4.4, 4.5 | Benylin Dry Coughs, UK, 21/09/2026 |
| acetylcysteine | https://www.medicines.org.uk/emc/product/13849/smpc | 4.5 | Acepiro 600 mg, UK, 15/05/2025 |
| xylometazoline | https://www.medicines.org.uk/emc/product/3008/smpc | 4.3, 4.4, 4.5 | Otrivine 0.1%, UK, 10/11/2026 |
| cetirizine | https://www.medicines.org.uk/emc/product/6751/smpc | 4.4, 4.5 | Zirtek Allergy 10 mg, UK, 12/2022 |
| dimenhydrinate | https://www.fachinfo.de/fi/pdf/009305 | 4.3, 4.4, 4.5 | Vomex A Dragees, DE, 12/2020 |
| | https://app.fagg-afmps.be/pharma-status/api/files/62bc76ec1e5c015ab3fa8d4e | package leaflet | R Calm Dimenhydrinate 50 mg, BE (FAMHP), 01/2025 |
| alginate_antacid | https://www.medicines.org.uk/emc/product/11924/smpc | 4.5 | Gaviscon Advance, UK, 07/02/2025 |
| omeprazole | https://www.medicines.org.uk/emc/product/9154/smpc | 4.4, 4.5 | Pyrocalm Control 20 mg, UK, 30/11/2025 |

EMC pages describe UK products (MHRA); they are acceptable as cross-check under the owner's brief but are not EU documents. The `source` of each rule says which text it relies on. Where an EU text was available it is cited next to the UK one.

## Conservative choices and national differences

| Topic | Values found | Value used | Where the alternative is recorded |
|---|---|---|---|
| Paracetamol, adult daily maximum | 4 g/day (UK 4.2 "8 tablets"; BE: up to 4 g for at most 4 weeks, else 3 g; FR 4.4: 4 g above 50 kg) | **3 g/day** (equals kb `max_daily_mg_adult`) | note `dose.paracetamol_max_3g`; `source` of the adult block |
| Paracetamol, children | 60 mg/kg/day (BE, FR 4.2, ES); FR 4.4 absolute limit 80 mg/kg/day under 40 kg; ES product caps 80 mg/kg under 37 kg | **60 mg/kg/day**, 15 mg/kg per dose, at least 6 h, 4 doses | cross_checks; this table |
| Paracetamol, 33-50 kg | BE 60 mg/kg and at most 2 g/day; FR 3 g/day for 41-50 kg | **2 g/day** cap (`max_mg_day_cap`) and 750 mg single dose cap | `per_kg` |
| Paracetamol, interval | UK 4 h, BE 6 h (children), FR 6 h preferred, at least 4 h | 6 h for children; adults 4 h with at most 3 doses/day at 1 g (BE) | `adult.max_doses_per_day_at_dose_max` |
| Paracetamol, youngest age | FR/BE from 3 kg (birth); ES from about 1 month; UK 2-3 months only if over 4 kg and born after 37 weeks | **3 months and 4 kg**; below that no dose is shown | note `dose.under_3_months` |
| Ibuprofen, children daily dose | 20-30 mg/kg/day (UK, BE, FR); BE 7-10 mg/kg 3-4 times a day, FR 10 mg/kg 3 times at 8 h | 10 mg/kg (range from 7), **30 mg/kg/day**, **3 doses/day**, 6 h minimum | `per_kg` |
| Ibuprofen, minimum weight/age | UK 5 kg and 3 months; FR over 5 kg and 3 months; BE at least 6 kg and 3 months | **6 kg and 3 months** | `applies` |
| Ibuprofen, doses per day in the BE spoon table | 2-3 years: 5 ml 4 times a day (BE); UK 1-3 years up to 3 times | **3 per day** in all bands | `bands` |
| Ibuprofen, adult | UK 200-400 mg every 4 h at least, max 1200; BE/FR 400 mg every 6 h, max 1200 | **6 h**, 200-400 mg, 1200 mg/day, over 40 kg and 12 years | `adult` |
| Ibuprofen with low-dose aspirin | UK "not generally recommended / avoid unless doctor advises"; FR "to take into account" | **avoid** | rule `ia.nsaid_aspirin_low` |
| NSAID with lithium | FR "deconseille" (avoid); UK "caution" | **avoid** | rule `ia.nsaid_lithium` |
| NSAID with methotrexate | FR: avoid above 20 mg/week, precaution up to 20; aspirin RCP: contraindicated above 20 mg/week; UK caution | **avoid** (weekly dose unknown to the app) | rule `ia.nsaid_methotrexate` |
| NSAID with oral anticoagulants | FR "deconseille"; UK "caution" | **avoid** | rules `ia.nsaid_vka`, `ia.nsaid_doac` |
| NSAID with heparins | FR: avoid at therapeutic dose, consider at prophylactic dose | **avoid** (dose unknown) | rule `ia.nsaid_heparin` |
| Dextromethorphan with SSRIs/SNRIs | UK SmPC 4.3: contraindicated; FR information seen only on a secondary source (Vidal): serotonergic drugs as a precaution | **avoid** (MAOIs: contraindicated, both countries) | rule `ia.dxm_ssri` |
| Loratadine, adolescents 12+ | 10 mg whatever the weight | weight band kept (5 mg up to 30 kg), more conservative | notes `dose.loratadine_weight` |
| Dimenhydrinate | DE: 5 mg/kg/day in general, adults up to 400 mg/day (for 56 kg this is above 5 mg/kg) | weight-based ceiling kept in `per_kg` for children (6-14 years, over 30 kg); adults per SmPC bands | `per_kg`, `adult` |

## How the dosing file is meant to be read

- A band matches when `min_kg <= weight <= max_kg`; `min_kg_exclusive` / `from_weight_exclusive` make the lower bound strict. The adult block wins from `from_weight_kg` (and `from_age_years` when present). Below it, `bands` give the SmPC's fixed doses, `per_kg` gives the calculation and the limits.
- **Daily limits are the stricter of the two.** At the light end of three bands the SmPC's own dose and number of doses give slightly more than the per-kg limit: paracetamol rectal 3-4 kg (50 mg x 4 = 67 mg/kg/day at 3 kg), paracetamol rectal 5-8 kg (100 mg x 4 = 80 mg/kg/day at 5 kg), ibuprofen 29 kg (300 mg x 3 = 31 mg/kg/day). The app must apply `per_kg.max_mg_per_kg_day`, which lowers the number of doses (for example 3 suppositories at 5 kg). Do not display "4 doses" for those weights.
- A weight that no band covers (rectal paracetamol 4.1-4.9 kg and above 8 kg, ibuprofen bands below 14 kg and above 40 kg, dimenhydrinate 30-56 kg outside the 6-14 years band) shows no dose and "ask a pharmacist" (`dose.band_gap`). For ibuprofen below 14 kg the `per_kg` calculation applies (5 ml = 100 mg per 14-15 kg is the SmPC spoon table, the syringe calculation covers the lighter children).
- `per_kg` without `dose_mg_per_kg` (dimenhydrinate) is a ceiling only: the app calculates no dose from it.
- `applies.min_age_months` and `min_weight_kg` are the app's conservative floors, sometimes stricter than the SmPC (paracetamol 3 months and 4 kg; ibuprofen 3 months and 6 kg). Weights are the user's declared weight; the weight is never measured.
- Doses are always given for the product forms the SmPC describes (suspension with a graduated syringe in kg, 100 mg suppository, tablets). The dose in mg must still be converted to a volume or number of units from the strength of the product in the cabinet (`strength_mg` in the item); if the strength is unknown, show the mg figure and "check the leaflet".

## How the interaction file is meant to be read

- Match a catalogue item to a class by ATC prefix when the item has an ATC code; otherwise by accent-folded, lower-case substring of `names` against the item name and ingredient names. Veto fields: `atc_excludes`, `name_excludes` (for example topical diclofenac is not in class `nsaid`; low-dose aspirin brands are not in `nsaid`; `cortisone` creams are not in `corticosteroid_systemic`). Class `alcohol` is not a medicine: match it on the declared condition `alcohol`.
- Rules are symmetric. `ingredient:<id>` refers to the kb ingredient (recognised by the existing kb alias matching). A rule never pairs an item with itself; `duplicate` rules need two different items (two paracetamol products, two NSAIDs).
- Several rules can fire for the same pair. Display the highest of `contraindicated > avoid > caution`, and `duplicate` as its own kind. Rules sharing a `text_key` (for example `ia.cns_additive`) should be merged in the display.
- The optional `also` field (rule `ia.nsaid_triple`) means "all three present": NSAID + ACE inhibitor/ARB + diuretic. If the engine does not support it, the two pairwise rules still fire.
- Alerts never block an action (see the MDR document, mitigation 6). The text always ends with "ask your doctor or pharmacist" or equivalent.

## Ingredients examined and left out of `dosing.json`

| Ingredient | Why not included |
|---|---|
| acetylsalicylic_acid | Fixed adult dose; `min_age` 16 (Reye); no weight-based paediatric dosing in the SmPCs read |
| diclofenac_gel, topical ingredients (hydrocortisone, chlorhexidine, aciclovir, terbinafine, clotrimazole, burn gel), artificial tears, saline | Topicals/devices, no mg/kg dosing |
| dextromethorphan | Fixed dose from 12 years (kb `min_age` 12); no mg/kg dosing in the SmPC read |
| acetylcysteine | Age-based dosing (children from 2 years); no weight bands in the SmPC read |
| cetirizine | Age-based (6-12 years 5 mg twice daily, 12+ 10 mg); Zirtek SmPC 4.2 states no weight bands. Weight appears only for renal impairment in children (individualised) |
| loperamide, omeprazole | `min_age` 12 and 18, fixed adult doses |
| macrogol, xylometazoline | Age-based |
| oral_rehydration_salts | Dosed in volume per kg per product and preparation, not mg; WHO ml/kg schedules differ from product leaflets. Needs a separate volume field and a specific SmPC per product; not attempted |
| throat lozenge, alginate_antacid, honey | Fixed or age-based dosing, no weight |

## Known gaps

- Loratadine is sourced from the UK EMC (the only SmPC read in full). The Spanish CIMA FT 59141 and the Belgian leaflet were seen only as search extracts (same 30 kg threshold; the Belgian extract mentions "every two days" for the initial dose, which is probably the renal-impairment line and was not verified). Replace by or confirm with a Belgian/French SmPC.
- Dimenhydrinate dosing rests on one German Fachinformation (12/2020). The Belgian R Calm SmPC (dose by age) and the French/Spanish texts were not compared. The 5 mg/kg/day statement conflicts with the adult 400 mg ceiling for light adults; the SmPC says "in general".
- Paracetamol: the Doliprane 1000 mg RCP (adult, 50 kg threshold, French maximum) could only be read on a secondary site (Vidal; dosing text behind a login). The adult block is therefore based on the Belgian SmPC with the UK/FR cross-checks. The dosing for 33-50 kg adults/adolescents is per Belgian SmPC only. Rectal strengths other than 100 mg (150/200/300 mg) are not covered.
- Ibuprofen: only suspension 20 mg/ml (BE) and 400 mg capsules (BE) were read in full; the FR and UK texts are cross-checks. Doses for ibuprofen 40 mg/ml and for infants under 6 months/5-6 kg are not included. The BE table has no band below 14 kg (the syringe covers it).
- Interactions: only ingredients that appear in the kb were checked. The following SmPC interactions were seen but deliberately left out as exotic or low-yield for a household: ibuprofen with ciclosporin, tacrolimus, zidovudine, quinolone seizures, mifepristone, cobimetinib, pemetrexed, nicorandil, deferasirox, pentoxifylline, mifamurtide, cardiac glycosides, beta-blockers; paracetamol with metoclopramide/domperidone/colestyramine and enzyme inducers; omeprazole with nelfinavir (contraindicated), atazanavir, warfarin, methotrexate, tacrolimus, digoxin; loratadine and loperamide (pharmacokinetic only, no advice given); dimenhydrinate with aminoglycosides, procarbazine, sympathomimetics, antihypertensives.
- Duplicate-therapy rules exist for paracetamol, NSAIDs (including aspirin), cough suppressants, decongestants and sedating antihistamines. There is no rule for two non-sedating antihistamines (cetirizine plus loratadine): no SmPC statement was read.
- The class name lists are not exhaustive (brand names vary by country; many products are matched through ATC when the catalogue has it). They must be extended from the catalogue after the pharmacist review. Short, common words were avoided (substring matching, see [self-medication-kb](self-medication-kb.md), "Adding an ingredient", step 3).
- Kidney, liver, pregnancy and age restrictions of the SmPCs are not repeated here: they belong to `kb.json` (`avoid_if`) and to the existing warnings.
- The "date checked" is the day the pages were read; EMC, BDPM and FAMHP texts change. A yearly review, and a review when a regulator publishes a safety communication on an included ingredient, is required (see the kb review process).
- `clinical_texts.json` has not been checked by native-speaking health professionals. The integrator merges its keys into the locale files (`ia.*`, `dose.*`); the existing parity test requires all seven languages.
