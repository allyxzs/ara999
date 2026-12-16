# Changelog — ARA 999 · Central Suprema de Inteligência

## 1.0.0 — 2026-12-16

- Primeira versão: hub final da família ARA 9xx (Inteligência &
  Pesquisa) em Rust, só stdlib, sem crates externas, local e privado
  em `127.0.0.1:9990`.
- Catálogo completo dos 99 agentes de 900 a 998 (nomes de 900–968 dos
  READMEs locais; 969–998 das atribuições da Edith), incluindo a
  primeira central, 929 — Central de Inteligência.
- 12 categorias temáticas contíguas (Fundamentos da inteligência a
  Fronteiras), linguagem pela rotação da família (Go 25, TypeScript
  25, Python 25, Rust 24), porta local NNN0, repo e comando por agente.
- Busca sem acento nem caixa e filtros por linguagem e categoria,
  combináveis; ficha completa de cada agente.
- CLI: `demo` determinística que varre o catálogo, `catalogo`,
  `busca`, `consultar` (arquivo JSON, exemplo em
  `exemplo/consulta.json`), `ficha`, `categorias`, `grafico`,
  `serve`, `--version`/`--help`.
- Cúpula do observatório supremo com painel sinóptico de 99 luzes
  coloridas por linguagem, busca que apaga as luzes que não casam e
  ficha de plantão ao clicar.
- API JSON local: `/api/health`, `/api/demo`, `/api/catalogo`,
  `/api/ficha?numero=`, `POST /api/busca` (404/405 tratados).
- `assets/grafico.svg` (painel sinóptico) gerado pelo próprio código
  e conferido byte a byte no CI; `demo.gif`/`print.png` (820×460) e
  `logo.svg` gerados com PIL (`tools/make_assets.py`), com as luzes
  acendendo categoria a categoria.
- 16 testes de integração (catálogo, busca, demo, gráfico, API,
  página offline).
