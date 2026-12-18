# ARA 2091 · Autonomous Art Studio Lab

**English** · [Português](README.pt-BR.md) · [Español](README.es.md)

![ARA 2091 canvas robot arm demo](assets/demo.gif)

<img src="assets/logo.svg" alt="ARA 2091 logo" width="96" align="left">

**A canvas and a robot arm for generative art systems — score human
authorship, curation and provenance risk, and pick the honest label for
the wall.**

ARA 2091 is a studio lab for autonomous art (plotter, robot arm,
generative, hybrid). For each work you describe human input and system
autonomy percentages, curation effort, iterations reviewed, dataset
consent, disclosure clarity, novelty, craft and whether sole authorship
is claimed. It returns a human-authorship share, a curation score, an
artistic score, a provenance-risk score, an overall score, a verdict
(exhibit-ready / exhibit with disclosure / rework first), flags and a
recommended wall label (human-led, co-created, system-led curated,
system-led). Everything runs on your machine: no account, no telemetry,
no external network, zero dependencies (Rust standard library only).

<br clear="left">

![Studio canvas page with work cards](assets/print.png)

## What it does

- **Human authorship (0–100)** — direct human input (60 pts) plus curation
  effort (40).
- **Curation score (0–100)** — curation effort (60), candidates reviewed
  up to 100 (25) and craft (15).
- **Artistic score (0–100)** — novelty (50) plus craft (50).
- **Provenance risk (0–100)** — weak dataset consent (40), weak disclosure
  (30), high autonomy (20) and a sole-authorship claim (10).
- **Flags & label** — weak dataset consent, weak disclosure,
  sole-authorship claim, high autonomy with little curation, few
  iterations, minimal human input; the label follows the authorship share
  and curation effort.
- **Trilingual studio page** — complete interface in English (default),
  Portuguese and Spanish, with a visible EN/PT/ES selector and the
  preference saved in `localStorage`. Lime easel canvas, articulated arm
  and paint pots; click a work card to inspect its bars, flags and label.

## Demo (fictional data, 2026-12-18)

```text
$ ./bin/ara2091 demo
ARA 2091 — Autonomous Art Studio Lab (demo, 2026-12-18)
- W4 Curated Machine Garden       overall  79.1 exhibit-ready            authorship 57.0 curation 91.0 provenance-risk 24.0 label co-created
- W1 Arm Study in Lime            overall  74.8 exhibit-ready            authorship 65.0 curation 75.0 provenance-risk 16.0 label human-led
- W3 Dream Harvest 400            overall  41.2 rework                   authorship 11.0 curation 46.0 provenance-risk 85.0 label system-led
6 works · mean overall 59.6 · exhibit-ready 3 · with-disclosure 1 · rework 2 · highest provenance risk: Dream Harvest 400
```

![Overall vs provenance risk chart](assets/grafico.svg)

## How to run

Requires a Rust toolchain (`cargo`). No external crates.

```sh
cargo build --release
./bin/ara2091 demo                       # offline demo
./bin/ara2091 demo --json                # demo as JSON
./bin/ara2091 demo --lang pt             # demo title in Portuguese
./bin/ara2091 curate exemplo/obras.json  # your works
./bin/ara2091 grafico assets/grafico.svg # regenerate the chart
./bin/ara2091 serve                      # http://127.0.0.1:20910/
./bin/ara2091 --version
make check                               # tests + chart diff + demo + example
```

Input JSON is `{"works":[...]}` (a bare array also works); see
`exemplo/obras.json` for the exact fields and ranges.

## API (local only, 127.0.0.1:20910)

- `GET /api/health` → `{"ok":true,"agente":"ara2091","porta":20910}`
- `GET /api/demo` → the demo studio as JSON
- `POST /api/curate` with `{"works":[...]}` → full analysis as JSON

## Tests

```sh
cargo test
```

The i18n tests verify that every dictionary key appears in all three
languages (EN/PT/ES), that the served HTML embeds the selector, English
default and `localStorage` preference, and that the three READMEs exist
and link to each other.

## Privacy

Local and private by design: the server binds only to `127.0.0.1:20910`,
there is no CDN, no telemetry and no external network call, and your work
descriptions never leave the machine.

## Honest limits

This is a studio notebook over numbers you provide. It generates no art
and settles **no legal question** of authorship, copyright or licensing:
dataset consent and disclosure scores are your own assessments, not an
audit. For exhibitions and sales, get proper legal and curatorial advice
and disclose the process on the label — that honesty is the point of the
lab, not a substitute for it.

## License

MIT — Copyright (c) 2026 allyxzs. See [LICENSE](LICENSE).
