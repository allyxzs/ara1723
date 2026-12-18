<p align="center"><img src="assets/demo.gif" alt="ARA 1723 demo" width="720"></p>

<p align="center"><img src="assets/logo.svg" alt="ARA 1723 logo" width="120"></p>

# ARA 1723 — Caderno de Partida de Tênis

**Anote o jogo enquanto ele ainda é verdade.**

[English](README.md) · [Português](README.pt-BR.md) · [Español](README.es.md)

![CI](https://github.com/allyxzs/ara1723/actions/workflows/ci.yml/badge.svg)

## O que faz

O ARA 1723 registra uma partida de tênis: placar dos sets com tiebreaks, saldo de games e momento por set, razão winners/erros não forçados, primeiro saque e conversão de break points, pontos na rede e qual padrão de rali (cruzado, paralelo, curta, lob...) mais produziu — fechando com nota e a observação para levar à revanche.

- Herói quadra-de-saibro com controle explorador e barras de games por set
- Análise de sets, momento, winners/erros, break points e padrões, testável
- Interface trilíngue EN (padrão) / PT / ES com preferência salva
- CLI + API JSON local, demo offline determinística

## Interface

![ARA 1723](assets/print.png)

## Gráfico gerado pelo próprio código

![chart](assets/grafico.svg)

## Rodar localmente

Sem dependências externas. Só biblioteca padrão. (Rust, no external crates)

```bash
./bin/ara1723 demo
./bin/ara1723 match exemplo/partida.json
./bin/ara1723 grafico assets/grafico.svg
./bin/ara1723 serve   # http://127.0.0.1:17230
make check
```

## Demo determinística

```text
ARA 1723 — Tennis Match Notebook (demo, 2026-12-18)
score 6-4 3-6 7-6 · sets 2-1 · games 16-16
winners 28 · unforced 22 · ratio 1.27
first serve 58% · break points 4/9 (44%) · net 69%
momentum by set +2 -3 +1 · best pattern crosscourt (14)
grade 59/100 · note: pattern
```

## Exemplo de entrada

[`exemplo/partida.json`](exemplo/partida.json) — dados fictícios e fixos (data de referência 2026-12-18), totalmente offline.

## API local

| Method | Route | Description |
|---|---|---|
| GET | `/api/health` | `{"ok":true,"agente":"ara1723","porta":17230}` |
| GET | `/api/demo` | demo determinística |
| POST | `/api/match` | analisa seu JSON |

## Testes

```bash
make test
make check   # testes + diff do gráfico byte a byte + demo + exemplo
```

## Privacidade

Roda só em `127.0.0.1`, offline, sem telemetria, sem CDN e sem nuvem. Seus dados nunca saem da sua máquina. A interface é trilíngue (EN padrão, PT, ES) com a preferência salva em `localStorage`.

## Limites honestos

Limites honestos: as estatísticas são tão honestas quanto o caderno — sem Hawk-Eye, sem rastreamento, sem banco de adversários. Padrões descrevem este jogo, não são relatório de scouting; confirme antes de montar plano em cima deles e cuide de calor, hidratação e carga no ombro em maratonas no saibro.

## Licença

MIT © 2026 allyxzs. See [LICENSE](LICENSE).
