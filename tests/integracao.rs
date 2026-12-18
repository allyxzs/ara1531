use ara1531::grafico::chart_svg;
use ara1531::json::parse_docs;
use ara1531::nucleo::{analyze, demo_docs, summary_json};
use ara1531::web::PAGE;
#[test]
fn demo_score_and_flags() {
    let s = analyze(&demo_docs()).unwrap();
    assert_eq!(s.count, 5); assert_eq!(s.red_flags, 1); assert_eq!(s.essential_present, 3);
    assert_eq!(s.score, 50);
    assert!(s.warnings.iter().any(|w| w.contains("Red flag")));
    assert!(s.warnings.iter().any(|w| w.contains("stale")));
}
#[test]
fn parse_example_shape() {
    let raw = std::fs::read_to_string("exemplo/titulos.json").unwrap();
    let docs = parse_docs(&raw).unwrap(); assert_eq!(docs.len(), 5);
    assert!(parse_docs("{\"documents\":[]}").is_err());
}
#[test]
fn chart_and_json() {
    assert_eq!(chart_svg(), chart_svg()); assert!(chart_svg().contains("<svg"));
    let j = summary_json(&analyze(&demo_docs()).unwrap());
    assert!(j.contains("\"score\":50"));
}
#[test]
fn i18n_and_readmes() {
    for needle in ["\"en\"", "\"pt\"", "\"es\"", "localStorage", "data-lang=\"pt\""] {
        assert!(PAGE.contains(needle), "missing {}", needle);
    }
    // same key count per language: count occurrences of a known key set marker
    assert_eq!(PAGE.matches("\"disclaimer\":").count(), 3);
    assert_eq!(PAGE.matches("\"subtitle\":").count(), 3);
    for f in ["README.md", "README.pt-BR.md", "README.es.md"] {
        let txt = std::fs::read_to_string(f).unwrap();
        for o in ["README.md", "README.pt-BR.md", "README.es.md", "demo.gif"] { assert!(txt.contains(o)); }
    }
}
