<p align="center"><img src="assets/demo.gif" alt="Demo ARA 1599" width="720"></p>

<p align="center"><img src="assets/logo.svg" alt="Logo ARA 1599" width="120"></p>

# ARA 1599 — Central de Justiça

**O catálogo-fórum da família ARA 15xx — 99 agentes de justiça, direitos e sociedade, navegáveis por linguagem e tema.**

[English](README.md) · [Português](README.pt-BR.md) · [Español](README.es.md)

![CI](https://github.com/allyxzs/ara1599/actions/workflows/ci.yml/badge.svg)

## O que faz

O ARA 1599 é o catálogo e hub da família ARA 15xx (justiça, direitos e sociedade). Ele embute nomes, funções e linguagens exatos de ara1500–ara1598, conta agentes por linguagem (Go 25 · TypeScript 25 · Python 25 · Rust 24) e por tema (15 temas: consumidor, processo, moradia, trabalho, digital, cívico, família, imóveis, mobilidade, saúde, inclusão, educação, negócios, criadores, ambiente) e permite buscar/filtrar por linguagem, tema, nome, função ou número — sem diferenciar acentos — com link para cada repositório no GitHub (só links; o servidor não faz chamadas de rede).

- Fachada de fórum âmbar sobre ardósia — frontão, colunas e escadaria — com pílulas de filtro por linguagem e tema
- Busca por termo, linguagem, tema ou número (tente `consumer`, `consumidor`, `1598`)
- Contadores por linguagem e por tema, sempre visíveis
- Interface trilíngue EN (padrão) / PT / ES com preferência salva
- CLI + API JSON local, demo offline determinística, gráfico SVG do próprio código

## Interface

![ARA 1599](assets/print.png)

## Gráfico gerado pelo próprio código

![gráfico](assets/grafico.svg)

## Rodar localmente

Sem dependências externas. Só biblioteca padrão. (Rust, sem crates externas)

```bash
./bin/ara1599 demo
./bin/ara1599 catalog consumer
./bin/ara1599 search exemplo/busca.json
./bin/ara1599 grafico assets/grafico.svg
./bin/ara1599 serve   # http://127.0.0.1:15990
make check
```

## Demo determinística (trecho)

```text
ARA 1599 — Central Justice Hub (demo, 2026-12-18)
- ara1500 Tradutor Jurídico · Direitos do Consumidor [Go · consumer] https://github.com/allyxzs/ara1500
- ara1501 Contract Plain-Language Checker            [TypeScript · consumer] https://github.com/allyxzs/ara1501
- ara1502 Deadline Calculator BR                     [Python · process] https://github.com/allyxzs/ara1502
…
- ara1598 Community Legal Clinic Planner             [Python · process] https://github.com/allyxzs/ara1598
99 agents · 15 themes · 4 languages · showing 99 (query "", lang "", theme "")
  consumer 19 · process 10 · civic 10 · inclusion 9 · work 8 · family 7 · business 6 · …
  language Go 25 · TypeScript 25 · Python 25 · Rust 24
```

## Exemplo de entrada

Veja [`exemplo/busca.json`](exemplo/busca.json) — busca fixa por agentes Rust do tema `process` (3 resultados: ara1503, ara1591, ara1595), totalmente offline. Os dados do catálogo estão embutidos em `src/catalogo.rs`.

## API local

| Método | Rota | Descrição |
|---|---|---|
| GET | `/api/health` | `{"ok":true,"agente":"ara1599","porta":15990}` |
| GET | `/api/demo` | catálogo completo + contadores por tema/linguagem |
| GET | `/api/catalog?q=&lang=&theme=` | busca/filtro por termo, linguagem e tema |
| POST | `/api/search` | busca `{"query":"","lang":"Rust","theme":"process"}` |

## Testes

```bash
make test
make check   # testes + diff do gráfico byte a byte + demo + exemplo
```

## Privacidade

Roda só em `127.0.0.1:15990`, offline, sem telemetria, sem CDN e sem nuvem. Os únicos links de saída são os dos repositórios no GitHub que você clica. A interface é trilíngue (EN padrão, PT, ES) com preferência salva em `localStorage`.

## Ressalva jurídica

Este hub e os agentes que ele cataloga oferecem apenas informação geral e ferramentas de organização. **Não são aconselhamento jurídico** e não substituem advogado, defensoria pública, tribunal ou órgão oficial. Leis e prazos variam por lugar e mudam com o tempo — confirme seu caso com um profissional qualificado.

## Limites honestos

Este hub é um retrato embutido e offline do catálogo ara1500–ara1598. Ele não confere se um repositório está online, renomeado ou atualizado, e nomes/funções dos agentes aparecem exatamente como definidos no plano da família (rótulos de tema são traduzidos só para exibição).

## Licença

MIT © 2026 allyxzs. Veja [LICENSE](LICENSE).
