use ara1123::grafico::chart_svg;
use ara1123::json::parse_request;
use ara1123::nucleo::{build_session, demo_request, session_json, Session};
use ara1123::web::PAGE;
use std::io::{Read, Write};
use std::net::TcpListener;

fn mmss(secs: u32) -> String {
    format!("{}:{:02}", secs / 60, secs % 60)
}

fn show(s: &Session, lang: &str) {
    let (title, limits, crisis) = match lang {
        "pt" => (
            "ARA 1123 — Apoio de Ansiedade (demo, 2026-12-17)",
            "Limites: apoio prático de autocuidado; NÃO é terapia, NÃO diagnostica e NÃO substitui profissional de saúde mental. Nenhum efeito é prometido.",
            "INTENSIDADE ALTA — caminho de ajuda: procure um profissional de saúde mental, uma pessoa de confiança e o serviço de emergência local se houver risco de se machucar ou machucar outros. No Brasil, CVV 188 é gratuito e funciona 24h.",
        ),
        "es" => (
            "ARA 1123 — Apoyo para la Ansiedad (demo, 2026-12-17)",
            "Límites: apoyo práctico de autocuidado; NO es terapia, NO diagnostica y NO sustituye a un profesional de salud mental. No se promete ningún efecto.",
            "INTENSIDAD ALTA — ruta de ayuda: busca un profesional de salud mental, una persona de confianza y el servicio de emergencia local si hay riesgo de lastimarte o lastimar a otros. En Brasil, el CVV 188 es gratuito y funciona las 24 h.",
        ),
        _ => (
            "ARA 1123 — Anxiety Support (demo, 2026-12-17)",
            "Limits: practical self-care support; NOT therapy, does NOT diagnose and does NOT replace a mental-health professional. No effect is promised.",
            "HIGH INTENSITY — support path: reach out to a mental-health professional, a trusted person and your local emergency service if there is any risk of hurting yourself or others. In Brazil, CVV 188 is free and available 24h.",
        ),
    };
    println!("{}", title);
    println!(
        "{} min · situation {} · self-declared intensity {}/10 ({}) · total {}",
        s.minutes, s.situation, s.intensity, s.band, mmss(s.total_secs)
    );
    let steps: Vec<String> = s
        .grounding
        .iter()
        .map(|g| format!("{} {} ({}s each)", g.count, g.sense, g.secs_per_item))
        .collect();
    println!("- grounding 5-4-3-2-1 [{}]: {}", mmss(s.grounding_secs), steps.join(" · "));
    println!(
        "- paced breathing [{}]: {} cycles ({}s in / {}s out) + {}s quiet pause",
        mmss(s.breathing_secs),
        s.breathing_cycles,
        ara1123::nucleo::INHALE_SECS,
        ara1123::nucleo::EXHALE_SECS,
        s.breathing_pause_secs
    );
    println!("- situation card [{}]: {}", mmss(s.card_secs), s.card.join(", "));
    println!("- closing [{}]: name where you are, the time, one small next step", mmss(s.closing_secs));
    println!("checklist: {}", s.checklist.join(", "));
    if s.support_path {
        println!("{}", crisis);
    }
    println!("{}", limits);
}

fn respond(stream: &mut std::net::TcpStream, code: &str, ctype: &str, body: &str) {
    let _ = write!(
        stream,
        "HTTP/1.1 {}\r\nContent-Type: {}\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{}",
        code, ctype, body.len(), body
    );
}

fn serve() {
    let listener = TcpListener::bind("127.0.0.1:11230").expect("bind 127.0.0.1:11230");
    println!("ARA 1123 Anxiety Support at http://127.0.0.1:11230");
    for stream in listener.incoming() {
        let mut stream = match stream {
            Ok(s) => s,
            Err(_) => continue,
        };
        // Read headers + full body (Content-Length), packets may arrive split.
        let mut raw: Vec<u8> = Vec::new();
        let mut buf = [0u8; 8192];
        loop {
            let n = stream.read(&mut buf).unwrap_or(0);
            if n == 0 {
                break;
            }
            raw.extend_from_slice(&buf[..n]);
            let text = String::from_utf8_lossy(&raw);
            if let Some(pos) = text.find("\r\n\r\n") {
                let want: usize = text[..pos]
                    .lines()
                    .find_map(|l| {
                        l.to_lowercase()
                            .strip_prefix("content-length:")
                            .and_then(|v| v.trim().parse().ok())
                    })
                    .unwrap_or(0);
                if raw.len() >= pos + 4 + want {
                    break;
                }
            }
            if raw.len() > 1_000_000 {
                break;
            }
        }
        let req = String::from_utf8_lossy(&raw).to_string();
        let first = req.lines().next().unwrap_or("").to_string();
        if first.starts_with("GET /api/health") {
            respond(
                &mut stream,
                "200 OK",
                "application/json",
                "{\"ok\":true,\"agente\":\"ara1123\",\"porta\":11230}",
            );
        } else if first.starts_with("GET /api/demo") {
            let s = build_session(&demo_request()).unwrap();
            respond(&mut stream, "200 OK", "application/json", &session_json(&s));
        } else if first.starts_with("POST /api/support") {
            let body = req.split("\r\n\r\n").nth(1).unwrap_or("");
            match parse_request(body).and_then(|r| build_session(&r)) {
                Ok(s) => respond(&mut stream, "200 OK", "application/json", &session_json(&s)),
                Err(e) => respond(
                    &mut stream,
                    "400 Bad Request",
                    "application/json",
                    &format!("{{\"error\":\"{}\"}}", e),
                ),
            }
        } else if first.starts_with("GET / ") || first.starts_with("GET /index") {
            respond(&mut stream, "200 OK", "text/html; charset=utf-8", PAGE);
        } else {
            respond(
                &mut stream,
                "404 Not Found",
                "application/json",
                "{\"error\":\"not found\"}",
            );
        }
    }
}

fn main() {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let lang = args
        .windows(2)
        .find(|w| w[0] == "--lang")
        .map(|w| w[1].as_str())
        .unwrap_or("en");
    let cmd = args.first().map(|s| s.as_str()).unwrap_or("demo");
    match cmd {
        "--version" | "version" => println!("ara1123 1.0.0"),
        "demo" => show(&build_session(&demo_request()).unwrap(), lang),
        "support" | "apoio" => {
            let path = args.get(1).expect("usage: ara1123 support exemplo/sessao.json");
            let raw = std::fs::read_to_string(path).expect("read example");
            let req = parse_request(&raw).expect("parse request");
            show(&build_session(&req).expect("build session"), lang);
        }
        "grafico" => {
            let out = args.get(1).map(|s| s.as_str()).unwrap_or("assets/grafico.svg");
            std::fs::write(out, chart_svg()).expect("write chart");
            println!("wrote {}", out);
        }
        "serve" => serve(),
        _ => {
            eprintln!("commands: demo | support <file.json> | grafico [out.svg] | serve | --version [--lang en|pt|es]");
            std::process::exit(2);
        }
    }
}
