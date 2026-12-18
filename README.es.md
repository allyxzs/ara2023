<p align="center"><img src="assets/demo.gif" alt="ARA 2023 demo" width="720"></p>

<p align="center"><img src="assets/logo.svg" alt="ARA 2023 logo" width="120"></p>

# ARA 2023 — Inspector Robótico de Líneas Eléctricas

**Tramos de inspección con robot de cable clasificados por salud — corrosión, vibración, calor y fallas, en su máquina.**

[English](README.md) · [Português](README.pt-BR.md) · [Español](README.es.md)

![CI](https://github.com/allyxzs/ara2023/actions/workflows/ci.yml/badge.svg)

## Qué hace

ARA 2023 registra pasadas de robots de inspección de líneas eléctricas por tramo: a partir de vano, corrosión, vibración, temperatura del conductor y número de fallas, calcula un índice de salud, una prioridad de inspección y las horas de robot necesarias para reinspeccionar el tramo.

- Panel oscuro premium con metáfora visual propia, números grandes y filtro/orden por índice
- Interfaz trilingüe EN (por defecto) / PT / ES con preferencia guardada
- CLI + API JSON local, demo determinista sin conexión, gráfico SVG del propio código

## Interfaz

![ARA 2023](assets/print.png)

## Gráfico generado por el propio código

![chart](assets/grafico.svg)

## Ejecutar localmente

Sin dependencias externas. Solo biblioteca estándar. (Rust)

```bash
./bin/ara2023 demo
./bin/ara2023 inspect exemplo/segments.json
./bin/ara2023 grafico assets/grafico.svg
./bin/ara2023 serve   # http://127.0.0.1:20230
make check
```

## Demo determinista

```text
ARA 2023 — Power Line Robot Inspector (demo, 2026-12-18)
- Pylon 12-13        score   68.4  watch    priority    31.6  crawler (h)     2.6  routine pass
- River Crossing     score   23.7  critical priority    76.3  crawler (h)     5.1  routine pass
- Hill Ridge 4       score   87.1  good     priority    12.9  crawler (h)     1.6  routine pass
- Substation Feed    score    0.0  critical priority   100.0  crawler (h)     3.7  urgent: multiple faults
- Forest Span 9      score   48.0  alert    priority    52.0  crawler (h)     3.5  routine pass
5 items · avg score 45.4 · 3 alerts · worst Substation Feed
```

## Entrada de ejemplo

[`exemplo/segments.json`](exemplo/segments.json) — Datos ficticios y fijos (fecha de referencia 2026-12-18), totalmente sin conexión. Formato de entrada: `{"items": [{{"name": "...", ...}}]}` — vea el archivo para los campos exactos.

## API local

| Método | Ruta | Descripción |
|---|---|---|
| GET | `/api/health` | verificación de salud: `{"ok":true,"agente":"ara2023","porta":20230}` |
| GET | `/api/demo` | resumen de la demo determinista |
| POST | `/api/inspect` | evalúa sus propios elementos `{"items":[...]}` |

## Pruebas

```bash
make test
make check   # tests + chart byte-for-byte diff + demo + example
```

## Privacidad

Se ejecuta solo en `127.0.0.1`, sin conexión, sin telemetría, sin CDN y sin nube. Sus datos nunca salen de su máquina. La interfaz es trilingüe (EN por defecto, PT, ES) con la preferencia guardada en `localStorage`.

## Límites honestos

Esto es un registro local y ayuda de clasificación con lecturas que usted aporta. No sustituye el programa de inspección de la empresa eléctrica, los procedimientos de seguridad eléctrica ni a electricistas cualificados. Nunca se acerque a líneas energizadas basándose en esta herramienta.

## Licencia

MIT © 2026 allyxzs. See [LICENSE](LICENSE).
