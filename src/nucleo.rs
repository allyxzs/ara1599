//! Search/filter logic over the embedded 15xx catalog (accent-insensitive, offline).
use crate::catalogo::{Entry, CATALOG};

pub fn normalize(s: &str) -> String {
    s.chars().map(|c| match c.to_lowercase().next().unwrap_or(c) {
        'á'|'à'|'â'|'ã'|'ä' => 'a', 'é'|'è'|'ê'|'ë' => 'e', 'í'|'ì'|'î' => 'i',
        'ó'|'ò'|'ô'|'õ'|'ö' => 'o', 'ú'|'ù'|'û'|'ü' => 'u', 'ç' => 'c', 'ñ' => 'n',
        other => other,
    }).collect()
}
fn counts(key: fn(&Entry) -> &'static str) -> Vec<(&'static str, usize)> {
    let mut out: Vec<(&'static str, usize)> = Vec::new();
    for e in CATALOG {
        if let Some(t) = out.iter_mut().find(|t| t.0 == key(e)) { t.1 += 1; } else { out.push((key(e), 1)); }
    }
    out
}
pub fn themes() -> Vec<(&'static str, usize)> { counts(|e| e.theme) }
pub fn languages() -> Vec<(&'static str, usize)> { counts(|e| e.lang) }
pub fn search(query: &str, lang: &str, theme: &str) -> Vec<&'static Entry> {
    let q = normalize(query.trim());
    CATALOG.iter().filter(|e| {
        (lang.is_empty() || normalize(e.lang) == normalize(lang))
            && (theme.is_empty() || normalize(e.theme) == normalize(theme))
            && (q.is_empty() || normalize(&format!("{} {} {} {} ara{}", e.name, e.desc, e.lang, e.theme, e.n)).contains(&q))
    }).collect()
}
pub fn esc(s: &str) -> String {
    s.replace('\\', "\\\\").replace('"', "\\\"").replace('\n', "\\n")
}
pub fn entry_json(e: &Entry) -> String {
    format!("{{\"n\":{},\"repo\":\"{}\",\"name\":\"{}\",\"desc\":\"{}\",\"lang\":\"{}\",\"theme\":\"{}\",\"url\":\"{}\"}}",
        e.n, e.repo(), esc(e.name), esc(e.desc), esc(e.lang), esc(e.theme), e.url())
}
pub fn result_json(query: &str, lang: &str, theme: &str) -> String {
    let hits = search(query, lang, theme);
    let items: Vec<String> = hits.iter().map(|e| entry_json(e)).collect();
    let th: Vec<String> = themes().iter().map(|(t, c)| format!("{{\"theme\":\"{}\",\"count\":{}}}", esc(t), c)).collect();
    let la: Vec<String> = languages().iter().map(|(t, c)| format!("{{\"lang\":\"{}\",\"count\":{}}}", esc(t), c)).collect();
    format!("{{\"total\":{},\"count\":{},\"query\":\"{}\",\"lang\":\"{}\",\"theme\":\"{}\",\"themes\":[{}],\"languages\":[{}],\"agents\":[{}]}}",
        CATALOG.len(), hits.len(), esc(query), esc(lang), esc(theme), th.join(","), la.join(","), items.join(","))
}
/// Extract a string field from a flat JSON object (stdlib only, example input).
pub fn json_string(body: &str, key: &str) -> String {
    let pat = format!("\"{}\"", key);
    if let Some(pos) = body.find(&pat) {
        if let Some(colon) = body[pos + pat.len()..].find(':') {
            let rest = &body[pos + pat.len() + colon + 1..];
            if let Some(start) = rest.find('"') {
                let mut out = String::new(); let mut chars = rest[start + 1..].chars();
                while let Some(c) = chars.next() {
                    match c { '\\' => { if let Some(n) = chars.next() { out.push(n); } }
                              '"' => return out, _ => out.push(c) }
                }
            }
        }
    }
    String::new()
}
