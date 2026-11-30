# Accessibility

Target: **WCAG 2.2 level AA**, which also satisfies the web and software clauses of **EN 301 549** ([PRODUCT_SPEC](../PRODUCT_SPEC.md)).

## Legal context

- **European Accessibility Act**, Directive (EU) 2019/882 (EAA): Member States applied it from **28 June 2025**. It covers listed products and services (Art. 2, Annex I), such as e-commerce, consumer banking, electronic communications, e-readers and consumer terminals. Microenterprises providing services are exempt (Art. 4(5)); transposition details differ by country.
- *Judgment call:* a stand-alone medicine-cabinet app is **not obviously within the listed services and products**, so the EAA may not apply directly. The project nevertheless adopts the same level as a design rule: users of medication software include older people and people with disabilities, and store policies and procurement by professionals increasingly ask for it. Confirm applicability with counsel if the app is later bundled with a service in scope (for example e-commerce of medicines).
- **EN 301 549**: the harmonised standard referenced for the EAA (clause 9 web, clause 11 software). The currently referenced version V3.2.1 maps to WCAG 2.1 AA; we target WCAG 2.2 AA, which is stricter.
- The Web Accessibility Directive (EU) 2016/2102 applies to public-sector bodies, not to this publisher.

## Checklist the UI must meet

Reference these criteria in pull requests touching UI.

### Perceivable

| WCAG | Requirement | PocketPharma specifics |
|---|---|---|
| 1.1.1 | Text alternative for non-text content | Photos of boxes have labels; the QR code SVG has a text alternative and the code is available as copyable text |
| 1.3.1, 1.3.2 | Semantic structure and meaningful order | Headings, lists and tables in markup, not styling; one `h1` per screen |
| 1.3.5 | Identify input purpose | Autocomplete attributes on name/phone/e-mail fields |
| 1.4.1 | Not colour alone | Alert severity uses icon and text label as well as colour |
| 1.4.3 / 1.4.11 | Contrast 4.5:1 text, 3:1 UI components and graphics | Light and dark themes both checked |
| 1.4.4 / 1.4.10 | Resize to 200 %, reflow at 320 CSS px without two-dimensional scrolling | Layout works at 400 % zoom; no fixed-size text |
| 1.4.12 | Text spacing overrides do not break layout | |
| 1.4.13 | Content on hover/focus dismissible and persistent | Tooltips |

### Operable

| WCAG | Requirement | PocketPharma specifics |
|---|---|---|
| 2.1.1, 2.1.2 | Everything usable by keyboard, no trap | Includes scan dialogs and share screens |
| 2.2.1 | Timing adjustable | Auto-lock is a security time limit: warn before locking while a form is being edited and preserve the draft; setting to extend or disable |
| 2.3.1 | No flashing | |
| 2.4.3, 2.4.7, 2.4.11 | Focus order, visible focus, focus not obscured | Sticky bars and the on-screen keyboard must not hide the focused field |
| 2.4.6 | Descriptive headings and labels | |
| 2.5.1, 2.5.7 | Pointer gestures and dragging have single-pointer alternatives | No drag-only reordering; map gestures have buttons |
| 2.5.3 | Label in name | Visible label text contained in the accessible name |
| 2.5.8 | Target size at least 24 x 24 CSS px (aim 44 px on mobile) | Dose "taken / skip" buttons |

### Understandable

| WCAG | Requirement | PocketPharma specifics |
|---|---|---|
| 3.1.1, 3.1.2 | Language of page and of parts | `lang` follows the app language; medicine names from other countries marked when they differ |
| 3.2.6 | Consistent help | Disclaimer and 112 link in the same place |
| 3.3.1, 3.3.3, 3.3.4 | Errors identified and explained; confirmation for destructive actions | Erase everything and delete patient use explicit double confirmation with plain-language text |
| 3.3.7 | Redundant entry | Do not ask again for data already given in the same flow |
| 3.3.8 | Accessible authentication (minimum) | PIN and password fields allow paste and password-manager fill; no puzzle or transcription test; show/hide secret toggle |

### Robust

| WCAG | Requirement | PocketPharma specifics |
|---|---|---|
| 4.1.2 | Name, role, value for custom controls | Leptos components use native elements first, ARIA only where needed |
| 4.1.3 | Status messages announced without focus | Toasts, "dose recorded", new alerts use live regions |

### App-specific rules

- **Camera scanning has a non-camera alternative**: manual code entry and catalogue search.
- **Map has a non-map alternative**: a list of results with name, distance, call and route actions.
- Support screen readers (TalkBack, VoiceOver, NVDA, Orca) and platform font scaling and high-contrast / dark mode; honour `prefers-reduced-motion`.
- Reminders do not depend on sound alone; they are visible and have action buttons.
- Plain language, especially in warnings; all seven languages are reviewed, not just English.
- Test with real assistive technology each release; record results.

## Accessibility statement (template)

Publish in the app (About) and on the website; update at each release.

```
Accessibility statement for PocketPharma

BarracudApps is committed to making PocketPharma accessible to as many
people as possible. This statement applies to version <X.Y.Z> on <platforms>.

Conformance status: <fully / partially / not> conformant with WCAG 2.2
level AA and EN 301 549 V<version>.

Non-accessible content:
 - <description, affected criterion, planned fix date>

Preparation of this statement: it was prepared on <date> by <self-evaluation /
audit by X>. Methods: <manual tests with TalkBack/VoiceOver/NVDA, automated
checks>.

Feedback and contact: <e-mail>. We aim to reply within <n> working days.

Enforcement procedure: if your request is not answered satisfactorily,
contact <competent national authority>.

Date: <date>
```
