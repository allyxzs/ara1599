<p align="center"><img src="assets/demo.gif" alt="Demo ARA 1599" width="720"></p>

<p align="center"><img src="assets/logo.svg" alt="Logo ARA 1599" width="120"></p>

# ARA 1599 — Central de Justicia

**El catálogo-palacio de justicia de la familia ARA 15xx — 99 agentes de justicia, derechos y sociedad, navegables por lenguaje y tema.**

[English](README.md) · [Português](README.pt-BR.md) · [Español](README.es.md)

![CI](https://github.com/allyxzs/ara1599/actions/workflows/ci.yml/badge.svg)

## Qué hace

ARA 1599 es el catálogo y centro de la familia ARA 15xx (justicia, derechos y sociedad). Integra los nombres, funciones y lenguajes exactos de ara1500–ara1598, cuenta agentes por lenguaje (Go 25 · TypeScript 25 · Python 25 · Rust 24) y por tema (15 temas: consumo, proceso, vivienda, trabajo, digital, cívico, familia, inmuebles, movilidad, salud, inclusión, educación, negocios, creadores, ambiente) y permite buscar/filtrar por lenguaje, tema, nombre, función o número — sin distinguir acentos — con enlace a cada repositorio en GitHub (solo enlaces; el servidor no hace llamadas de red).

- Fachada de palacio de justicia ámbar sobre pizarra — frontón, columnas y escalinata — con píldoras de filtro por lenguaje y tema
- Búsqueda por término, lenguaje, tema o número (prueba `consumer`, `consumidor`, `1598`)
- Contadores por lenguaje y por tema, siempre visibles
- Interfaz trilingüe EN (predeterminado) / PT / ES con preferencia guardada
- CLI + API JSON local, demo sin conexión determinista, gráfico SVG del propio código

## Interfaz

![ARA 1599](assets/print.png)

## Gráfico generado por el propio código

![gráfico](assets/grafico.svg)

## Ejecutar localmente

Sin dependencias externas. Solo biblioteca estándar. (Rust, sin crates externos)

```bash
./bin/ara1599 demo
./bin/ara1599 catalog consumer
./bin/ara1599 search exemplo/busca.json
./bin/ara1599 grafico assets/grafico.svg
./bin/ara1599 serve   # http://127.0.0.1:15990
make check
```

## Demo determinista (extracto)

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

## Ejemplo de entrada

Mira [`exemplo/busca.json`](exemplo/busca.json) — búsqueda fija de agentes Rust del tema `process` (3 resultados: ara1503, ara1591, ara1595), totalmente sin conexión. Los datos del catálogo están integrados en `src/catalogo.rs`.

## API local

| Método | Ruta | Descripción |
|---|---|---|
| GET | `/api/health` | `{"ok":true,"agente":"ara1599","porta":15990}` |
| GET | `/api/demo` | catálogo completo + contadores por tema/lenguaje |
| GET | `/api/catalog?q=&lang=&theme=` | búsqueda/filtro por término, lenguaje y tema |
| POST | `/api/search` | búsqueda `{"query":"","lang":"Rust","theme":"process"}` |

## Pruebas

```bash
make test
make check   # pruebas + diff del gráfico byte a byte + demo + ejemplo
```

## Privacidad

Funciona solo en `127.0.0.1:15990`, sin conexión, sin telemetría, sin CDN y sin nube. Los únicos enlaces salientes son los de los repositorios de GitHub en los que haces clic. La interfaz es trilingüe (EN predeterminado, PT, ES) con la preferencia guardada en `localStorage`.

## Aviso legal

Este centro y los agentes que cataloga ofrecen solo información general y herramientas de organización. **No son asesoramiento jurídico** y no reemplazan a un abogado, defensor público, tribunal u organismo oficial. Las leyes y plazos varían según el lugar y cambian con el tiempo: confirma tu caso con un profesional cualificado.

## Límites honestos

Este centro es una foto integrada y sin conexión del catálogo ara1500–ara1598. No comprueba si un repositorio está en línea, renombrado o actualizado, y los nombres/funciones de los agentes se muestran tal como se definieron en el plan de la familia (las etiquetas de tema se traducen solo para mostrarlas).

## Licencia

MIT © 2026 allyxzs. Mira [LICENSE](LICENSE).
