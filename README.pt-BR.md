<p align="center"><img src="assets/demo.gif" alt="ARA 2023 demo" width="720"></p>

<p align="center"><img src="assets/logo.svg" alt="ARA 2023 logo" width="120"></p>

# ARA 2023 — Inspetor Robótico de Linhas de Energia

**Trechos de inspeção por robô de cabo ranqueados por saúde — corrosão, vibração, calor e falhas, na sua máquina.**

[English](README.md) · [Português](README.pt-BR.md) · [Español](README.es.md)

![CI](https://github.com/allyxzs/ara2023/actions/workflows/ci.yml/badge.svg)

## O que faz

ARA 2023 registra passagens de robôs de inspeção de linhas de energia por trecho: a partir de vão, corrosão, vibração, temperatura do condutor e número de falhas, calcula um índice de saúde, uma prioridade de inspeção e as horas de robô necessárias para reinspecionar o trecho.

- Dashboard escuro premium com metáfora visual própria, números grandes e filtro/ordenação por índice
- Interface trilíngue EN (padrão) / PT / ES com preferência salva
- CLI + API JSON local, demo determinística offline, gráfico SVG do próprio código

## Interface

![ARA 2023](assets/print.png)

## Gráfico gerado pelo próprio código

![chart](assets/grafico.svg)

## Rodar localmente

Sem dependências externas. Só biblioteca padrão. (Rust)

```bash
./bin/ara2023 demo
./bin/ara2023 inspect exemplo/segments.json
./bin/ara2023 grafico assets/grafico.svg
./bin/ara2023 serve   # http://127.0.0.1:20230
make check
```

## Demo determinística

```text
ARA 2023 — Power Line Robot Inspector (demo, 2026-12-18)
- Pylon 12-13        score   68.4  watch    priority    31.6  crawler (h)     2.6  routine pass
- River Crossing     score   23.7  critical priority    76.3  crawler (h)     5.1  routine pass
- Hill Ridge 4       score   87.1  good     priority    12.9  crawler (h)     1.6  routine pass
- Substation Feed    score    0.0  critical priority   100.0  crawler (h)     3.7  urgent: multiple faults
- Forest Span 9      score   48.0  alert    priority    52.0  crawler (h)     3.5  routine pass
5 items · avg score 45.4 · 3 alerts · worst Substation Feed
```

## Entrada de exemplo

[`exemplo/segments.json`](exemplo/segments.json) — Dados fictícios e fixos (data de referência 2026-12-18), totalmente offline. Formato de entrada: `{"items": [{{"name": "...", ...}}]}` — veja o arquivo para os campos exatos.

## API local

| Método | Rota | Descrição |
|---|---|---|
| GET | `/api/health` | verificação de saúde: `{"ok":true,"agente":"ara2023","porta":20230}` |
| GET | `/api/demo` | resumo da demo determinística |
| POST | `/api/inspect` | avalia seus próprios itens `{"items":[...]}` |

## Testes

```bash
make test
make check   # tests + chart byte-for-byte diff + demo + example
```

## Privacidade

Roda só em `127.0.0.1`, offline, sem telemetria, sem CDN e sem nuvem. Seus dados nunca saem da sua máquina. A interface é trilíngue (EN padrão, PT, ES) com a preferência salva em `localStorage`.

## Limites honestos

Isto é um registro local e ajuda de ranqueamento com leituras que você fornece. Não substitui o programa de inspeção da concessionária, procedimentos de segurança elétrica nem eletricistas qualificados. Nunca se aproxime de linhas energizadas com base nesta ferramenta.

## Licença

MIT © 2026 allyxzs. See [LICENSE](LICENSE).
