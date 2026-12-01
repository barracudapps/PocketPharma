//! Offline first-aid guides (texts in the locale files, keys `fa.<id>.*`).
//!
//! Content follows the European Resuscitation Council 2021 guidelines
//! (basic life support and first aid) and Red Cross first-aid manuals.
//! General information to act while help is on its way — never a substitute
//! for calling the emergency services or for a first-aid course.

/// When to call the emergency services.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Call {
    /// Call the emergency number straight away.
    Now,
    /// Call the poison centre (or the emergency number if serious signs).
    Poison,
    /// Call if the signs listed in the guide are present.
    IfSerious,
}

#[derive(Debug, Clone, Copy)]
pub struct Guide {
    pub id: &'static str,
    /// Number of steps: keys `fa.<id>.s1` ... `fa.<id>.s<steps>`.
    pub steps: u8,
    pub call: Call,
    /// Has a "do not" box (`fa.<id>.dont`).
    pub dont: bool,
    /// Shows the chest-compression metronome.
    pub cpr: bool,
    /// Icon name (see `components::icon_svg`).
    pub icon: &'static str,
}

const fn g(
    id: &'static str,
    steps: u8,
    call: Call,
    dont: bool,
    cpr: bool,
    icon: &'static str,
) -> Guide {
    Guide {
        id,
        steps,
        call,
        dont,
        cpr,
        icon,
    }
}

/// Ordered from the most life-threatening.
pub const GUIDES: [Guide; 16] = [
    g("cpr", 7, Call::Now, false, true, "heart"),
    g("unconscious", 5, Call::Now, false, false, "users"),
    g("choking", 5, Call::IfSerious, true, false, "alert"),
    g("choking_infant", 5, Call::IfSerious, true, false, "alert"),
    g("bleeding", 5, Call::Now, true, false, "sos"),
    g("anaphylaxis", 5, Call::Now, false, false, "alert"),
    g("heart_attack", 5, Call::Now, false, false, "heart"),
    g("stroke", 4, Call::Now, true, false, "clock"),
    g("seizure", 5, Call::IfSerious, true, false, "sos"),
    g("poisoning", 5, Call::Poison, true, false, "pill"),
    g("burn", 4, Call::IfSerious, true, false, "sos"),
    g("hypoglycemia", 4, Call::IfSerious, false, false, "pill"),
    g("fracture", 4, Call::IfSerious, true, false, "sos"),
    g("heatstroke", 4, Call::IfSerious, false, false, "sos"),
    g("hypothermia", 4, Call::IfSerious, true, false, "sos"),
    g("nosebleed", 4, Call::IfSerious, true, false, "sos"),
];

pub fn guide(id: &str) -> Option<&'static Guide> {
    GUIDES.iter().find(|g| g.id == id)
}

/// Chest compressions: 100-120 per minute (ERC 2021); the metronome uses 110.
pub const CPR_BPM: u32 = 110;

/// Every translation key a guide needs.
pub fn keys(g: &Guide) -> Vec<String> {
    let mut k = vec![format!("fa.{}.title", g.id), format!("fa.{}.when", g.id)];
    k.extend((1..=g.steps).map(|i| format!("fa.{}.s{i}", g.id)));
    if g.dont {
        k.push(format!("fa.{}.dont", g.id));
    }
    k
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::i18n::{t, Lang};

    #[test]
    fn every_guide_is_translated() {
        for lang in Lang::ALL {
            for g in &GUIDES {
                for k in keys(g) {
                    assert_ne!(t(lang, &k), k, "{lang:?}: missing {k}");
                }
            }
        }
    }
}
