use ara1123::grafico::chart_svg;
use ara1123::json::parse_request;
use ara1123::nucleo::{
    band, build_session, card_for, demo_request, normalize_situation, session_json, Request,
    SITUATIONS,
};
use ara1123::web::PAGE;

fn req(minutes: u32, situation: &str, intensity: u32) -> Request {
    Request { minutes, situation: situation.into(), intensity }
}

#[test]
fn demo_session() {
    let s = build_session(&demo_request()).unwrap();
    assert_eq!(s.minutes, 6);
    assert_eq!(s.situation, "crowd");
    assert_eq!(s.intensity, 8);
    assert_eq!(s.band, "high");
    assert_eq!(s.total_secs, 360);
    assert_eq!(s.grounding_secs, 126);
    assert_eq!(s.breathing_secs, 126);
    assert_eq!(s.card_secs, 54);
    assert_eq!(s.closing_secs, 54);
    assert_eq!(s.breathing_cycles, 12);
    assert_eq!(s.breathing_pause_secs, 6);
    assert!(s.support_path, "demo intensity 8 must show the support path");
    assert!(s.checklist.contains(&"check_support_person"));
}

#[test]
fn total_duration_always_respected() {
    for minutes in 2..=30 {
        let s = build_session(&req(minutes, "home", 3)).unwrap();
        assert_eq!(s.total_secs, minutes * 60);
        assert_eq!(
            s.grounding_secs + s.breathing_secs + s.card_secs + s.closing_secs,
            s.total_secs,
            "blocks must sum to the total for {minutes} min"
        );
        let steps: u32 = s.grounding.iter().map(|g| g.total_secs).sum();
        assert_eq!(steps, s.grounding_secs);
        assert_eq!(s.breathing_cycles * 10 + s.breathing_pause_secs, s.breathing_secs);
    }
}

#[test]
fn grounding_sequence_54321() {
    let s = build_session(&req(10, "waiting", 5)).unwrap();
    let counts: Vec<u32> = s.grounding.iter().map(|g| g.count).collect();
    assert_eq!(counts, vec![5, 4, 3, 2, 1]);
    let senses: Vec<&str> = s.grounding.iter().map(|g| g.sense).collect();
    assert_eq!(senses, vec!["see", "touch", "hear", "smell", "taste"]);
    assert_eq!(s.grounding.iter().map(|g| g.count).sum::<u32>(), 15);
}

#[test]
fn intensity_bands_and_support_path() {
    assert_eq!(band(1), "low");
    assert_eq!(band(4), "moderate");
    assert_eq!(band(7), "high");
    assert_eq!(band(10), "very_high");
    assert!(!build_session(&req(5, "night", 6)).unwrap().support_path);
    assert!(build_session(&req(5, "night", 7)).unwrap().support_path);
    assert!(build_session(&req(5, "night", 10)).unwrap().support_path);
    let calm = build_session(&req(5, "night", 2)).unwrap();
    assert_eq!(calm.checklist.len(), 5);
    assert!(!calm.checklist.contains(&"check_support_person"));
}

#[test]
fn situation_cards_and_aliases() {
    for sit in SITUATIONS {
        let card = card_for(sit);
        assert_eq!(card.len(), 3, "{sit}");
        let s = build_session(&req(4, sit, 4)).unwrap();
        assert_eq!(s.card, card);
    }
    assert_eq!(normalize_situation("multidão"), Some("crowd"));
    assert_eq!(normalize_situation("noite"), Some("night"));
    assert_eq!(normalize_situation("desplazamiento"), Some("commute"));
    assert_eq!(normalize_situation("casa"), Some("home"));
    assert_eq!(normalize_situation("moon"), None);
}

#[test]
fn errors() {
    assert!(build_session(&req(1, "home", 5)).is_err());
    assert!(build_session(&req(31, "home", 5)).is_err());
    assert!(build_session(&req(5, "home", 0)).is_err());
    assert!(build_session(&req(5, "home", 11)).is_err());
    assert!(build_session(&req(5, "moon", 5)).is_err());
    assert!(parse_request("{}").is_err());
    assert!(parse_request("{\"minutes\":6.5,\"situation\":\"home\",\"intensity\":3}").is_err());
}

