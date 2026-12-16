<p align="center">
  <img src="assets/demo.gif" width="820" alt="Cúpula do observatório supremo: as 99 luzes do painel sinóptico acendem categoria a categoria, até a busca clima destacar as suas 9">
</p>

<p align="center">
  <img src="assets/logo.svg" width="110" alt="Logo do ARA 999 · Central Suprema de Inteligência: cúpula de observatório com telescópio sobre o painel de 99 luzes">
</p>

# ARA 999 · Central Suprema de Inteligência

> **A cúpula que fecha a família 9xx: 99 luzes, de 900 a 998, todas na sua máquina.**

O hub final da família **ARA 9xx — Inteligência & Pesquisa**. A primeira
central (929) catalogava a leva inicial, 900–928; esta Central Suprema
encerra a família com o catálogo completo dos **99 agentes de 900 a
998** — inclusive o próprio 929 — organizados em 12 categorias, com
busca sem acento, filtros por linguagem e categoria, e a ficha de cada
agente com função, objeto da página, porta local, repo e comando para
subir. Tudo local e offline, em Rust só com a biblioteca padrão: sem
crates externas, sem nuvem, sem conta, sem telemetria.

## O que faz

- **Catálogo completo 900–998**: nome, função, categoria, UI-objeto,
  linguagem (rotação da família: Go, TypeScript, Python, Rust), porta
  local `127.0.0.1:NNN0`, repo `allyxzs/araNNN` e comando de cada agente.
- **12 categorias temáticas**, de *Fundamentos da inteligência*
  (900–911) a *Fronteiras* (993–998), passando por agentes em sociedade,
  avaliação e privacidade, robótica e corpo, planeta e cosmos.
- **Busca e filtros**: texto livre sem acento nem caixa (todos os termos
  precisam casar), por linguagem e por categoria, combináveis — no CLI,
  por arquivo JSON de consulta e na página do painel.
- **Painel sinóptico**: a cúpula do observatório supremo sobre a grade
  de 99 luzes coloridas por linguagem; clique numa luz para ver a ficha,
  busque para apagar as que não casam.
- **Demo determinística** que varre o catálogo inteiro e mostra buscas
  de exemplo, e **gráfico SVG** do painel gerado pelo próprio código,
  conferido byte a byte no CI.

## Demonstração

`./bin/ara999 demo` (trecho; a saída completa lista os 99 agentes):

```text
ARA 999 · Central Suprema de Inteligência — a cúpula que fecha a família 9xx
Painel sinóptico com as 99 luzes de 900 a 998, tudo local e offline.

ARA 9xx — Inteligência & Pesquisa: 99 agentes catalogados (900–998) + esta Central Suprema (999)
linguagens: Go 25 · TypeScript 25 · Python 25 · Rust 24
categorias: 12 faixas temáticas · portas locais 127.0.0.1:9000–9980 (NNN0 de cada agente)

Categorias:
  Fundamentos da inteligência            12 agentes (900–911)
  Confiança, ciência e vida               8 agentes (912–919)
  Sociedade, corpo e a primeira central  10 agentes (920–929)
  Agentes em sociedade                   10 agentes (930–939)
  Avaliação, defesa e privacidade        10 agentes (940–949)
  Modelos e hardware                      6 agentes (950–955)
  Robótica e corpo                        6 agentes (956–961)
  Mente, vida e planeta                   7 agentes (962–968)
  Planeta, matéria e cosmos               8 agentes (969–976)
  Energia, clima e futuro                 8 agentes (977–984)
  Sociedade, cultura e futuros            8 agentes (985–992)
  Fronteiras                              6 agentes (993–998)

Catálogo completo:
  900  Orquestrador Multiagente         Go         127.0.0.1:9000  Fundamentos da inteligência
  901  Pesquisa Profunda                TypeScript 127.0.0.1:9010  Fundamentos da inteligência
  ...
  998  Internet Interplanetária         Python     127.0.0.1:9980  Fronteiras

Busca de exemplo "clima": 917, 977, 978, 979, 980, 981, 982, 983, 984
Filtro de exemplo Rust (24 agentes): 903, 907, 911, 915, 919, 923, 927, 931, 935, 939, 943, 947, 951, 955, 959, 963, 967, 971, 975, 979, 983, 987, 991, 995
Categoria de exemplo "Agentes em sociedade": 930, 931, 932, 933, 934, 935, 936, 937, 938, 939
```

A busca `clima` acende 9 luzes: o 917 (Clima & Planeta) e toda a
categoria *Energia, clima e futuro* (977–984).

<p align="center">
  <img src="assets/print.png" width="820" alt="Print da Central Suprema: cúpula com telescópio, painel de 99 luzes numeradas e a ficha da luz 998">
</p>

<p align="center">
  <img src="assets/grafico.svg" width="820" alt="Painel sinóptico em SVG gerado pelo comando grafico: cúpula, 99 luzes coloridas por linguagem e legenda com as contagens">
</p>

## Como rodar

Requer Rust (cargo) — nenhuma crate externa é baixada.

```sh
./bin/ara999 demo                          # varre o catálogo inteiro
./bin/ara999 catalogo                      # lista os 99 agentes
./bin/ara999 busca clima                   # busca sem acento nem caixa
./bin/ara999 catalogo --linguagem Rust     # filtro por linguagem
./bin/ara999 consultar exemplo/consulta.json
./bin/ara999 ficha 975                     # ficha completa de um agente
./bin/ara999 categorias                    # as 12 faixas temáticas
./bin/ara999 grafico                       # regenera assets/grafico.svg
./bin/ara999 serve                         # cúpula e painel em http://127.0.0.1:9990/
./bin/ara999 --help
```

O arquivo de consulta é um JSON simples, com campos opcionais:

```json
{ "busca": "clima", "linguagem": "", "categoria": "" }
```

## API local

O servidor escuta só em `127.0.0.1:9990`:

| Rota | O que devolve |
| --- | --- |
| `GET /` | a cúpula e o painel sinóptico das 99 luzes |
| `GET /api/health` | `{"ok":true,"agente":"ara999","nome":"Central Suprema de Inteligência","porta":9990}` |
| `GET /api/demo` | totais, contagens e buscas de exemplo em JSON |
| `GET /api/catalogo` | catálogo completo (99 agentes) com categorias e contagens |
| `GET /api/ficha?numero=975` | ficha de um agente (404 fora de 900–998) |
| `POST /api/busca` | `{"busca":"clima","linguagem":"","categoria":""}` → agentes que casam |

## Testes

```sh
make check   # cargo test + grafico conferido byte a byte
```

16 testes de integração cobrem o catálogo sem buraco (900–998),
linguagens e contagens, categorias contíguas, busca sem acento,
filtros combinados, ficha, demo e gráfico determinísticos e a API
(health/demo/catálogo/ficha/busca/página offline, 404/405).

## Privacidade

A Central só cataloga e aponta: ela não conversa com os outros agentes
nem com a rede. O servidor escuta apenas em `127.0.0.1`, a página é
100% offline (sem CDN nem fontes externas) e nenhum dado sai da sua
máquina. Cada agente da família roda localmente na sua porta `NNN0` —
quem acende cada luz é você.

## Licença

MIT © 2026 allyxzs — veja [LICENSE](LICENSE).
