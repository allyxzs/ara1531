//! Minimal extractor for flat document objects (no external crates).
use crate::nucleo::Doc;
fn field_str(obj: &str, key: &str) -> String {
    let pat = format!("\"{}\"", key);
    if let Some(p) = obj.find(&pat) {
        if let Some(c) = obj[p..].find(':') {
            let rest = obj[p + c + 1..].trim_start();
            if let Some(r) = rest.strip_prefix('"') {
                let mut out = String::new(); let mut esc = false;
                for ch in r.chars() {
                    if esc { out.push(ch); esc = false; }
                    else if ch == '\\' { esc = true; }
                    else if ch == '"' { break; }
                    else { out.push(ch); }
                }
                return out;
            }
        }
    }
    String::new()
}
fn field_num(obj: &str, key: &str) -> i64 {
    let pat = format!("\"{}\"", key);
    if let Some(p) = obj.find(&pat) {
        if let Some(c) = obj[p..].find(':') {
            let rest = obj[p + c + 1..].trim_start();
            let num: String = rest.chars().take_while(|ch| ch.is_ascii_digit() || *ch == '-').collect();
            return num.parse().unwrap_or(0);
        }
    }
    0
}
pub fn parse_docs(raw: &str) -> Result<Vec<Doc>, String> {
    let mut docs = Vec::new(); let mut depth = 0; let mut start: Option<usize> = None; let mut in_str = false; let mut esc = false;
    for (i, ch) in raw.char_indices() {
        if in_str { if esc { esc = false; } else if ch == '\\' { esc = true; } else if ch == '"' { in_str = false; } continue; }
        match ch {
            '"' => in_str = true,
            '{' => { depth += 1; if depth == 2 { start = Some(i); } }
            '}' => { if depth == 2 { if let Some(s) = start.take() {
                let obj = &raw[s..=i];
                docs.push(Doc { title: field_str(obj, "title"), kind: field_str(obj, "kind"),
                    status: { let v = field_str(obj, "status"); if v.is_empty() { "missing".into() } else { v } },
                    age_days: field_num(obj, "ageDays") });
            } } depth -= 1; }
            _ => {}
        }
    }
    if docs.is_empty() { return Err("documents must be a non-empty list".into()); }
    Ok(docs)
}