#[test]
fn parse_example_and_json() {
    let raw = std::fs::read_to_string("exemplo/sessao.json").unwrap();
    let r = parse_request(&raw).unwrap();
    let s = build_session(&r).unwrap();
    let j = session_json(&s);
    assert!(j.contains("\"agent\":\"ara1123\""));
    assert!(j.contains("\"total_secs\":360"));
    assert!(j.contains("\"breathing_cycles\":12"));
    assert!(j.contains("\"support_path\":true"));
}

#[test]
fn chart_deterministic() {
    assert_eq!(chart_svg(), chart_svg());
    assert!(chart_svg().contains("ARA 1123"));
    assert!(chart_svg().contains("126s"));
}

#[test]
fn trilingual_page() {
    for needle in [
        "en:{", "pt:{", "es:{", "localStorage", "ara1123-lang",
        "data-lang=\"en\"", "data-lang=\"pt\"", "data-lang=\"es\"",
        "data-circle", "/api/support", "/api/demo",
    ] {
        assert!(PAGE.contains(needle), "missing {needle}");
    }
    // Same key set in the three dictionaries: each key appears once per lang.
    let keys = [
        "title", "subtitle", "limits_title", "limits", "crisis_title", "crisis",
        "hero_title", "hero_hint", "see", "touch", "hear", "smell", "taste",
        "reset", "counted", "form_title", "minutes", "situation", "intensity",
        "intensity_hint", "build", "sit_waiting", "sit_crowd", "sit_night",
        "sit_work", "sit_commute", "sit_home", "band_low", "band_moderate",
        "band_high", "band_very_high", "session_title", "total", "grounding",
        "breathing", "cycles", "inhale", "exhale", "pause", "card", "closing",
        "per_item", "seconds", "checklist", "progress", "done_msg", "ok", "err",
        "wait_anchor", "wait_phone_down", "wait_timebox", "crowd_edge",
        "crowd_exit", "crowd_one_focus", "night_dim", "night_write_down",
        "night_screens", "work_step_away", "work_one_task", "work_tell_someone",
        "commute_seat", "commute_count_stops", "commute_plan_arrival",
        "home_change_room", "home_cold_water", "home_message_friend",
        "check_grounding", "check_breathing", "check_card", "check_water",
        "check_next_step", "check_support_person", "closing_text", "footer_note",
    ];
    assert_eq!(keys.len(), 74);
    for key in keys {
        let n = PAGE.matches(&format!("\n  {}:\"", key)).count();
        assert_eq!(n, 3, "key {key} must exist in en/pt/es");
    }
}

#[test]
fn mental_health_limits_in_page() {
    // Explicit limits + crisis path in the three languages, CVV 188 included.
    for needle in [
        "NOT therapy", "does NOT diagnose", "does NOT replace a mental-health professional",
        "NÃO é terapia", "NÃO diagnostica", "NÃO substitui um profissional de saúde mental",
        "NO es terapia", "NO diagnostica", "NO sustituye a un profesional de salud mental",
        "No effect is promised", "Nenhum efeito é prometido", "No se promete ningún efecto",
    ] {
        assert!(PAGE.contains(needle), "missing limit: {needle}");
    }
    assert!(PAGE.matches("CVV 188").count() >= 6, "CVV 188 in limits+crisis x3 langs");
}

#[test]
fn readmes_trilingual() {
    for f in ["README.md", "README.pt-BR.md", "README.es.md"] {
        let txt = std::fs::read_to_string(f).unwrap();
        for link in ["README.pt-BR.md", "README.es.md", "assets/demo.gif", "assets/print.png",
                     "assets/grafico.svg", "CVV 188", "11230"] {
            assert!(txt.contains(link), "{f} missing {link}");
        }
    }
}
