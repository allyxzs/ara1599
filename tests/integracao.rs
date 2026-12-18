use ara1599::catalogo::CATALOG;
use ara1599::grafico::chart_svg;
use ara1599::nucleo::{languages, normalize, result_json, search, themes};
use ara1599::web::PAGE;

#[test]
fn catalog_has_99_entries_1500_to_1598_without_gaps() {
    assert_eq!(CATALOG.len(), 99);
    for (i, e) in CATALOG.iter().enumerate() { assert_eq!(e.n, 1500 + i as u32); }
    assert_eq!(CATALOG[0].name, "Tradutor Jurídico · Direitos do Consumidor");
    assert_eq!(CATALOG[0].desc, "traduz direitos do consumidor para linguagem simples");
    assert_eq!(CATALOG[98].name, "Community Legal Clinic Planner");
    assert!(CATALOG.iter().all(|e| e.n != 1599), "hub itself is not cataloged");
}

#[test]
fn language_counters_sum_to_99() {
    let la = languages();
    assert_eq!(la.len(), 4);
    assert_eq!(la.iter().map(|t| t.1).sum::<usize>(), 99);
    for (l, c) in [("Go", 25), ("TypeScript", 25), ("Python", 25), ("Rust", 24)] {
        assert!(la.iter().any(|t| t.0 == l && t.1 == c), "lang {l}");
    }
    // rotation n%4: 0=Go, 1=TypeScript, 2=Python, 3=Rust
    for e in CATALOG {
        let want = match e.n % 4 { 0 => "Go", 1 => "TypeScript", 2 => "Python", _ => "Rust" };
        assert_eq!(e.lang, want, "ara{}", e.n);
    }
}

#[test]
fn theme_counts_sum_to_99() {
    let th = themes();
    assert_eq!(th.len(), 15);
    assert_eq!(th.iter().map(|t| t.1).sum::<usize>(), 99);
    for (t, c) in [("consumer", 19), ("civic", 10), ("process", 10), ("inclusion", 9),
                   ("work", 8), ("family", 7), ("business", 6), ("housing", 5),
                   ("creators", 5), ("education", 5), ("property", 4), ("mobility", 4),
                   ("digital", 3), ("health", 2), ("environment", 2)] {
        assert!(th.iter().any(|x| x.0 == t && x.1 == c), "theme {t}");
    }
}

#[test]
fn search_by_term_language_theme_and_number() {
    assert_eq!(search("", "Go", "").len(), 25);
    assert_eq!(search("", "Rust", "process").len(), 3);
    assert_eq!(search("", "", "consumer").len(), 19);
    assert_eq!(search("consumidor", "", "").len(), 1);
    assert_eq!(search("juridico", "", "").len(), 1); // accent-insensitive
    assert_eq!(search("1598", "", "").len(), 1);
    assert_eq!(search("inexistente-zzz", "", "").len(), 0);
    assert_eq!(normalize("Jurídico Ç"), "juridico c");
}

#[test]
fn links_are_github_repos() {
    for e in CATALOG { assert_eq!(e.url(), format!("https://github.com/allyxzs/ara{}", e.n)); }
    let j = result_json("", "Rust", "process");
    assert!(j.contains("\"total\":99") && j.contains("\"count\":3")
        && j.contains("https://github.com/allyxzs/ara1503") && j.contains("\"languages\""));
}

#[test]
fn chart_is_deterministic() {
    assert_eq!(chart_svg(), chart_svg());
    assert!(chart_svg().contains("consumer") && chart_svg().contains("ARA 15xx"));
}

#[test]
fn page_is_trilingual_with_legal_disclaimer() {
    for marker in ["data-lang=\"en\"", "data-lang=\"pt\"", "data-lang=\"es\"",
                   "localStorage.getItem(\"ara1599-lang\")", "localStorage.setItem(\"ara1599-lang\""] {
        assert!(PAGE.contains(marker), "missing {marker}");
    }
    let keys = ["title", "subtitle", "search", "placeholder", "all", "all_langs", "agents",
                "themes", "languages", "showing", "of", "open", "catalog_note", "try_title",
                "tryhint", "run", "ok", "err", "disclaimer", "limits"];
    let en = PAGE.split("\"pt\": {").next().unwrap();
    let pt = PAGE.split("\"pt\": {").nth(1).unwrap().split("\"es\": {").next().unwrap();
    let es = PAGE.split("\"es\": {").nth(1).unwrap().split("THEME_I18N").next().unwrap();
    for k in keys {
        let pat = format!("\"{}\":", k);
        assert!(en.contains(&pat) && pt.contains(&pat) && es.contains(&pat), "key {k}");
    }
    assert!(PAGE.contains("not legal advice") && PAGE.contains("Não são aconselhamento jurídico")
        && PAGE.contains("No son asesoramiento jurídico"));
    for slug in ["consumer", "process", "housing", "work", "digital", "civic", "family",
                 "property", "mobility", "health", "inclusion", "education", "business",
                 "creators", "environment"] {
        assert_eq!(PAGE.matches(&format!("\"{}\":", slug)).count(), 3, "theme label {slug} x3");
    }
}

#[test]
fn readmes_exist_and_link() {
    for f in ["README.md", "README.pt-BR.md", "README.es.md"] {
        let s = std::fs::read_to_string(f).unwrap_or_else(|_| panic!("{f}"));
        assert!(s.contains("README.pt-BR.md") && s.contains("README.es.md") && s.contains("assets/demo.gif"), "{f}");
    }
}
