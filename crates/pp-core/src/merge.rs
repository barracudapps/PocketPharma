//! Merging an incoming cabinet (partner's share, professional's update)
//! into the local one. Three strategies: keep what I have, overwrite with
//! what comes in, or decide conflict by conflict.

use serde::{Deserialize, Serialize};
use std::collections::HashMap;

use crate::model::{new_id, Pharmacy, StockItem};
use crate::text::fold;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Strategy {
    KeepExisting,
    Overwrite,
    Manual,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Choice {
    Local,
    Incoming,
}

#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct Conflict {
    pub local: StockItem,
    pub incoming: StockItem,
    /// i18n field keys that differ ("field.quantity"...).
    pub fields: Vec<&'static str>,
}

#[derive(Debug, Clone, Default, PartialEq, Serialize)]
pub struct MergePlan {
    pub new_items: Vec<StockItem>,
    pub conflicts: Vec<Conflict>,
    pub identical: Vec<(String, String)>,
}

#[derive(Debug, Clone, Default, PartialEq, Serialize)]
pub struct MergeReport {
    pub added: usize,
    pub updated: usize,
    pub kept: usize,
    pub unchanged: usize,
    /// incoming item id -> local item id (to re-link imported regimens).
    pub id_map: HashMap<String, String>,
}

fn same_item(a: &StockItem, b: &StockItem) -> bool {
    if a.id == b.id {
        return true;
    }
    if !a.gtin.is_empty() && crate::gs1::same_product_code(&a.gtin, &b.gtin) {
        return a.batch == b.batch || a.batch.is_empty() || b.batch.is_empty();
    }
    fold(&a.name) == fold(&b.name) && fold(&a.strength) == fold(&b.strength) && a.expiry == b.expiry
}

fn diff(a: &StockItem, b: &StockItem) -> Vec<&'static str> {
    let mut f = vec![];
    if a.name != b.name {
        f.push("field.name");
    }
    if a.ingredients != b.ingredients {
        f.push("field.ingredients");
    }
    if a.strength != b.strength || a.strength_mg != b.strength_mg {
        f.push("field.strength");
    }
    if a.form != b.form {
        f.push("field.form");
    }
    if (a.quantity - b.quantity).abs() > 1e-9 {
        f.push("field.quantity");
    }
    if a.expiry != b.expiry {
        f.push("field.expiry");
    }
    if a.batch != b.batch {
        f.push("field.batch");
    }
    if a.notes != b.notes {
        f.push("field.notes");
    }
    if a.low_stock_threshold != b.low_stock_threshold {
        f.push("field.low_stock_threshold");
    }
    if a.max_units_per_day != b.max_units_per_day {
        f.push("field.max_units_per_day");
    }
    if a.prescription_only != b.prescription_only {
        f.push("field.prescription_only");
    }
    f
}

pub fn plan(local: &Pharmacy, incoming: &[StockItem]) -> MergePlan {
    let mut p = MergePlan::default();
    let mut used: Vec<&str> = vec![];
    for inc in incoming {
        match local
            .items
            .iter()
            .find(|l| !used.contains(&l.id.as_str()) && same_item(l, inc))
        {
            Some(l) => {
                used.push(&l.id);
                let d = diff(l, inc);
                if d.is_empty() {
                    p.identical.push((inc.id.clone(), l.id.clone()));
                } else {
                    p.conflicts.push(Conflict {
                        local: l.clone(),
                        incoming: inc.clone(),
                        fields: d,
                    });
                }
            }
            None => p.new_items.push(inc.clone()),
        }
    }
    p
}

/// Apply a plan. `choices` (keyed by incoming item id) is only read with
/// [`Strategy::Manual`]; a missing choice keeps the local version.
pub fn apply(
    local: &mut Pharmacy,
    plan: MergePlan,
    strategy: Strategy,
    choices: &HashMap<String, Choice>,
) -> MergeReport {
    let mut r = MergeReport::default();
    for (inc, loc) in plan.identical {
        r.id_map.insert(inc, loc);
        r.unchanged += 1;
    }
    for c in plan.conflicts {
        let take = match strategy {
            Strategy::KeepExisting => false,
            Strategy::Overwrite => true,
            Strategy::Manual => choices.get(&c.incoming.id) == Some(&Choice::Incoming),
        };
        r.id_map.insert(c.incoming.id.clone(), c.local.id.clone());
        if take {
            if let Some(l) = local.item_mut(&c.local.id) {
                let keep_id = l.id.clone();
                let (pf, pb) = (l.photo_front.clone(), l.photo_back.clone());
                *l = c.incoming;
                l.id = keep_id;
                l.photo_front = l.photo_front.take().or(pf);
                l.photo_back = l.photo_back.take().or(pb);
            }
            r.updated += 1;
        } else {
            r.kept += 1;
        }
    }
    for mut it in plan.new_items {
        let inc_id = it.id.clone();
        if local.item(&it.id).is_some() {
            it.id = new_id();
        }
        r.id_map.insert(inc_id, it.id.clone());
        local.items.push(it);
        r.added += 1;
    }
    r
}

#[cfg(test)]
mod tests {
    use super::*;
    use chrono::NaiveDate;

    fn now() -> chrono::NaiveDateTime {
        NaiveDate::from_ymd_opt(2026, 1, 1)
            .unwrap()
            .and_hms_opt(0, 0, 0)
            .unwrap()
    }

    fn item(name: &str, qty: f64) -> StockItem {
        let mut i = StockItem::new(name, now());
        i.quantity = qty;
        i.expiry = NaiveDate::from_ymd_opt(2027, 1, 1);
        i
    }

    fn setup() -> (Pharmacy, Vec<StockItem>) {
        let mut local = Pharmacy::new("Home");
        local.items = vec![item("Ibuprofen 400", 10.0), item("Cetirizine", 7.0)];
        let mut inc_ibu = item("Ibuprofen 400", 24.0); // same product, other quantity
        inc_ibu.id = "x".into();
        let same_cet = local.items[1].clone();
        let new_one = item("Movicol", 20.0);
        (local, vec![inc_ibu, same_cet, new_one])
    }

    #[test]
    fn plan_detects_conflicts_new_and_identical() {
        let (local, inc) = setup();
        let p = plan(&local, &inc);
        assert_eq!(p.new_items.len(), 1);
        assert_eq!(p.identical.len(), 1);
        assert_eq!(p.conflicts.len(), 1);
        assert_eq!(p.conflicts[0].fields, vec!["field.quantity"]);
    }

    #[test]
    fn strategies() {
        for (s, qty) in [(Strategy::KeepExisting, 10.0), (Strategy::Overwrite, 24.0)] {
            let (mut local, inc) = setup();
            let ibu_id = local.items[0].id.clone();
            let p = plan(&local, &inc);
            let r = apply(&mut local, p, s, &HashMap::new());
            assert_eq!(local.items.len(), 3);
            assert_eq!(local.item(&ibu_id).unwrap().quantity, qty);
            assert_eq!(r.added, 1);
            assert_eq!(
                r.id_map["x"], ibu_id,
                "local id kept so regimens stay linked"
            );
        }
        let (mut local, inc) = setup();
        let p = plan(&local, &inc);
        let choices = HashMap::from([("x".to_string(), Choice::Incoming)]);
        let r = apply(&mut local, p, Strategy::Manual, &choices);
        assert_eq!(r.updated, 1);
        assert_eq!(local.items[0].quantity, 24.0);
    }
}
