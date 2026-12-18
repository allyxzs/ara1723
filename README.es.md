<p align="center"><img src="assets/demo.gif" alt="ARA 1723 demo" width="720"></p>

<p align="center"><img src="assets/logo.svg" alt="ARA 1723 logo" width="120"></p>

# ARA 1723 — Cuaderno de Partido de Tenis

**Anota el partido mientras aún es verdad.**

[English](README.md) · [Português](README.pt-BR.md) · [Español](README.es.md)

![CI](https://github.com/allyxzs/ara1723/actions/workflows/ci.yml/badge.svg)

## Qué hace

ARA 1723 registra un partido de tenis: marcador de sets con tiebreaks, balance de juegos e impulso por set, relación ganadores/errores no forzados, primer saque y conversión de puntos de break, puntos en red y qué patrón de peloteo (cruzado, paralelo, dejada, globo...) produjo más, cerrando con nota y la observación para la revancha.

- Héroe pista-de-tierra con control explorador y barras de juegos por set
- Análisis de sets, impulso, ganadores/errores, breaks y patrones, comprobable
- Interfaz trilingüe EN (por defecto) / PT / ES con preferencia guardada
- CLI + API JSON local, demo determinista sin conexión

## Interfaz

![ARA 1723](assets/print.png)

## Gráfico generado por el propio código

![chart](assets/grafico.svg)

## Ejecutar localmente

Sin dependencias externas. Solo biblioteca estándar. (Rust, no external crates)

```bash
./bin/ara1723 demo
./bin/ara1723 match exemplo/partida.json
./bin/ara1723 grafico assets/grafico.svg
./bin/ara1723 serve   # http://127.0.0.1:17230
make check
```

## Demo determinista

```text
ARA 1723 — Tennis Match Notebook (demo, 2026-12-18)
score 6-4 3-6 7-6 · sets 2-1 · games 16-16
winners 28 · unforced 22 · ratio 1.27
first serve 58% · break points 4/9 (44%) · net 69%
momentum by set +2 -3 +1 · best pattern crosscourt (14)
grade 59/100 · note: pattern
```

## Ejemplo de entrada

[`exemplo/partida.json`](exemplo/partida.json) — datos ficticios y fijos (fecha de referencia 2026-12-18), totalmente sin conexión.

## API local

| Method | Route | Description |
|---|---|---|
| GET | `/api/health` | `{"ok":true,"agente":"ara1723","porta":17230}` |
| GET | `/api/demo` | demo determinista |
| POST | `/api/match` | analiza tu JSON |

## Pruebas

```bash
make test
make check   # pruebas + diff del gráfico byte a byte + demo + ejemplo
```

## Privacidad

Corre solo en `127.0.0.1`, sin conexión, sin telemetría, sin CDN y sin nube. Tus datos nunca salen de tu máquina. La interfaz es trilingüe (EN por defecto, PT, ES) con la preferencia guardada en `localStorage`.

## Límites honestos

Límites honestos: las estadísticas son tan honestas como el cuaderno: sin ojo de halcón, sin rastreo, sin base de rivales. Los patrones describen este partido, no son un informe de scouting; confirma antes de construir un plan sobre ellos y cuida calor, hidratación y carga del hombro en maratones de tierra.

## Licencia

MIT © 2026 allyxzs. See [LICENSE](LICENSE).
