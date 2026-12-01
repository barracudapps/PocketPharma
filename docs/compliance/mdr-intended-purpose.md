# Intended purpose and medical-device qualification (MDR)

Regulation (EU) 2017/745 (MDR); MDCG 2019-11 *Guidance on qualification and classification of software*. This is an engineering analysis. **A regulatory consultant or lawyer must review it before any public marketing claim or store listing is finalised** (see section 6). The final qualification is the manufacturer's responsibility and can be challenged by a competent authority (in Belgium, FAMHP/AFMPS).

## 1. Intended purpose statement

> PocketPharma is an information and organisation tool for people who keep medicines at home. It helps users record what is in their medicine cabinet, track expiry dates and stock, organise and remember the intake schedule that a health professional or a leaflet has given them, keep the contact details of their health professionals, and share this information with them. It also displays general information taken from public patient leaflets of non-prescription medicines. It does not diagnose, does not recommend a treatment for an individual, does not calculate a dose for an individual and does not replace the advice of a doctor or pharmacist. In an emergency, call 112.

Under MDR Art. 2(12), the intended purpose is determined by what the manufacturer states in the labelling, instructions for use and promotional material. Therefore the app text, store listing, website and any advertising must stay within this statement. A disclaimer cannot override claims that point to a medical purpose.

## 2. Qualification analysis

MDR Art. 2(1): software is a medical device if the **manufacturer intends it** to be used for human beings for one or more of: diagnosis, prevention, monitoring, prediction, prognosis, treatment or alleviation of disease; of or compensation for injury or disability; investigation or modification of anatomy or physiological process; information by in vitro examination. MDCG 2019-11 asks, in short: (1) is it software? (2) does it perform an action on data beyond storage, archival, communication, simple search or lossless compression? (3) is the action for the benefit of **individual patients**? (4) does it pursue a medical purpose above?

| Feature | Analysis | Position |
|---|---|---|
| Cabinet inventory, expiry, stock | Storage and simple search; organisational | Not a device |
| Treatments, today's doses, reminders | Medication-reminder functionality; a schedule the user entered; no computation of the dose | Not a device (organisation) |
| Intake log | Storage | Not a device |
| Contacts, map, call/route | General purpose | Not a device |
| Sharing, merging, transfer | Communication and storage | Not a device |
| Expiry, low-stock, missed-dose alerts | Date and quantity comparisons | Not a device |
| Duplicate-ingredient alert | Compares the user's own entries and flags the same ingredient twice | **Grey area** (interaction/duplication checking) |
| Maximum-daily-dose alert (units/24 h, mg/24 h per ingredient) | Compares recorded intakes with a fixed threshold set by the user or a fixed adult maximum from the knowledge base | **Grey area** (monitoring) |
| Self-medication helper | Takes symptoms and declared age/conditions, returns ingredients that leaflets mention and flags contra-indications | **Main risk** (see section 3) |

## 3. Residual risk: could the helper and dose alerts be decision support?

MDR Annex VIII, **Rule 11**: software intended to provide information used to take decisions with diagnosis or therapeutic purposes is class IIa or higher. The helper is patient-specific in one respect: it filters by the person's age and declared conditions and says "avoid" for that person. An authority could argue that this is information used to take a therapeutic decision, i.e. a medical device software (MDSW) of class IIa, requiring a notified body, a quality management system (Art. 10(9)) and clinical evaluation. The max-dose alert, which sums mg across brands for a person, can similarly be read as monitoring and prevention of overdose.

Arguments for the opposite view (current design intent):

- The content is the general information of public leaflets for products sold without prescription, not a derived recommendation. Nothing is computed from weight, renal function or other physiological parameters.
- The helper never ranks by efficacy, never says "take X", and never proposes a dose; it shows the leaflet's adult maximum as a fact.
- The "contra-indication" filter reproduces what the leaflet already says for the conditions the user declares.
- The user remains in control and is told to ask a pharmacist; the app is not intended to replace professional judgment.

None of these arguments is certain. The line between "information" and "decision support" depends on presentation and on the national authority's practice. This is a **judgment call**.

## 4. Mitigations already designed in

