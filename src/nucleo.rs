//! Core of ARA 1123 Anxiety Support: builds a practical self-care session
//! (5-4-3-2-1 grounding, paced breathing, a situation card and a closing)
//! from the minutes available, the situation and a self-declared intensity.
//!
//! Honest limits: practical self-care support only. This is NOT therapy,
//! does NOT diagnose anything and does NOT replace a mental-health
//! professional. No effect is promised. High self-declared intensity turns
//! on an explicit support path (professional help, a trusted person and the
//! local emergency service; in Brazil, CVV 188, free, 24h).

pub const SITUATIONS: [&str; 6] = ["waiting", "crowd", "night", "work", "commute", "home"];
/// Self-declared intensity (1-10) at or above which the support path is shown.
pub const HIGH_INTENSITY: u32 = 7;
/// One paced-breathing cycle: inhale 4s + exhale 6s. A pacing aid only.
pub const INHALE_SECS: u32 = 4;
pub const EXHALE_SECS: u32 = 6;

#[derive(Debug, Clone, PartialEq)]
pub struct Request {
    pub minutes: u32,
    pub situation: String, // waiting|crowd|night|work|commute|home
    pub intensity: u32,    // self-declared, 1..=10
}

#[derive(Debug, Clone, PartialEq)]
pub struct GroundStep {
    pub sense: &'static str, // see|touch|hear|smell|taste
    pub count: u32,          // 5,4,3,2,1
    pub secs_per_item: u32,
    pub total_secs: u32,
}

#[derive(Debug, Clone, PartialEq)]
pub struct Session {
    pub minutes: u32,
    pub situation: String,
    pub intensity: u32,
    pub band: &'static str, // low|moderate|high|very_high
    pub total_secs: u32,
    pub grounding_secs: u32,
    pub grounding: Vec<GroundStep>,
    pub breathing_secs: u32,
    pub breathing_cycles: u32,
    pub breathing_pause_secs: u32,
    pub card_secs: u32,
    pub card: Vec<&'static str>,
    pub closing_secs: u32,
    pub checklist: Vec<&'static str>,
    /// True when intensity is high: the session must show the support path.
    pub support_path: bool,
}

/// Accept English keys plus Portuguese/Spanish aliases from the UI/CLI.
pub fn normalize_situation(raw: &str) -> Option<&'static str> {
    match raw.trim().to_lowercase().as_str() {
        "waiting" | "espera" => Some("waiting"),
        "crowd" | "multidão" | "multidao" | "multitud" => Some("crowd"),
        "night" | "noite" | "noche" => Some("night"),
        "work" | "trabalho" | "trabajo" => Some("work"),
        "commute" | "deslocamento" | "desplazamiento" => Some("commute"),
        "home" | "casa" => Some("home"),
        _ => None,
    }
}

pub fn band(intensity: u32) -> &'static str {
    match intensity {
        0..=3 => "low",
        4..=6 => "moderate",
        7..=8 => "high",
        _ => "very_high",
    }
}

/// Practical, situation-specific card (i18n keys; no therapeutic claims).
pub fn card_for(situation: &str) -> Vec<&'static str> {
    match situation {
        "waiting" => vec!["wait_anchor", "wait_phone_down", "wait_timebox"],
        "crowd" => vec!["crowd_edge", "crowd_exit", "crowd_one_focus"],
        "night" => vec!["night_dim", "night_write_down", "night_screens"],
        "work" => vec!["work_step_away", "work_one_task", "work_tell_someone"],
        "commute" => vec!["commute_seat", "commute_count_stops", "commute_plan_arrival"],
        _ => vec!["home_change_room", "home_cold_water", "home_message_friend"],
    }
}

pub fn checklist_for(support_path: bool) -> Vec<&'static str> {
    let mut v = vec![
        "check_grounding",
        "check_breathing",
        "check_card",
        "check_water",
        "check_next_step",
    ];
    if support_path {
        v.push("check_support_person");
    }
    v
}

