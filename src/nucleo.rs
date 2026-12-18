//! Due-diligence core: essential set, red flags, readiness score.
#[derive(Clone, Debug)]
pub struct Doc { pub title: String, pub kind: String, pub status: String, pub age_days: i64 }
#[derive(Debug)]
pub struct Summary { pub count: usize, pub score: i64, pub red_flags: usize, pub essential_present: usize,
    pub items: Vec<(String, String, String, f64)>, pub warnings: Vec<String> }
pub const ESSENTIAL: [&str; 5] = ["registry", "lien", "tax", "seller", "condo"];
pub fn demo_docs() -> Vec<Doc> {
    vec![
        Doc{title:"Updated registry record (matricula)".into(),kind:"registry".into(),status:"ok".into(),age_days:20},
        Doc{title:"Negative lien certificate".into(),kind:"lien".into(),status:"flag".into(),age_days:15},
        Doc{title:"Tax clearance certificate".into(),kind:"tax".into(),status:"ok".into(),age_days:120},
        Doc{title:"Seller ID and marital status".into(),kind:"seller".into(),status:"ok".into(),age_days:5},
        Doc{title:"Condominium debt statement".into(),kind:"condo".into(),status:"missing".into(),age_days:0},
    ]
}
pub fn analyze(docs: &[Doc]) -> Result<Summary, String> {
    if docs.is_empty() { return Err("documents must be a non-empty list".into()); }
    let mut warnings = Vec::new(); let mut red = 0usize; let mut items = Vec::new();
    for d in docs {
        let mut value = 1.0;
        if d.status == "flag" { red += 1; value = 0.0;
            warnings.push(format!("Red flag: {} — resolve/confirm at the registry before any payment.", d.title)); }
        if d.status == "missing" { value = 0.0;
            warnings.push(format!("Missing: {} — request it from the seller/registry.", d.title)); }
        if d.age_days > 90 && d.status == "ok" {
            warnings.push(format!("Possibly stale: {} is {} days old — request a fresh copy.", d.title, d.age_days)); }
        items.push((d.title.clone(), format!("{} · {} days old", d.kind, d.age_days), d.status.clone(), value));
    }
    let essential_present = ESSENTIAL.iter().filter(|k| docs.iter().any(|d| &d.kind == *k && d.status == "ok")).count();
    for k in ESSENTIAL {
        if !docs.iter().any(|d| d.kind == k) {
            warnings.push(format!("Essential document absent from the folder: {}.", k));
        }
    }
    let score = (essential_present as i64 * 100 / ESSENTIAL.len() as i64 - red as i64 * 10).max(0);
    Ok(Summary { count: docs.len(), score, red_flags: red, essential_present, items, warnings })
}
fn esc(s: &str) -> String { s.replace('\\', "\\\\").replace('"', "\\\"") }
pub fn summary_json(s: &Summary) -> String {
    let items: Vec<String> = s.items.iter().map(|(n, d, st, v)| format!(
        "{{\"name\":\"{}\",\"detail\":\"{}\",\"status\":\"{}\",\"value\":{}}}", esc(n), esc(d), esc(st), v)).collect();
    let warns: Vec<String> = s.warnings.iter().map(|w| format!("\"{}\"", esc(w))).collect();
    format!("{{\"count\":{},\"score\":{},\"metrics\":[{{\"key\":\"docs\",\"value\":{}}},{{\"key\":\"red\",\"value\":{}}},{{\"key\":\"essential\",\"value\":\"{}/5\"}}],\"items\":[{}],\"warnings\":[{}]}}",
        s.count, s.score, s.count, s.red_flags, s.essential_present, items.join(","), warns.join(","))
}
