# Alerts and scheduling

Sources: `crates/pp-core/src/alerts.rs`, `crates/pp-core/src/schedule.rs`. Alerts are **computed**, never stored; only dismissals are (`Vault.dismissed_alerts`).

## Alerts

`vault_alerts(vault, now)` returns alerts sorted by severity (`critical`, `warning`, `info`) then key. `pharmacy_alerts(pharmacy, today, warn_days)` is reused on a professional's patient copy.

| `AlertKind` | Severity | Condition | i18n key | Id pattern |
|---|---|---|---|---|
| `Expired` | critical | `expiry < today` | `alert.expired` | `expired:<item>:<date>` |
| `ExpiresSoon` | warning | `expiry <= today + expiry_warning_days` (default 30) | `alert.expires_soon` | `soon:<item>:<date>` |
| `OutOfStock` | warning | `low_stock_threshold` set and `quantity <= 0` | `alert.out_of_stock` | `out:<item>` |
| `LowStock` | info | `low_stock_threshold` set and `0 < quantity <= threshold` | `alert.low_stock` | `low:<item>:<qty>` |
| `DailyMaxExceeded` (units) | critical | Taken units of one item by one person in the last 24 h exceed `max_units_per_day` | `alert.daily_max_units` | `max:<person>:<item>:<day>` |
| `DailyMaxExceeded` (mg) | critical | mg of one KB ingredient across all items taken by one **adult** in 24 h exceed `max_daily_mg_adult` | `alert.daily_max_mg` | `maxmg:<person>:<ingredient>:<day>` |
| `DuplicateIngredient` | critical | Same KB ingredient in two or more running regimens of one person | `alert.duplicate_ingredient` | `dup:<person>:<ingredient>:<regimen ids>` |
| `MissedDose` | warning | Scheduled dose unanswered more than `MISSED_AFTER_MINUTES` (120) after its time | `alert.missed_dose` | `missed:<regimen>:<datetime>` |
| `RegimenWithoutStock` | critical if empty, warning if less than 3 days left | Running regimen whose linked item has `quantity <= 0`, or `days_of_stock_left < 3` | `alert.regimen_no_stock` / `alert.regimen_low_stock` | `regstock:<regimen>:<0\|low>` |
| `Interaction` | critical (contraindicated), warning (avoid, duplicate), info (caution) | Two running regimens of one person interact (`interactions.json`), or a regimen conflicts with a declared condition (pregnancy, kidney, liver...) | `alert.interaction` / `alert.condition_risk` | `ix:<person>:<regimen a>:<regimen b>:<rule>` / `cond:<person>:<regimen>:<condition>` |
| `DailyMaxWeightExceeded` | critical | A **child** (under 12) took more than the weight-based daily maximum of an ingredient in the last 24 h | `alert.daily_max_weight` | `maxkg:<person>:<ingredient>:<day>` |
| `DoseTooSoon` | warning | A dose was taken less than the minimum interval after the previous dose of the same ingredient (the later one within the last 24 h) | `alert.dose_too_soon` | `toosoon:<person>:<ingredient>:<time>` |

Details:

- The 24 h window is sliding (`now - 24 h < at`), counting only intakes with status `taken` linked to a stock item.
- The mg check uses `StockItem.strength_mg` times the amount, summed per ingredient over every brand, so two paracetamol products add up. Ingredients of an item come from `Kb::ingredients_of_item` (explicit `ingredients` names or aliases found in name/ingredients text, accent-folded).
- Duplicate detection resolves ingredients from the linked item, or from the free-text medicine name when not in stock.
- Because ids embed the date or quantity, a dismissed alert comes back when the situation changes (new day, new quantity, new expiry).
- All text lives in locale files with placeholders (`{name}`, `{date}`, `{days}`, `{qty}`, `{taken}`, `{max}`, `{ingredient}`, `{names}`, `{time}`); `Alert.args` carries the values.

The three clinical alerts (`clinical_alerts`) rely on [dosing-engine](dosing-engine.md): the weight-based ones exist only when the person's limits can be computed (recent dated weight, known strength, an ingredient present in `dosing.json`); otherwise nothing is claimed. Same-ingredient duplicates stay with `DuplicateIngredient`. Alert text for interactions is built by `alerts::alert_message`, which also translates the `ingredient`, `condition` and `text_key` arguments.

Known behaviours worth knowing when changing this module:

- The mg alert is skipped for people under 12 (`Person::is_child`), but a person **without a birth date is treated as an adult**. The knowledge-base condition `child` uses under 16. Keep this in mind for the [MDR analysis](../compliance/mdr-intended-purpose.md).
- Low-stock alerts need an explicit threshold on the item.
- Alerts are information for the user. They never block an action (intakes can still be recorded).

## Schedule

`doses_for_day(vault, day)` expands regimens into `DueDose` entries sorted by time, each with the intake that answered it (matched on `regimen_id` and `scheduled`).

`times_on(regimen, day)`:

| Frequency | Times on a day |
|---|---|
| `Daily` | the listed times |
| `Weekly` | the listed times if the ISO weekday is in `weekdays` |
| `EveryHours { hours, start_time }` | from `start_time`, every `hours` (clamped 1..24) until midnight; the series restarts at `start_time` the next day |
| `AsNeeded` | none (never scheduled) |

Outside `start..=end` or when inactive the result is empty. `default_times(n)`: 1 -> 08:00; 2 -> 08:00, 20:00; 3 -> 08:00, 13:00, 20:00; 4 -> 08:00, 12:00, 16:00, 20:00; n > 4 spread evenly between 07:00 and 22:00.

`as_needed_allowed(vault, regimen, now)` enforces `max_per_day` over the last 24 h and `min_interval_hours` since the last taken dose; on refusal it returns the next allowed time (or none when only the cap applies).

`days_of_stock_left(vault, item, today)` = quantity divided by the daily consumption of running regimens linked to the item (`None` when nothing consumes it regularly).

## Reminders

`upcoming_reminders(vault, now, hours)` returns unanswered doses in `[now, now + hours]` as `Reminder { id, at, person_id, regimen_id, medicine_name, dose }`.

- `id` is a stable positive 31-bit integer (FNV-1a over `"<regimen>@<datetime>"`) because Android notification ids are `i32`; rescheduling the same dose replaces the same notification.
- Mobile: after each change and at start-up the UI calls the host command `schedule_reminders` with the next 48 hours (OS alarms survive the app being closed; exact-alarm permission is discussed in [eprivacy-and-stores](../compliance/eprivacy-and-stores.md)).
- Desktop and web: the UI timer calls `notify_now` while the app runs.
- Reminder text is localised by the UI; it should not contain more than the medicine name and the person's first name, because notifications can appear on a locked screen. Consider a setting to hide names on the lock screen.