/// Build the session. Block shares: grounding 35%, breathing 35%,
/// situation card 15%, closing 15% — rounding remainder goes to breathing,
/// so the blocks always sum to exactly `minutes * 60` seconds.
pub fn build_session(req: &Request) -> Result<Session, String> {
    if !(2..=30).contains(&req.minutes) {
        return Err("minutes must be between 2 and 30".into());
    }
    if !(1..=10).contains(&req.intensity) {
        return Err("intensity must be between 1 and 10".into());
    }
    let situation = normalize_situation(&req.situation)
        .ok_or_else(|| format!("unknown situation: {}", req.situation))?;

    let total = req.minutes * 60;
    let grounding_secs = total * 35 / 100;
    let card_secs = total * 15 / 100;
    let closing_secs = total * 15 / 100;
    let breathing_secs = total - grounding_secs - card_secs - closing_secs;

    // 5-4-3-2-1: 15 items share the grounding block; the per-item pace is
    // the floor, and each step total is count * pace (last step absorbs the
    // remainder so step totals sum to the block).
    let senses = [("see", 5u32), ("touch", 4), ("hear", 3), ("smell", 2), ("taste", 1)];
    let pace = grounding_secs / 15;
    let mut grounding = Vec::new();
    let mut used = 0u32;
    for (i, (sense, count)) in senses.iter().enumerate() {
        let step_total = if i == senses.len() - 1 {
            grounding_secs - used
        } else {
            count * pace
        };
        used += step_total;
        grounding.push(GroundStep {
            sense,
            count: *count,
            secs_per_item: pace,
            total_secs: step_total,
        });
    }

    let cycle = INHALE_SECS + EXHALE_SECS;
    let breathing_cycles = breathing_secs / cycle;
    let breathing_pause_secs = breathing_secs - breathing_cycles * cycle;

    let support_path = req.intensity >= HIGH_INTENSITY;
    Ok(Session {
        minutes: req.minutes,
        situation: situation.to_string(),
        intensity: req.intensity,
        band: band(req.intensity),
        total_secs: total,
        grounding_secs,
        grounding,
        breathing_secs,
        breathing_cycles,
        breathing_pause_secs,
        card_secs,
        card: card_for(situation),
        closing_secs,
        checklist: checklist_for(support_path),
        support_path,
    })
}

pub fn demo_request() -> Request {
    // Fixed fictional demo (reference date 2026-12-17). Intensity 8 on
    // purpose: the demo itself shows the high-intensity support path.
    Request { minutes: 6, situation: "crowd".into(), intensity: 8 }
}

fn keys_json(keys: &[&str]) -> String {
    keys.iter().map(|k| format!("\"{}\"", k)).collect::<Vec<_>>().join(",")
}

pub fn session_json(s: &Session) -> String {
    let steps: Vec<String> = s
        .grounding
        .iter()
        .map(|g| {
            format!(
                "{{\"sense\":\"{}\",\"count\":{},\"secs_per_item\":{},\"total_secs\":{}}}",
                g.sense, g.count, g.secs_per_item, g.total_secs
            )
        })
        .collect();
    format!(
        "{{\"agent\":\"ara1123\",\"date\":\"2026-12-17\",\"minutes\":{},\"situation\":\"{}\",\"intensity\":{},\"band\":\"{}\",\"total_secs\":{},\"grounding_secs\":{},\"grounding\":[{}],\"breathing_secs\":{},\"breathing_cycles\":{},\"inhale_secs\":{},\"exhale_secs\":{},\"breathing_pause_secs\":{},\"card_secs\":{},\"card\":[{}],\"closing_secs\":{},\"checklist\":[{}],\"support_path\":{}}}",
        s.minutes, s.situation, s.intensity, s.band, s.total_secs,
        s.grounding_secs, steps.join(","), s.breathing_secs, s.breathing_cycles,
        INHALE_SECS, EXHALE_SECS, s.breathing_pause_secs, s.card_secs,
        keys_json(&s.card), s.closing_secs, keys_json(&s.checklist), s.support_path
    )
}
