# ARA 2091 · Laboratorio de Estudio de Arte Autónomo

[English](README.md) · [Português](README.pt-BR.md) · **Español**

![Demostración del brazo robot sobre el lienzo ARA 2091](assets/demo.gif)

<img src="assets/logo.svg" alt="Logo ARA 2091" width="96" align="left">

**Un lienzo y un brazo robot para sistemas de arte generativo — evalúa
autoría humana, curaduría y riesgo de procedencia, y elige la etiqueta
honesta para la pared.**

ARA 2091 es un laboratorio de estudio para arte autónomo (plotter, brazo
robot, generativo, híbrido). En cada obra describes porcentajes de
entrada humana y autonomía del sistema, esfuerzo de curaduría,
iteraciones revisadas, consentimiento de datos, claridad de divulgación,
novedad, acabado y si se alega autoría exclusiva. Devuelve participación
de autoría humana, nota de curaduría, nota artística, riesgo de
procedencia, nota general, veredicto (lista para exponer / exponer con
divulgación / retrabajar antes), alertas y una etiqueta de pared
recomendada (liderada por humano, cocreada, liderada por sistema con
curaduría, liderada por sistema). Todo corre en tu máquina: sin cuenta,
sin telemetría, sin red externa, cero dependencias (solo la biblioteca
estándar de Rust).

<br clear="left">

![Página del lienzo del estudio con tarjetas de obras](assets/print.png)

## Qué hace

- **Autoría humana (0–100)** — entrada humana directa (60 pts) más
  esfuerzo de curaduría (40).
- **Nota de curaduría (0–100)** — esfuerzo de curaduría (60), candidatos
  revisados hasta 100 (25) y acabado (15).
- **Nota artística (0–100)** — novedad (50) más acabado (50).
- **Riesgo de procedencia (0–100)** — consentimiento débil de datos (40),
  divulgación débil (30), autonomía alta (20) y alegación de autoría
  exclusiva (10).
- **Alertas y etiqueta** — consentimiento débil, divulgación débil,
  alegación de autoría exclusiva, autonomía alta con poca curaduría,
  pocas iteraciones, entrada humana mínima; la etiqueta sigue la
  participación de autoría y el esfuerzo de curaduría.
- **Página trilingüe del estudio** — interfaz completa en inglés (por
  defecto), portugués y español, con selector EN/PT/ES visible y
  preferencia guardada en `localStorage`. Lienzo en caballete lima, brazo
  articulado y botes de pintura; haz clic en una tarjeta para ver barras,
  alertas y etiqueta.

## Demo (datos ficticios, 2026-12-18)

```text
$ ./bin/ara2091 demo
ARA 2091 — Autonomous Art Studio Lab (demo, 2026-12-18)
- W4 Curated Machine Garden       overall  79.1 exhibit-ready            authorship 57.0 curation 91.0 provenance-risk 24.0 label co-created
- W1 Arm Study in Lime            overall  74.8 exhibit-ready            authorship 65.0 curation 75.0 provenance-risk 16.0 label human-led
- W3 Dream Harvest 400            overall  41.2 rework                   authorship 11.0 curation 46.0 provenance-risk 85.0 label system-led
6 works · mean overall 59.6 · exhibit-ready 3 · with-disclosure 1 · rework 2 · highest provenance risk: Dream Harvest 400
```

![Gráfico general frente a riesgo de procedencia](assets/grafico.svg)

## Cómo ejecutar

Requiere toolchain de Rust (`cargo`). Sin crates externos.

```sh
cargo build --release
./bin/ara2091 demo                       # demo sin conexión
./bin/ara2091 demo --json                # demo en JSON
./bin/ara2091 demo --lang es             # título de la demo en español
./bin/ara2091 curate exemplo/obras.json  # tus obras
./bin/ara2091 grafico assets/grafico.svg  # regenerar el gráfico
./bin/ara2091 serve                      # http://127.0.0.1:20910/
./bin/ara2091 --version
make check                               # pruebas + diff del gráfico + demo + ejemplo
```

El JSON de entrada es `{"works":[...]}` (un array puro también funciona);
mira `exemplo/obras.json` para campos y rangos exactos.

## API (solo local, 127.0.0.1:20910)

- `GET /api/health` → `{"ok":true,"agente":"ara2091","porta":20910}`
- `GET /api/demo` → el estudio de la demo en JSON
- `POST /api/curate` con `{"works":[...]}` → análisis completo en JSON

## Pruebas

```sh
cargo test
```

Las pruebas de i18n verifican que cada clave de diccionario aparece en
los tres idiomas (EN/PT/ES), que el HTML servido incrusta selector,
inglés por defecto y preferencia en `localStorage`, y que los tres
README existen y se enlazan.

## Privacidad

Local y privado por diseño: el servidor escucha solo en
`127.0.0.1:20910`, sin CDN, sin telemetría y sin llamadas de red externa;
las descripciones de tus obras nunca salen de la máquina.

## Límites honestos

Es un cuaderno de estudio sobre números que aportas. No genera arte y
**no** resuelve ninguna cuestión legal de autoría, derechos de autor o
licencias: las notas de consentimiento y divulgación son tus propias
evaluaciones, no una auditoría. Para exposiciones y ventas, busca
asesoramiento legal y curatorial adecuado y divulga el proceso en la
etiqueta: esa honestidad es el punto del laboratorio, no un sustituto.

## Licencia

MIT — Copyright (c) 2026 allyxzs. Ver [LICENSE](LICENSE).
