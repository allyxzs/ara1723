pub const PAGE: &str = r####"<!doctype html>
<html lang="en"><head><meta charset="utf-8"><meta name="viewport" content="width=device-width,initial-scale=1">
<title>ARA 1723 — Tennis Match Notebook</title>
<style>
*{box-sizing:border-box}body{margin:0;font-family:system-ui,sans-serif;background:radial-gradient(900px 520px at 15% -10%,#f472b633,transparent),radial-gradient(760px 480px at 110% 115%,#fb923c26,transparent),#170812;color:#fff0f6;min-height:100vh}
.wrap{max-width:1160px;margin:auto;padding:26px 18px 48px}
header{display:flex;flex-wrap:wrap;gap:14px;align-items:flex-start;justify-content:space-between}
.badge{color:#f472b6;font-weight:800;letter-spacing:.18em}
h1{font-size:clamp(30px,5vw,50px);margin:6px 0 4px;line-height:1.05}.sub{color:#e3aec6;max-width:700px;line-height:1.55;margin:0}
.langs{display:flex;gap:6px;background:rgba(255,255,255,.07);border:1px solid rgba(255,255,255,.15);padding:5px;border-radius:999px;backdrop-filter:blur(12px)}
.langs button{border:0;background:transparent;color:#fff0f6;padding:8px 16px;border-radius:999px;cursor:pointer;font-weight:800}
.langs button.on{background:linear-gradient(90deg,#f472b6,#fb923c);color:#0b0f14}
.grid{display:grid;gap:18px;margin-top:22px;grid-template-columns:1.08fr 1fr}@media(max-width:860px){.grid{grid-template-columns:1fr}}
.card{background:rgba(255,255,255,.065);border:1px solid #f472b655;border-radius:28px;padding:22px;backdrop-filter:blur(14px);box-shadow:0 24px 60px rgba(0,0,0,.42)}
.card h2{margin:0 0 14px;font-size:20px}
svg.hero{width:100%;height:auto;display:block}
.metrics{display:grid;grid-template-columns:repeat(auto-fit,minmax(128px,1fr));gap:12px;margin-top:16px}
.metric{background:rgba(255,255,255,.055);border:1px solid rgba(255,255,255,.1);border-radius:18px;padding:15px}
.metric b{font-size:clamp(24px,4vw,36px);display:block;color:#f472b6;overflow-wrap:anywhere}
.metric span{color:#e3aec6;font-size:12.5px;text-transform:uppercase;letter-spacing:.06em}
.row{display:flex;flex-wrap:wrap;gap:8px;justify-content:space-between;padding:11px 14px;border-radius:14px;background:rgba(255,255,255,.05);margin-top:8px;cursor:pointer;border:1px solid transparent}
.row.sel{border-color:#f472b6;background:#f472b61f}.row b{color:#f472b6}
.bars{margin-top:14px}.bar{display:flex;align-items:center;gap:10px;margin-top:7px;font-size:13px;color:#e3aec6}
.bar i{display:block;height:12px;border-radius:999px;background:linear-gradient(90deg,#f472b6,#fb923c);min-width:4px}
.bar span{flex:0 0 92px;overflow-wrap:anywhere}
textarea{width:100%;min-height:132px;border-radius:16px;border:1px solid rgba(255,255,255,.2);background:rgba(0,0,0,.35);color:#fff0f6;padding:14px;font-family:ui-monospace,monospace;font-size:13px}
.btn{border:0;border-radius:999px;padding:12px 24px;font-weight:800;background:linear-gradient(90deg,#f472b6,#fb923c);color:#0b0f14;cursor:pointer;margin-top:12px}
.note{color:#e3aec6;font-size:14px;line-height:1.55;margin-top:14px}
input[type=range]{width:100%;accent-color:#f472b6;margin-top:10px}
footer{color:#e3aec6;margin-top:22px;font-size:13px}
</style></head><body><div class="wrap">
<header><div><div class="badge">ARA 1723 · 17230</div><h1 data-i18n="title"></h1><p class="sub" data-i18n="subtitle"></p></div>
<nav class="langs" aria-label="Language"><button data-lang="en">EN</button><button data-lang="pt">PT</button><button data-lang="es">ES</button></nav></header>
<div class="grid">
<section class="card"><h2 data-i18n="hero"></h2>
<svg class="hero" viewBox="0 0 640 420" role="img" aria-label="Clay court diagram">
<g id="fxel"><rect x="80" y="50" width="480" height="320" rx="14" fill="#7c2d12" stroke="#fff0f6" stroke-width="4"/>
<g stroke="#fff0f6" stroke-width="3" fill="none"><rect x="130" y="50" width="380" height="320"/><path d="M130 130 H510 M130 290 H510 M320 130 V290"/></g>
<rect x="80" y="200" width="480" height="20" fill="rgba(0,0,0,.5)"/>
<path d="M150 330 Q300 120 470 300" fill="none" stroke="#f472b6" stroke-width="5" stroke-dasharray="10 9"/>
<path d="M470 110 Q330 260 180 140" fill="none" stroke="#fb923c" stroke-width="5" stroke-dasharray="4 10"/>
<circle cx="470" cy="300" r="12" fill="#d9f99d" stroke="#365314" stroke-width="3"/>
<circle cx="180" cy="140" r="12" fill="#d9f99d" stroke="#365314" stroke-width="3"/>
<g fill="#fff0f6" font-size="20" font-weight="800" font-family="sans-serif"><text x="96" y="92">6–4</text><text x="96" y="352">3–6</text><text x="478" y="352">7–6</text></g></g>
<text x="80" y="408" fill="#f472b6" font-size="24" font-weight="800" font-family="sans-serif">clay · 2–1 · 28 winners</text>
</svg>
<label class="note"><span data-i18n="explore"></span> <b id="fxval">50%</b><input type="range" id="fx" min="0" max="100" value="50"></label>
<p class="note" data-i18n="herohint"></p>
<div class="bars" id="bars"></div></section>
<section class="card"><h2 data-i18n="indicators"></h2><div class="metrics" id="metrics"></div>
<h2 style="margin-top:22px" data-i18n="cards"></h2><div id="rows"></div>
<p class="note" id="sel"></p></section>
</div>
<section class="card" style="margin-top:18px"><h2 data-i18n="try_"></h2><p class="note" data-i18n="tryhint"></p>
<textarea id="input" spellcheck="false"></textarea><br><button class="btn" id="run" data-i18n="analyze"></button><p id="msg" class="note"></p></section>
<p class="note" data-i18n="limits"></p>
<footer data-i18n="footer"></footer></div>
<script>
const I18N = {"en": {"hero": "Clay court diagram", "herohint": "Drag the explorer slider and click a row to inspect it.", "indicators": "Key indicators", "cards": "Breakdown", "try_": "Try your own data", "tryhint": "Paste JSON like the example and analyze locally — nothing leaves this machine.", "analyze": "Analyze", "ok": "Updated from your data.", "err": "Invalid JSON or data — check the example shape.", "explore": "Explore", "footer": "runs only on 127.0.0.1:17230 · no data leaves this machine", "selected": "Selected", "title": "Tennis Match Notebook", "subtitle": "Score, patterns and opponent notes: sets, winners vs. errors, break points and the pattern that actually won you the match — local and private.", "limits": "Honest limits: stats are only as honest as the notebook — no Hawk-Eye, no tracking, no opponent database. Patterns describe this match, not a scouting report; confirm before building a game plan around them, and mind heat, hydration and shoulder load on clay marathons.", "m_result": "Sets (me–opp)", "m_ratio": "Winners / errors", "m_break": "Break points", "m_grade": "Match grade", "r_games": "Games balance", "r_first": "First serve %", "r_net": "Net points", "r_best_pattern": "Best pattern", "r_momentum": "Momentum by set", "r_warning": "Note for the rematch", "h_set1": "set 1", "h_set2": "set 2", "h_set3": "set 3", "h_set4": "set 4", "h_set5": "set 5", "rec_errors": "Errors decided it — bigger targets, more margin over the net", "rec_break": "Break points leaked — return position one step in on second serves", "rec_pattern": "Your best pattern carried you — build the rematch around it", "rec_close": "Coin-flip match — first-strike tennis on big points next time"}, "pt": {"hero": "Diagrama da quadra de saibro", "herohint": "Arraste o controle explorador e clique numa linha para inspecionar.", "indicators": "Indicadores principais", "cards": "Detalhamento", "try_": "Teste com seus dados", "tryhint": "Cole um JSON como o exemplo e analise localmente — nada sai desta máquina.", "analyze": "Analisar", "ok": "Atualizado com seus dados.", "err": "JSON ou dados inválidos — confira o formato do exemplo.", "explore": "Explorar", "footer": "roda só em 127.0.0.1:17230 · nenhum dado sai desta máquina", "selected": "Selecionado", "title": "Caderno de Partida de Tênis", "subtitle": "Placar, padrões e notas do adversário: sets, winners vs. erros, break points e o padrão que realmente ganhou o jogo — local e privado.", "limits": "Limites honestos: as estatísticas são tão honestas quanto o caderno — sem Hawk-Eye, sem rastreamento, sem banco de adversários. Padrões descrevem este jogo, não são relatório de scouting; confirme antes de montar plano em cima deles e cuide de calor, hidratação e carga no ombro em maratonas no saibro.", "m_result": "Sets (eu–adv)", "m_ratio": "Winners / erros", "m_break": "Break points", "m_grade": "Nota da partida", "r_games": "Saldo de games", "r_first": "Primeiro saque %", "r_net": "Pontos na rede", "r_best_pattern": "Melhor padrão", "r_momentum": "Momento por set", "r_warning": "Nota para a revanche", "h_set1": "set 1", "h_set2": "set 2", "h_set3": "set 3", "h_set4": "set 4", "h_set5": "set 5", "rec_errors": "Erros decidiram — alvos maiores, mais margem sobre a rede", "rec_break": "Break points vazaram — devolução um passo à frente no segundo saque", "rec_pattern": "Seu melhor padrão carregou você — monte a revanche em torno dele", "rec_close": "Jogo cara-ou-coroa — primeiro golpe decisivo nos pontos grandes"}, "es": {"hero": "Diagrama de la pista de tierra batida", "herohint": "Arrastra el control explorador y haz clic en una fila para inspeccionarla.", "indicators": "Indicadores clave", "cards": "Desglose", "try_": "Prueba con tus datos", "tryhint": "Pega un JSON como el ejemplo y analiza localmente — nada sale de esta máquina.", "analyze": "Analizar", "ok": "Actualizado con tus datos.", "err": "JSON o datos no válidos — revisa el formato del ejemplo.", "explore": "Explorar", "footer": "corre solo en 127.0.0.1:17230 · ningún dato sale de esta máquina", "selected": "Seleccionado", "title": "Cuaderno de Partido de Tenis", "subtitle": "Marcador, patrones y notas del rival: sets, ganadores vs. errores, puntos de break y el patrón que realmente ganó el partido — local y privado.", "limits": "Límites honestos: las estadísticas son tan honestas como el cuaderno: sin ojo de halcón, sin rastreo, sin base de rivales. Los patrones describen este partido, no son un informe de scouting; confirma antes de construir un plan sobre ellos y cuida calor, hidratación y carga del hombro en maratones de tierra.", "m_result": "Sets (yo–rival)", "m_ratio": "Ganadores / errores", "m_break": "Puntos de break", "m_grade": "Nota del partido", "r_games": "Balance de juegos", "r_first": "Primer saque %", "r_net": "Puntos en red", "r_best_pattern": "Mejor patrón", "r_momentum": "Impulso por set", "r_warning": "Nota para la revancha", "h_set1": "set 1", "h_set2": "set 2", "h_set3": "set 3", "h_set4": "set 4", "h_set5": "set 5", "rec_errors": "Los errores decidieron — objetivos más grandes, más margen sobre la red", "rec_break": "Se escaparon los breaks — resto un paso adelante en segundos saques", "rec_pattern": "Tu mejor patrón te sostuvo — construye la revancha en torno a él", "rec_close": "Partido moneda al aire — primer golpe decisivo en puntos grandes"}};
let lang = localStorage.getItem("ara1723-lang") || "en"; if (!I18N[lang]) lang = "en";
let data = null, sel = 0;
function t(k){ return (I18N[lang] && I18N[lang][k]) || I18N.en[k] || k; }
function val(v){ v = String(v); return v.startsWith("@") ? t(v.slice(1)) : v; }
function apply(){ document.documentElement.lang = lang === "pt" ? "pt-BR" : lang;
  document.querySelectorAll("[data-i18n]").forEach(e => e.textContent = t(e.dataset.i18n));
  document.querySelectorAll("[data-lang]").forEach(b => b.classList.toggle("on", b.dataset.lang === lang));
  if (data) render(); }
function render(){ const d = data;
  document.getElementById("metrics").innerHTML = d.metrics.map(m =>
    `<div class="metric"><b>${val(m.v)}</b><span>${t("m_" + m.k)}</span></div>`).join("");
  document.getElementById("rows").innerHTML = d.rows.map((r, i) =>
    `<div class="row${i === sel ? " sel" : ""}" data-i="${i}"><span>${t("r_" + r.k)}</span><b>${val(r.v)}</b></div>`).join("");
  document.querySelectorAll("[data-i]").forEach(e => e.onclick = () => { sel = +e.dataset.i; render(); });
  const r = d.rows[sel];
  document.getElementById("sel").textContent = r ? t("selected") + ": " + t("r_" + r.k) + " — " + val(r.v) : "";
  const vals = d.hero.values, mx = Math.max(...vals.map(Number), 1);
  document.getElementById("bars").innerHTML = vals.map((v, i) =>
    `<div class="bar"><span>${t("h_" + d.hero.labels[i])}</span><i style="width:${Math.max(3, Number(v) / mx * 62)}%"></i><b>${v}</b></div>`).join("");
}
document.querySelectorAll("[data-lang]").forEach(b => b.onclick = () => {
  lang = b.dataset.lang; localStorage.setItem("ara1723-lang", lang); apply(); });
document.getElementById("fx").oninput = e => { const v = +e.target.value;
  document.getElementById("fxval").textContent = v + "%";
  const fx = document.getElementById("fxel");
  if (fx) { fx.setAttribute("opacity", (0.25 + v / 100 * 0.75).toFixed(2));
    fx.setAttribute("transform", `translate(0 ${(50 - v) / 5}) scale(${0.92 + v / 100 * 0.16})`); } };
document.getElementById("run").onclick = async () => { try {
    const r = await fetch("/api/match", {method: "POST", headers: {"Content-Type": "application/json"},
      body: document.getElementById("input").value});
    if (!r.ok) throw 0; data = await r.json(); sel = 0; render();
    document.getElementById("msg").textContent = t("ok");
  } catch (e) { document.getElementById("msg").textContent = t("err"); } };
document.getElementById("input").value = "{\n \"opponent\": \"R. Almeida\",\n \"surface\": \"clay\",\n \"sets\": [\n  {\n   \"me\": 6,\n   \"opp\": 4\n  },\n  {\n   \"me\": 3,\n   \"opp\": 6\n  },\n  {\n   \"me\": 7,\n   \"opp\": 6,\n   \"tiebreak\": 7\n  }\n ],\n \"winners\": 28,\n \"unforced\": 22,\n \"first_serve_pct\": 58,\n \"break_won\": 4,\n \"break_total\": 9,\n \"net_won\": 11,\n \"net_total\": 16,\n \"patterns\": {\n  \"crosscourt\": 14,\n  \"down_line\": 9,\n  \"drop\": 5,\n  \"lob\": 3,\n  \"approach\": 8\n }\n}";
fetch("/api/demo").then(r => r.json()).then(d => { data = d; apply(); });
apply();
</script></body></html>
"####;

use crate::nucleo::{analyze, demo_json, parse_input, report_json};
use std::io::{Read, Write};
use std::net::TcpListener;

pub fn health_json() -> String {
    "{\"ok\":true,\"agente\":\"ara1723\",\"porta\":17230}".to_string()
}

pub fn handle(method: &str, path: &str, body: &str) -> (u16, &'static str, String) {
    match (method, path) {
        ("GET", "/") => (200, "text/html; charset=utf-8", PAGE.to_string()),
        ("GET", "/api/health") => (200, "application/json", health_json()),
        ("GET", "/api/demo") => (200, "application/json", demo_json()),
        ("POST", "/api/match") => match analyze(&parse_input(body)) {
            Ok(r) => (200, "application/json", report_json(&r)),
            Err(e) => (400, "application/json", format!("{{\"error\":\"{}\"}}", e)),
        },
        _ => (404, "application/json", "{\"error\":\"not found\"}".to_string()),
    }
}

pub fn serve() -> std::io::Result<()> {
    let listener = TcpListener::bind("127.0.0.1:17230")?;
    println!("ARA 1723 Tennis Match Notebook at http://127.0.0.1:17230");
    for stream in listener.incoming() {
        if let Ok(mut s) = stream {
            std::thread::spawn(move || {
                let mut buf = [0u8; 16384];
                let got = s.read(&mut buf).unwrap_or(0);
                let req = String::from_utf8_lossy(&buf[..got]).to_string();
                let mut parts = req.split_whitespace();
                let method = parts.next().unwrap_or("GET").to_string();
                let path = parts.next().unwrap_or("/").split('?').next().unwrap_or("/").to_string();
                let body = req.split("\r\n\r\n").nth(1).unwrap_or("").to_string();
                let (code, ctype, payload) = handle(&method, &path, &body);
                let resp = format!(
                    "HTTP/1.1 {} OK\r\nContent-Type: {}\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{}",
                    code, ctype, payload.len(), payload);
                let _ = s.write_all(resp.as_bytes());
            });
        }
    }
    Ok(())
}
