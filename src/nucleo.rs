//! Tennis match core: set scores with tiebreaks, games balance and
//! momentum, winners/unforced ratio, break-point and net conversion,
//! rally-pattern production, a match grade and a rematch note.
//! Deterministic, standard library only, no external crates.

#[derive(Clone, Debug)]
pub struct MatchInput {
    pub sets: Vec<(u32, u32)>, // (me, opp) games per set
    pub winners: u32,
    pub unforced: u32,
    pub first_serve_pct: f64,
    pub break_won: u32,
    pub break_total: u32,
    pub net_won: u32,
    pub net_total: u32,
    pub patterns: Vec<(&'static str, u32)>,
}

#[derive(Clone, Debug)]
pub struct Report {
    pub sets_me: u32,
    pub sets_opp: u32,
    pub games_me: u32,
    pub games_opp: u32,
    pub momentum: Vec<i32>,
    pub ratio: f64,
    pub break_pct: f64,
    pub net_pct: f64,
    pub first_serve_pct: f64,
    pub best_pattern: &'static str,
    pub best_pattern_n: u32,
    pub grade: f64,
    pub recommendation: &'static str,
    pub sets: Vec<(u32, u32)>,
    pub winners: u32,
    pub unforced: u32,
    pub break_won: u32,
    pub break_total: u32,
}

pub const PATTERN_KEYS: [&str; 5] = ["crosscourt", "down_line", "drop", "lob", "approach"];

pub fn analyze(inp: &MatchInput) -> Result<Report, String> {
    if inp.sets.is_empty() || inp.sets.len() > 5 {
        return Err("sets must have 1..5 entries".to_string());
    }
    for (me, opp) in &inp.sets {
        if *me > 7 || *opp > 7 || (*me == 7 && *opp == 7) {
            return Err("set games must be 0..7 and not 7-7".to_string());
        }
    }
    if inp.break_won > inp.break_total || inp.net_won > inp.net_total {
        return Err("won cannot exceed total".to_string());
    }
    if !(0.0..=100.0).contains(&inp.first_serve_pct) {
        return Err("first_serve_pct must be 0..100".to_string());
    }
    let sets_me = inp.sets.iter().filter(|(me, opp)| me > opp).count() as u32;
    let sets_opp = inp.sets.iter().filter(|(me, opp)| opp > me).count() as u32;
    let games_me: u32 = inp.sets.iter().map(|s| s.0).sum();
    let games_opp: u32 = inp.sets.iter().map(|s| s.1).sum();
    let momentum: Vec<i32> = inp.sets.iter().map(|(me, opp)| *me as i32 - *opp as i32).collect();
    let ratio = if inp.unforced == 0 {
        inp.winners as f64
    } else {
        inp.winners as f64 / inp.unforced as f64
    };
    let pct = |won: u32, total: u32| if total == 0 { 0.0 } else { won as f64 / total as f64 * 100.0 };
    let break_pct = pct(inp.break_won, inp.break_total);
    let net_pct = pct(inp.net_won, inp.net_total);
    let (best_pattern, best_pattern_n) = inp.patterns.iter()
        .max_by_key(|(_, n)| *n).map(|(k, n)| (*k, *n)).unwrap_or(("crosscourt", 0));
    let pattern_total: u32 = inp.patterns.iter().map(|(_, n)| n).sum();
    let grade = (40.0
        + (sets_me as f64 - sets_opp as f64) * 12.0
        + (ratio - 1.0).clamp(-1.0, 1.5) * 14.0
        + (break_pct - 40.0) * 0.18
        + (inp.first_serve_pct - 55.0) * 0.22
        + (net_pct - 55.0) * 0.10)
        .clamp(0.0, 100.0);
    let recommendation = if ratio < 0.85 {
        "errors"
    } else if inp.break_total >= 5 && break_pct < 35.0 {
        "break"
    } else if pattern_total > 0 && best_pattern_n as f64 / pattern_total as f64 >= 0.34 && sets_me >= sets_opp {
        "pattern"
    } else {
        "close"
    };
    Ok(Report {
        sets_me, sets_opp, games_me, games_opp, momentum, ratio, break_pct, net_pct,
        first_serve_pct: inp.first_serve_pct, best_pattern, best_pattern_n, grade,
        recommendation, sets: inp.sets.clone(), winners: inp.winners,
        unforced: inp.unforced, break_won: inp.break_won, break_total: inp.break_total,
    })
}

pub fn demo_input() -> MatchInput {
    MatchInput {
        sets: vec![(6, 4), (3, 6), (7, 6)],
        winners: 28, unforced: 22, first_serve_pct: 58.0,
        break_won: 4, break_total: 9, net_won: 11, net_total: 16,
        patterns: vec![("crosscourt", 14), ("down_line", 9), ("drop", 5), ("lob", 3), ("approach", 8)],
    }
}

fn numbers_after(text: &str, key: &str) -> Vec<f64> {
    let pat = format!("\"{}\"", key);
    let mut out = Vec::new();
    let mut rest = text;
    while let Some(i) = rest.find(&pat) {
        let after = &rest[i + pat.len()..];
        if let Some(colon) = after.find(':') {
            let s = after[colon + 1..].trim_start();
            let end = s.find(|c: char| !(c.is_ascii_digit() || c == '.' || c == '-')).unwrap_or(s.len());
            if let Ok(v) = s[..end].parse::<f64>() { out.push(v); }
            rest = &after[colon + 1..];
        } else {
            break;
        }
    }
    out
}

fn num_after(text: &str, key: &str) -> Option<f64> {
    numbers_after(text, key).into_iter().next()
}

/// Parse the example shape. Set games come from repeated "me"/"opp" keys in
/// order; pattern counts from the fixed pattern keys.
pub fn parse_input(text: &str) -> MatchInput {
    let d = demo_input();
    let mes = numbers_after(text, "me");
    let opps = numbers_after(text, "opp");
    let sets: Vec<(u32, u32)> = mes.iter().zip(opps.iter())
        .map(|(a, b)| (*a as u32, *b as u32)).collect();
    let patterns: Vec<(&'static str, u32)> = PATTERN_KEYS.iter()
        .map(|k| (*k, num_after(text, k).map(|v| v as u32).unwrap_or(0))).collect();
    MatchInput {
        sets: if sets.is_empty() { d.sets } else { sets },
        winners: num_after(text, "winners").map(|v| v as u32).unwrap_or(d.winners),
        unforced: num_after(text, "unforced").map(|v| v as u32).unwrap_or(d.unforced),
        first_serve_pct: num_after(text, "first_serve_pct").unwrap_or(d.first_serve_pct),
        break_won: num_after(text, "break_won").map(|v| v as u32).unwrap_or(d.break_won),
        break_total: num_after(text, "break_total").map(|v| v as u32).unwrap_or(d.break_total),
        net_won: num_after(text, "net_won").map(|v| v as u32).unwrap_or(d.net_won),
        net_total: num_after(text, "net_total").map(|v| v as u32).unwrap_or(d.net_total),
        patterns,
    }
}

pub fn report_lines(r: &Report) -> Vec<String> {
    let score: Vec<String> = r.sets.iter().map(|(me, opp)| format!("{}-{}", me, opp)).collect();
    let momentum: Vec<String> = r.momentum.iter().map(|m| format!("{:+}", m)).collect();
    vec![
        format!("score {} · sets {}-{} · games {}-{}", score.join(" "), r.sets_me, r.sets_opp, r.games_me, r.games_opp),
        format!("winners {} · unforced {} · ratio {:.2}", r.winners, r.unforced, r.ratio),
        format!("first serve {:.0}% · break points {}/{} ({:.0}%) · net {:.0}%", r.first_serve_pct, r.break_won, r.break_total, r.break_pct, r.net_pct),
        format!("momentum by set {} · best pattern {} ({})", momentum.join(" "), r.best_pattern, r.best_pattern_n),
        format!("grade {:.0}/100 · note: {}", r.grade, r.recommendation),
    ]
}

pub fn report_json(r: &Report) -> String {
    let values: Vec<String> = r.sets.iter().map(|(me, _)| me.to_string()).collect();
    let labels: Vec<String> = (0..r.sets.len()).map(|i| format!("\"set{}\"", i + 1)).collect();
    let momentum: Vec<String> = r.momentum.iter().map(|m| format!("{:+}", m)).collect();
    format!(
        "{{\"metrics\":[{{\"k\":\"result\",\"v\":\"{}–{}\"}},{{\"k\":\"ratio\",\"v\":\"{:.2}\"}},{{\"k\":\"break\",\"v\":\"{}/{}\"}},{{\"k\":\"grade\",\"v\":\"{:.0}/100\"}}],\"rows\":[{{\"k\":\"games\",\"v\":\"{}–{}\"}},{{\"k\":\"first\",\"v\":\"{:.0}%\"}},{{\"k\":\"net\",\"v\":\"{:.0}%\"}},{{\"k\":\"best_pattern\",\"v\":\"{} · {}\"}},{{\"k\":\"momentum\",\"v\":\"{}\"}},{{\"k\":\"warning\",\"v\":\"@rec_{}\"}}],\"hero\":{{\"values\":[{}],\"labels\":[{}]}}}}",
        r.sets_me, r.sets_opp, r.ratio, r.break_won, r.break_total, r.grade,
        r.games_me, r.games_opp, r.first_serve_pct, r.net_pct,
        r.best_pattern, r.best_pattern_n, momentum.join(" "), r.recommendation,
        values.join(","), labels.join(","))
}

pub fn demo_json() -> String {
    report_json(&analyze(&demo_input()).expect("demo is valid"))
}
