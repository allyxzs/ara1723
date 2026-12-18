use ara1723::grafico::grafico_svg;
use ara1723::nucleo::{analyze, demo_input, parse_input, MatchInput};
use ara1723::web::{handle, health_json, PAGE};
use std::collections::BTreeSet;

#[test]
fn demo_match_math() {
    let r = analyze(&demo_input()).unwrap();
    assert_eq!(r.sets_me, 2);
    assert_eq!(r.sets_opp, 1);
    assert_eq!(r.games_me, 16);
    assert_eq!(r.games_opp, 16);
    assert_eq!(r.momentum, vec![2, -3, 1]);
    assert!((r.ratio - 28.0 / 22.0).abs() < 1e-9);
    assert_eq!(r.best_pattern, "crosscourt");
    assert!(r.grade > 50.0 && r.grade <= 100.0);
}

#[test]
fn recommendations() {
    let mut inp = demo_input();
    inp.winners = 10;
    inp.unforced = 30;
    assert_eq!(analyze(&inp).unwrap().recommendation, "errors");
    let mut inp2 = demo_input();
    inp2.break_won = 1;
    inp2.break_total = 10;
    assert_eq!(analyze(&inp2).unwrap().recommendation, "break");
}

#[test]
fn errors() {
    let mut inp = demo_input();
    inp.sets = vec![];
    assert!(analyze(&inp).is_err());
    let mut inp2 = demo_input();
    inp2.sets = vec![(7, 7)];
    assert!(analyze(&inp2).is_err());
    let mut inp3 = demo_input();
    inp3.break_won = 99;
    assert!(analyze(&inp3).is_err());
    let straight = MatchInput { sets: vec![(6, 0), (6, 1)], ..demo_input() };
    assert_eq!(analyze(&straight).unwrap().sets_me, 2);
}

#[test]
fn parse_example_shape() {
    let text = std::fs::read_to_string("exemplo/partida.json").unwrap();
    let inp = parse_input(&text);
    assert_eq!(inp.sets, vec![(6, 4), (3, 6), (7, 6)]);
    assert_eq!(inp.winners, 28);
    let r = analyze(&inp).unwrap();
    assert_eq!(r.sets_me, 2);
    assert_eq!(r.best_pattern_n, 14);
}

#[test]
fn health_and_routes() {
    assert_eq!(health_json(), "{\"ok\":true,\"agente\":\"ara1723\",\"porta\":17230}");
    let (code, _, body) = handle("GET", "/api/demo", "");
    assert_eq!(code, 200);
    assert!(body.contains("metrics"));
    let (code2, _, _) = handle("POST", "/api/match", "{\"sets\":[{\"me\":6,\"opp\":2}],\"winners\":10,\"unforced\":5}");
    assert_eq!(code2, 200);
    let (code3, _, _) = handle("GET", "/nope", "");
    assert_eq!(code3, 404);
}

#[test]
fn chart_deterministic() {
    assert_eq!(grafico_svg(), grafico_svg());
    assert!(grafico_svg().contains("set 3"));
}

#[test]
fn trilingual_page() {
    for needle in ["localStorage", "ara1723-lang", "data-lang=\"en\"", "data-lang=\"pt\"", "data-lang=\"es\""] {
        assert!(PAGE.contains(needle), "missing {}", needle);
    }
    // Extract the I18N JSON and compare key sets per language.
    let start = PAGE.find("const I18N = ").unwrap() + "const I18N = ".len();
    let end = PAGE[start..].find(";\n").unwrap() + start;
    let json = &PAGE[start..end];
    let keys = |lang: &str| -> BTreeSet<String> {
        let marker = format!("\"{}\": {{", lang);
        let s = json.find(&marker).unwrap() + marker.len();
        let rest = &json[s..];
        let e = rest.find("}, \"").unwrap_or(rest.len() - 1);
        let seg = &rest[..e];
        let mut set = BTreeSet::new();
        let mut cur = seg;
        while let Some(q1) = cur.find('"') {
            let after = &cur[q1 + 1..];
            if let Some(q2) = after.find('"') {
                let key = &after[..q2];
                if after[q2 + 1..].starts_with(':') {
                    set.insert(key.to_string());
                }
                cur = &after[q2 + 1..];
            } else {
                break;
            }
        }
        set
    };
    let (en, pt, es) = (keys("en"), keys("pt"), keys("es"));
    assert!(en.len() > 20, "en keys {}", en.len());
    assert_eq!(en, pt);
    assert_eq!(en, es);
}

#[test]
fn readmes_cross_link() {
    for f in ["README.md", "README.pt-BR.md", "README.es.md"] {
        let txt = std::fs::read_to_string(f).unwrap();
        for link in ["README.pt-BR.md", "README.es.md", "assets/demo.gif", "assets/print.png"] {
            assert!(txt.contains(link), "{} missing {}", f, link);
        }
    }
}
