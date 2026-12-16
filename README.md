<p align="center">
  <img src="assets/logo.svg" width="220" alt="Palco com cortinas vermelhas e friso dourado">
</p>

<h1 align="center">ARA 873 — Ópera &amp; Musical</h1>

<p align="center"><em>A cortina sobe, o libreto se organiza.</em></p>

<p align="center">
  <img src="assets/demo.gif" width="820" alt="Palco de ópera animado: cortinas se abrindo, camarotes acesos e o programa da noite em destaque">
</p>

<p align="center">
  <img src="assets/print.png" width="820" alt="Palco do ARA 873 com bambolina, cortinas vermelhas de friso dourado, camarotes e o programa de A Noite do Farol">
</p>

O **Ópera &amp; Musical** é o agente da família ARA para quem escreve, monta ou
estuda espetáculos cantados: ele lê o seu **libreto em texto simples** e
devolve a **estrutura de atos e cenas**, o **mapa de árias, duetos, coros e
ensembles**, o **elenco com suas vozes** (falas, palavras e números de cada
personagem) e uma **estimativa de duração de palco** por cena e por ato —
ótimo para planejar ensaios, intervalos e a ordem da noite. Tudo **local e
privado**, só em `127.0.0.1:8730`, sem nuvem e sem conta: seu libreto não sai
da sua máquina.

## O que ele faz

- **Estrutura completa** — atos (arábicos ou romanos) e cenas com título,
  falas e palavras contadas cena a cena.
- **Mapa de números musicais** — `[Ária]`, `[Dueto]`, `[Coro]`, `[Ensemble]`,
  `[Terceto]`, `[Quarteto]` e `[Recitativo]`, com quem canta e onde entra
  (ato/cena), mais a contagem por tipo.
- **Elenco e vozes** — soprano, tenor, barítono, mezzo… declarados no
  `ELENCO:`, cruzados com quem realmente fala e canta (quem aparece sem
  estar no elenco entra na lista mesmo assim).
- **Duração estimada de palco** — texto a ~140 palavras/min mais a duração
  típica de cada número (ária 4 min, dueto 5, coro 3,5, ensemble 6…).
- **Palco web** — cortina vermelha de friso dourado, camarotes acesos,
  programa da noite e editor de libreto que reanalisa na hora.
- **CLI e API JSON** para terminal e integrações locais.

## Demo conferida

Saída real de `./bin/ara873 demo` (libreto fictício fixo, determinístico):

```text
ARA 873 — Ópera & Musical (demo determinística, 2026-12-16)
Libreto: "A Noite do Farol" · 2 ato(s) · 4 cena(s) · duração estimada de palco: 26,5 min

Elenco e vozes:
  Aurora — soprano · 2 fala(s), 18 palavra(s), 2 número(s) musical(is)
  Tomás — tenor · 2 fala(s), 22 palavra(s), 1 número(s) musical(is)
  Capitão Rui — barítono · 2 fala(s), 20 palavra(s), 0 número(s) musical(is)
  Dona Maré — mezzo-soprano · 1 fala(s), 10 palavra(s), 1 número(s) musical(is)

Estrutura e mapa de números:
  ATO 1 — 2 cena(s), 3 número(s), ~12,8 min
    Cena 1 — O cais ao entardecer (2 fala(s), ~7,7 min)
      [Coro] "Redes ao vento" — Pescadores
      [Ária] "Degraus de pedra" — Aurora
    Cena 2 — A torre do farol (2 fala(s), ~5,1 min)
      [Dueto] "Duas chamas" — Aurora e Tomás
  ATO 2 — 2 cena(s), 3 número(s), ~13,7 min
    Cena 1 — A tempestade (1 fala(s), ~7,6 min)
      [Coro] "O mar se levanta" — Pescadores e Marujos
      [Ária] "Prece da maré" — Dona Maré
    Cena 2 — O amanhecer (2 fala(s), ~6,1 min)
      [Ensemble] "A luz que fica" — Todos

Números musicais: 2 Coro, 1 Dueto, 1 Ensemble, 2 Ária.
```

<p align="center">
  <img src="assets/grafico.svg" width="820" alt="Gráfico da duração estimada por cena, com círculos marcando os números musicais">
</p>

## Como rodar

Requer Rust (cargo) — sem nenhuma crate externa.

```sh
./bin/ara873 demo                          # libreto de exemplo
./bin/ara873 analisar exemplo/libreto.txt  # seu libreto
./bin/ara873 grafico assets/grafico.svg    # regenera o gráfico
./bin/ara873 serve                         # palco em http://127.0.0.1:8730
make test                                  # testes
make check                                 # testes + gráfico byte a byte
```

O formato do libreto é texto simples, pensado para escrever rápido:

```text
TITULO: A Noite do Farol
ELENCO:
- Aurora | soprano
- Tomás | tenor
ATO 1
CENA 1 — O cais ao entardecer
[Coro] "Redes ao vento" — Pescadores
AURORA: Eu subo a torre, pai. Conheço cada degrau no escuro.
[Ária] "Degraus de pedra" — Aurora
```

Rubricas entre parênteses são ignoradas na contagem; falas são linhas
`NOME: texto` em caixa-alta.

## API local

| Rota | O que devolve |
|---|---|
| `GET /` | palco web com cortina, camarotes e programa |
| `GET /api/health` | `{"ok":true,"agente":"ara873","porta":8730}` |
| `GET /api/demo` | estrutura completa do libreto de exemplo |
| `POST /api/analisar` | recebe `{"libreto":"..."}` (ou texto puro) e devolve elenco, atos/cenas, números, tipos e duração estimada |

## Testes

10 testes de integração em Rust (`cargo test`) cobrindo a leitura de atos e
cenas, elenco/vozes/falas, mapa e contagem de números, duração estimada,
erros claros (libreto sem atos, cena fora de ato), atos romanos, demo e
gráfico determinísticos, JSON e o servidor (health, demo, POST válido e
inválido, página e 404).

## Privacidade

Local e privado por desenho: o servidor escuta só em `127.0.0.1`, não há
chamadas de rede, CDN, fontes externas nem telemetria. Só biblioteca padrão
do Rust — zero crates para baixar ou auditar.

## Licença

MIT — veja [LICENSE](LICENSE). Copyright (c) 2026 allyxzs.
