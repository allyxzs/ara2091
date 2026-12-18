# ARA 2091 · Laboratório de Estúdio de Arte Autônoma

[English](README.md) · **Português** · [Español](README.es.md)

![Demonstração do braço robô sobre a tela ARA 2091](assets/demo.gif)

<img src="assets/logo.svg" alt="Logo ARA 2091" width="96" align="left">

**Uma tela e um braço robô para sistemas de arte generativa — avalie
autoria humana, curadoria e risco de procedência, e escolha o rótulo
honesto para a parede.**

O ARA 2091 é um laboratório de estúdio para arte autônoma (plotter, braço
robô, generativo, híbrido). Para cada obra você descreve percentuais de
entrada humana e autonomia do sistema, esforço de curadoria, iterações
revisadas, consentimento dos dados, clareza da divulgação, novidade,
acabamento e se há alegação de autoria exclusiva. Retorna participação de
autoria humana, nota de curadoria, nota artística, risco de procedência,
nota geral, veredito (pronta para expor / expor com divulgação /
retrabalhar antes), alertas e um rótulo de parede recomendado (liderada
por humano, cocriada, liderada por sistema com curadoria, liderada por
sistema). Tudo roda na sua máquina: sem conta, sem telemetria, sem rede
externa, zero dependências (só biblioteca padrão do Rust).

<br clear="left">

![Página da tela do estúdio com cartões de obras](assets/print.png)

## O que faz

- **Autoria humana (0–100)** — entrada humana direta (60 pts) mais esforço
  de curadoria (40).
- **Nota de curadoria (0–100)** — esforço de curadoria (60), candidatos
  revisados até 100 (25) e acabamento (15).
- **Nota artística (0–100)** — novidade (50) mais acabamento (50).
- **Risco de procedência (0–100)** — consentimento fraco dos dados (40),
  divulgação fraca (30), autonomia alta (20) e alegação de autoria
  exclusiva (10).
- **Alertas e rótulo** — consentimento fraco, divulgação fraca, alegação
  de autoria exclusiva, autonomia alta com pouca curadoria, poucas
  iterações, entrada humana mínima; o rótulo segue a participação de
  autoria e o esforço de curadoria.
- **Página trilíngue do estúdio** — interface completa em inglês (padrão),
  português e espanhol, com seletor EN/PT/ES visível e preferência salva
  em `localStorage`. Tela em cavalete lima, braço articulado e potes de
  tinta; clique num cartão para ver barras, alertas e rótulo.

## Demo (dados fictícios, 2026-12-18)

```text
$ ./bin/ara2091 demo
ARA 2091 — Autonomous Art Studio Lab (demo, 2026-12-18)
- W4 Curated Machine Garden       overall  79.1 exhibit-ready            authorship 57.0 curation 91.0 provenance-risk 24.0 label co-created
- W1 Arm Study in Lime            overall  74.8 exhibit-ready            authorship 65.0 curation 75.0 provenance-risk 16.0 label human-led
- W3 Dream Harvest 400            overall  41.2 rework                   authorship 11.0 curation 46.0 provenance-risk 85.0 label system-led
6 works · mean overall 59.6 · exhibit-ready 3 · with-disclosure 1 · rework 2 · highest provenance risk: Dream Harvest 400
```

![Gráfico geral versus risco de procedência](assets/grafico.svg)

## Como rodar

Requer toolchain Rust (`cargo`). Sem crates externos.

```sh
cargo build --release
./bin/ara2091 demo                       # demo offline
./bin/ara2091 demo --json                # demo em JSON
./bin/ara2091 demo --lang pt             # título da demo em português
./bin/ara2091 curate exemplo/obras.json  # suas obras
./bin/ara2091 grafico assets/grafico.svg # regenerar o gráfico
./bin/ara2091 serve                      # http://127.0.0.1:20910/
./bin/ara2091 --version
make check                               # testes + diff do gráfico + demo + exemplo
```

O JSON de entrada é `{"works":[...]}` (array puro também funciona); veja
`exemplo/obras.json` para campos e faixas exatos.

## API (só local, 127.0.0.1:20910)

- `GET /api/health` → `{"ok":true,"agente":"ara2091","porta":20910}`
- `GET /api/demo` → o estúdio da demo em JSON
- `POST /api/curate` com `{"works":[...]}` → análise completa em JSON

## Testes

```sh
cargo test
```

Os testes de i18n verificam que cada chave de dicionário aparece nos três
idiomas (EN/PT/ES), que o HTML servido embute seletor, inglês padrão e
preferência em `localStorage`, e que os três READMEs existem e se linkam.

## Privacidade

Local e privado por desenho: o servidor escuta só em `127.0.0.1:20910`,
sem CDN, sem telemetria e sem chamada de rede externa; as descrições das
suas obras nunca saem da máquina.

## Limites honestos

É um caderno de estúdio sobre números que você fornece. Não gera arte e
**não** resolve questão jurídica de autoria, direitos autorais ou
licenciamento: as notas de consentimento e divulgação são suas próprias
avaliações, não uma auditoria. Para exposições e vendas, busque
orientação jurídica e curatorial adequada e divulgue o processo no
rótulo — essa honestidade é o ponto do laboratório, não um substituto
dela.

## Licença

MIT — Copyright (c) 2026 allyxzs. Veja [LICENSE](LICENSE).
