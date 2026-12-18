//! Deterministic SVG: agents per theme, amber bars on slate (courthouse plaque style).
use crate::nucleo::themes;
const AMBERS: &[&str] = &["#f59e0b","#fbbf24","#d97706","#fcd34d","#b45309","#fde68a"];
pub fn chart_svg() -> String {
    let th = themes(); let (w, rowh) = (1020, 34); let h = 100 + th.len() as i32 * rowh;
    let mut s = format!("<svg xmlns=\"http://www.w3.org/2000/svg\" width=\"{}\" height=\"{}\" viewBox=\"0 0 {} {}\">\n<rect width=\"100%\" height=\"100%\" fill=\"#0b0f16\"/>\n<rect x=\"14\" y=\"14\" width=\"{}\" height=\"{}\" fill=\"none\" stroke=\"#f59e0b\" stroke-width=\"2\"/>\n<text x=\"40\" y=\"52\" fill=\"#fbbf24\" font-family=\"Georgia,serif\" font-size=\"25\" font-weight=\"bold\">ARA 15xx — agents per theme / agentes por tema</text>\n", w, h, w, h, w - 28, h - 28);
    for (i, (theme, count)) in th.iter().enumerate() {
        let y = 78 + i as i32 * rowh; let bw = (*count as i32) * 30; let c = AMBERS[i % AMBERS.len()];
        s += &format!("<text x=\"40\" y=\"{}\" fill=\"#e8e2d4\" font-family=\"Georgia,serif\" font-size=\"15\">{}</text><rect x=\"400\" y=\"{}\" width=\"{}\" height=\"20\" rx=\"4\" fill=\"{}\"/><text x=\"{}\" y=\"{}\" fill=\"#ffffff\" font-family=\"sans-serif\" font-size=\"15\" font-weight=\"bold\">{}</text>\n",
            y + 16, theme, y, bw, c, 412 + bw, y + 16, count);
    }
    s += "</svg>\n"; s
}
