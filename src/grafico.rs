use crate::nucleo::{analyze, demo_docs};
pub fn chart_svg() -> String {
    let s = analyze(&demo_docs()).unwrap(); let mut bars = String::new();
    for (i, (name, _, status, value)) in s.items.iter().enumerate() {
        let w = if *value > 0.0 { 560.0 } else { 8.0 }; let y = 70 + i * 64;
        let color = if i % 2 == 0 { "#34d399" } else { "#fbbf24" };
        let label: String = name.chars().take(44).collect();
        bars.push_str(&format!("<text x=\"30\" y=\"{}\" fill=\"#dbeafe\" font-size=\"17\">{}</text><rect x=\"30\" y=\"{}\" width=\"{:.1}\" height=\"18\" rx=\"9\" fill=\"{}\"/><text x=\"{:.1}\" y=\"{}\" fill=\"#fff\" font-size=\"16\">{}</text>\n",
            y + 22, label, y + 30, w, color, 40.0 + w, y + 45, status));
    }
    let h = 110 + s.items.len() * 64;
    format!("<svg xmlns=\"http://www.w3.org/2000/svg\" width=\"760\" height=\"{}\" viewBox=\"0 0 760 {}\"><rect width=\"760\" height=\"{}\" fill=\"#070b14\"/><text x=\"30\" y=\"42\" fill=\"#fff\" font-size=\"24\" font-weight=\"bold\">ARA 1531 — Property Title Notebook</text>\n{}</svg>\n", h, h, h, bars)
}
