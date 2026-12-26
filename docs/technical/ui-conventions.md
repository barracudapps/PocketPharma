# UI conventions (crates/pp-ui)

The UI is a **Leptos 0.8 CSR** app compiled to WebAssembly with Trunk. All domain
logic lives in `pp-core`; pages only render state and call core functions.

## Files
- `src/state.rs` — `AppState` (all `Copy` signals), obtained with `state()`.
  - `st.vault: RwSignal<Option<Vault>>` — read with `st.vault.with(|v| …)` (avoid cloning the vault); `v` is always `Some` once unlocked.
  - `st.mutate(|v: &mut Vault| …)` — change + encrypt + persist + reschedule reminders. **Never** write `st.vault.update` directly.
  - Navigation: `st.go(Page::…)` (push), `st.back()`, `st.replace(Page::…)` (after saving a form), `st.tab(Page::…)` (top level).
  - Back button (Android, browser): `bridge.js` keeps a sentinel history entry while a `.modal` / scanner overlay is open or `st.can_go_back()` is true (in-app history, or a page that is not a bottom-nav tab). Back closes the top dialog (its header close button), else calls `st.back()`. On a main tab with nothing open the sentinel is removed and back leaves the app. Nothing happens outside `Phase::Unlocked` (PIN screen). A modal must keep its close button in `.modal-head` for this to work.
  - `st.toast("…")` (also announced to screen readers), `st.lang` (`Lang`), `st.tick` (bumps every 30 s; `.track()` it in views that depend on the clock), `st.catalogue` (`Option<Arc<Catalogue>>`), `st.info` (version/platform), `st.is_pro()`, `st.lock()`, `st.wipe().await`, `st.create(...)`, `st.change_secret(...)`, `st.reschedule()`, `st.load_catalogue()`.
  - Text: `tr("key")` / `trf("key", &[("name", "x")])` inside reactive closures (`move || tr("…")`); `tr_now` / `trf_now` inside event handlers. `now()` → local `NaiveDateTime`. `fmt_num(f64)`, `fmt_date(NaiveDate)`, `epoch_ms`, `sleep_ms(ms).await`.
- `src/components.rs` — `Icon name="…"` (names: home box pill stetho map more users phone share settings scan plus back alert check x camera search trash lock mail clock heart sos file qr copy star transfer), `PageHeader title=… back=true` (children = header action buttons), `Modal open=RwSignal<bool> title=…`, `Confirm open message confirm_label danger on_confirm`, `Empty text icon`, `AlertCard alert dismissable`, `alert_text(&Alert)`, `TextField label value=RwSignal<String> hint kind id required inputmode`, `TextArea`, `Toggle label value=RwSignal<bool>`, `parse_f64`.
- `src/bridge.rs` — platform calls (`open_url("tel:…")`, `copy_text`, `save_text_file`, `open_text_file`, `scan_barcode(hint) -> Scan`, `pick_image`, `detect_barcode_in_image`, `get_position`, `geocode_address`, `mapInit/mapSearch/mapFocus/mapDestroy`, `request_notification_permission`, `read_clipboard`, `vault_wipe`, …). Async ones are awaited inside `leptos::task::spawn_local(async move { … })`.
- `src/pages/<area>.rs` — one module per area. Page components take only owned, `Clone` props.

## Leptos 0.8 reminders
- `use leptos::prelude::*;` — `RwSignal::new`, `signal()`, `Memo::new`, `Effect::new`, `StoredValue::new`, `Signal::derive`.
- Branches with different view types → `.into_any()`; lists → `.collect_view()` or `<For each key children/>`.
- Inputs: `prop:value=move || sig.get()` + `on:input=move |ev| sig.set(event_target_value(&ev))`; checkboxes `prop:checked` + `event_target_checked`.
- Closures captured in `view!` must be `Send + Sync`; clone `String`s before moving them into several closures.
- Build check: `CARGO_TARGET_DIR=<your dir> cargo check -p pp-ui --target wasm32-unknown-unknown` and `cargo clippy` with the same flags (no warnings in your files).

## Styling vocabulary (src/styles.css)
Layout: `page` (wrapper of every page), `section`, `section-title`, `card`, `card-row`, `stack` (vertical gap), `row` (+ `gap`, `end`, `between`, `wrap`), `grid-2`, `muted`, `small`, `badge` (+ `badge-ok`, `badge-warn`, `badge-danger`, `badge-info`), `chip` (toggle buttons; add `on` class + `aria-pressed`), `list` (ul) / `list-item` (li, use a `<button class="list-btn">` inside for clickable rows), `fab` (floating add button), `disclaimer` (yellow info box), `danger-zone`, `emergency` (red box), `kbd-code` (monospace code box for share codes), `qr` (QR container), `seg` (segmented control wrapper of `chip`s), `avatar` (coloured round initials, set `style:background`).
Buttons: `btn` + `btn-primary` / `btn-danger` / `btn-ghost` / `btn-light` / `btn-small` / `btn-block`; `icon-btn` for icon-only (always `aria-label`).

## Accessibility (WCAG 2.2 AA — mandatory)
Every input has a `<label>`; icon-only buttons have `aria-label`; use real `<button type="button">`; lists are `<ul>`; status changes call `st.toast` (aria-live); don't rely on colour alone (badges carry text); touch targets ≥ 44 px (CSS handles `btn`/`chip`); headings in order (`h1` comes from `PageHeader`, sections use `h2`).

## i18n
All UI text goes through `tr`. Reference catalogue: `crates/pp-core/locales/en.json`. Reuse existing keys first. **Only the integrator edits locale files**: when you need new keys, add them (English) to `crates/pp-ui/i18n-pending/<area>.json` as a flat JSON object; they are merged into all 7 languages afterwards. Until merged, `tr` shows the key itself — that's expected.