1. Statement of non-medical purpose in the specification, the first-run disclaimer (`Settings.disclaimer_accepted`) and on every self-medication screen, with the recommendation to consult a pharmacist or doctor.
2. Emergency symptoms (chest pain, breathing difficulty, stroke signs, severe allergy) show only "call 112" and no suggestion (`Symptom.emergency`, `kb::advise`).
3. Red flags per symptom (`sym.<id>.red_flags`).
4. Ingredients are shown with their leaflet warnings; blocked items remain visible with the reason instead of being silently hidden.
5. No weight-based or individualised dose calculation: weight is "informative" only ([PRODUCT_SPEC](../PRODUCT_SPEC.md)).
6. Fixed adult maxima; the mg alert is skipped for people under 12. Alerts never block an action.
7. Knowledge base curated from public leaflets, reviewed by a health professional, yearly review ([self-medication-kb](../technical/self-medication-kb.md)).
8. The brand and listing avoid words such as "diagnosis", "treatment recommendation", "safe", "prevents overdose".

### Emergency hub, first aid and emergency cards (added 2026-12-01)

- **First-aid guides** reproduce general first-aid instructions (ERC 2021 guidelines, Red Cross manuals), the same for everybody. They are not computed for a person and always start with the call to the emergency services. This is comparable to the Red Cross first-aid apps, which are not marketed as medical devices. The CPR metronome only gives the guideline rhythm (110/min). It does not measure anything and gives no feedback on the compressions.
- **Emergency numbers** are public directory information.
- **Emergency cards** store what the user declares (allergies, conditions, blood group, contact) and display it. The medicine sheet shows "declared allergy" when a declared allergy matches the item by name, by ingredient alias or by a drug family (penicillins, NSAIDs, sulfonamides). It also lists household members whose declared conditions appear in the leaflet's "ask for advice" list. This is the same posture as the self-medication helper (section 3): a reminder of the user's own data next to leaflet facts, with no recommendation and no blocking. The matching is not exhaustive (cross-allergies, other families), so the wording stays a reminder. It must never say that a medicine is "safe" or "allergen-free".

### Side effects, leaflets, side-effect notes and pharmacovigilance (added 2026-12-01)

- **Side-effect lists** reproduce section 4.8 of the SmPC and section 4 of the patient leaflet of the 25 knowledge-base ingredients, rewritten in plain language and sourced in `data/side_effects.json`. They are the same for everybody and use the EMA frequency bands. Serious effects show the leaflet's own action ("stop and call 112 / see a doctor"). The list is labelled as not complete, and the leaflet in the pack remains the reference.
- **Official leaflet links** open the competent authority's public page. This is navigation, not content generation.
- **Side-effect notes** are a diary: the user writes what they felt, for which medicine and when. The app never says whether the medicine caused it (the form says so explicitly), never scores causality, and gives no advice beyond "a serious sign: call 112".
- **Reporting**: a link to the national patient reporting form (Directive 2010/84/EU encourages patient reporting). Nothing is sent by the app.

### Accessible emergency access (added 2026-12-01)

Pre-written SMS to an official emergency text number, with the situation, the position and the user's own emergency-card data. The user sees the full text and sends it from their messaging app. There are also links to official accessible services (apps, video with sign language) and a full-screen card asking bystanders to call 112. All of this is communication support, not a medical function.

## 5. Gaps found during analysis

- People without a birth date are treated as adults by the mg alert, and the "child" threshold differs between the alert (12) and the knowledge base (16) ([alerts-and-scheduling](../technical/alerts-and-scheduling.md)). Align or document.
- The mg alert depends on the user-entered or catalogue `strength_mg`; wrong data gives a wrong alert. The alert wording must say "check the leaflet".
- The specification speaks of "maximum daily dose exceeded" as an alert. Wording such as "you took more than the leaflet's maximum" is closer to information than "overdose risk".

## 6. Recommendation

1. Commission a **regulatory review** (MDR qualification memo, possibly an informal opinion from FAMHP or the competent authority of each launch country) **before** publishing the store listing and marketing.
2. Decide the risk posture on the grey features. Options, from lowest to highest regulatory exposure: (a) ship the organisational functions only, without helper and dose alerts; (b) ship the helper without patient-specific filtering and the alert as a neutral "above the leaflet maximum" notice; (c) keep the current design with the review's written conclusion; (d) pursue MDR class IIa certification.
3. Keep the claims aligned; re-run this analysis for each new feature that interprets data (interaction checks, dose suggestions, symptom triage would likely cross the line).
4. Note interplay: if the product were an MDR device it would be excluded from the Cyber Resilience Act (CRA Art. 2(2)) but the MDR cybersecurity obligations would apply; as a non-device it falls under the CRA ([cra-and-security-process](cra-and-security-process.md)).
5. Store policies (Google Play health policies, Apple Guideline 1.4.1) apply independently ([eprivacy-and-stores](eprivacy-and-stores.md)).
