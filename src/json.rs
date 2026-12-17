//! Minimal JSON helpers (no external crates): parse one session request.
use crate::nucleo::Request;

pub fn escape(s: &str) -> String {
    s.replace('\\', "\\\\").replace('"', "\\\"")
}

fn field_str(obj: &str, key: &str) -> Option<String> {
    let pat = format!("\"{}\"", key);
    let i = obj.find(&pat)? + pat.len();
    let rest = obj[i..].trim_start().strip_prefix(':')?.trim_start();
    let rest = rest.strip_prefix('"')?;
    let end = rest.find('"')?;
    Some(rest[..end].to_string())
}

fn field_num(obj: &str, key: &str) -> Option<f64> {
    let pat = format!("\"{}\"", key);
    let i = obj.find(&pat)? + pat.len();
    let rest = obj[i..].trim_start().strip_prefix(':')?.trim_start();
    let mut end = 0;
    for (j, c) in rest.char_indices() {
        if c.is_ascii_digit() || c == '.' || c == '-' {
            end = j + c.len_utf8();
        } else {
            break;
        }
    }
    if end == 0 {
        return None;
    }
    rest[..end].parse().ok()
}

/// Parse {"minutes":6,"situation":"crowd","intensity":8}.
pub fn parse_request(input: &str) -> Result<Request, String> {
    let minutes = field_num(input, "minutes").ok_or("missing minutes")?;
    let intensity = field_num(input, "intensity").ok_or("missing intensity")?;
    let situation = field_str(input, "situation").ok_or("missing situation")?;
    if minutes.fract() != 0.0 || intensity.fract() != 0.0 {
        return Err("minutes and intensity must be whole numbers".into());
    }
    Ok(Request {
        minutes: minutes as u32,
        situation,
        intensity: intensity as u32,
    })
}
