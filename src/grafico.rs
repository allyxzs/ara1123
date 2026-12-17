use crate::nucleo::{build_session, demo_request};

/// Session timeline of the fixed demo (6 min, crowd, intensity 8),
/// deterministic byte-for-byte. Teal palette, matching the web UI.
pub fn chart_svg() -> String {
    let s = build_session(&demo_request()).expect("demo request is valid");
    let blocks = [
        ("Grounding 5-4-3-2-1", s.grounding_secs, "#2dd4bf"),
        ("Paced breathing", s.breathing_secs, "#14b8a6"),
        ("Situation card", s.card_secs, "#5eead4"),
        ("Closing", s.closing_secs, "#0d9488"),
    ];
    let mut out = String::new();
    out.push_str("<svg xmlns=\"http://www.w3.org/2000/svg\" viewBox=\"0 0 880 430\" role=\"img\" aria-label=\"ARA 1123 demo session timeline\">\n");
    out.push_str("<rect width=\"880\" height=\"430\" fill=\"#04211d\"/><text x=\"40\" y=\"48\" font-family=\"monospace\" font-size=\"24\" font-weight=\"700\" fill=\"#ecfdf9\">ARA 1123 — Demo session timeline (6 min, crowd, intensity 8/10)</text>\n");
    // Stacked timeline bar, widths proportional to block seconds.
    let (x0, w_total) = (40.0f64, 800.0f64);
    let mut x = x0;
    for (_, secs, color) in &blocks {
        let w = *secs as f64 / s.total_secs as f64 * w_total;
        out.push_str(&format!(
            "<rect x=\"{:.1}\" y=\"78\" width=\"{:.1}\" height=\"46\" rx=\"10\" fill=\"{}\"/>\n",
            x, w, color
        ));
        x += w;
    }
    for (i, (label, secs, color)) in blocks.iter().enumerate() {
        let y = 168 + i * 58;
        let w = *secs as f64 / s.total_secs as f64 * 460.0;
        out.push_str(&format!(
            "<circle cx=\"56\" cy=\"{}\" r=\"11\" fill=\"{}\"/><text x=\"80\" y=\"{}\" font-family=\"monospace\" font-size=\"17\" fill=\"#ccfbf1\">{}</text>",
            y + 6, color, y + 12, label
        ));
        out.push_str(&format!(
            "<rect x=\"330\" y=\"{}\" width=\"{:.1}\" height=\"26\" rx=\"8\" fill=\"{}\"/>",
            y - 6, w, color
        ));
        out.push_str(&format!(
            "<text x=\"{:.1}\" y=\"{}\" font-family=\"monospace\" font-size=\"16\" font-weight=\"700\" fill=\"#ffffff\">{}s</text>\n",
            342.0 + w, y + 12, secs
        ));
    }
    out.push_str(&format!(
        "<text x=\"40\" y=\"408\" font-family=\"monospace\" font-size=\"15\" fill=\"#99f6e4\">Total {}s · {} breathing cycles ({}s in / {}s out) · support path shown (high intensity)</text>\n",
        s.total_secs, s.breathing_cycles, crate::nucleo::INHALE_SECS, crate::nucleo::EXHALE_SECS
    ));
    out.push_str("</svg>\n");
    out
}
