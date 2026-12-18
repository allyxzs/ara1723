use crate::nucleo::{analyze, demo_input};
/// Deterministic clay-court chart of the demo match.
pub fn grafico_svg() -> String {
    let r = analyze(&demo_input()).expect("demo is valid");
    let mut s = String::from("<svg xmlns=\"http://www.w3.org/2000/svg\" viewBox=\"0 0 880 460\" role=\"img\" aria-label=\"Clay court match chart\"><rect width=\"880\" height=\"460\" fill=\"#170812\"/><text x=\"40\" y=\"46\" font-family=\"sans-serif\" font-size=\"24\" font-weight=\"700\" fill=\"#fff0f6\">ARA 1723 — Clay court notebook</text>");
    s += &format!("<text x=\"40\" y=\"76\" font-family=\"sans-serif\" font-size=\"15\" fill=\"#e3aec6\">sets {}-{} · games {}-{} · winners {} / errors {} · grade {:.0}/100</text>",
        r.sets_me, r.sets_opp, r.games_me, r.games_opp, r.winners, r.unforced, r.grade);
    s += "<rect x=\"140\" y=\"110\" width=\"600\" height=\"300\" rx=\"16\" fill=\"#7c2d12\" stroke=\"#fff0f6\" stroke-width=\"4\"/>";
    s += "<rect x=\"215\" y=\"110\" width=\"450\" height=\"300\" fill=\"none\" stroke=\"#fff0f6\" stroke-width=\"3\"/>";
    s += "<path d=\"M215 185 H665 M215 335 H665 M440 185 V335\" stroke=\"#fff0f6\" stroke-width=\"3\" fill=\"none\"/>";
    s += "<rect x=\"140\" y=\"250\" width=\"600\" height=\"20\" fill=\"rgba(0,0,0,.5)\"/>";
    s += "<path d=\"M210 380 Q430 140 660 360\" fill=\"none\" stroke=\"#f472b6\" stroke-width=\"5\" stroke-dasharray=\"10 9\"/>";
    for (i, (me, opp)) in r.sets.iter().enumerate() {
        let x = 230 + i * 170;
        let h_me = *me as f64 * 16.0;
        let h_opp = *opp as f64 * 16.0;
        s += &format!("<rect x=\"{}\" y=\"{:.0}\" width=\"52\" height=\"{:.0}\" rx=\"9\" fill=\"#f472b6\"/>", x, 430.0 - h_me, h_me);
        s += &format!("<rect x=\"{}\" y=\"{:.0}\" width=\"52\" height=\"{:.0}\" rx=\"9\" fill=\"#fb923c\" opacity=\".85\"/>", x + 62, 430.0 - h_opp, h_opp);
        s += &format!("<text x=\"{}\" y=\"452\" font-family=\"sans-serif\" font-size=\"15\" fill=\"#e3aec6\">set {} · {}-{}</text>", x, i + 1, me, opp);
    }
    s += "</svg>\n";
    s
}
