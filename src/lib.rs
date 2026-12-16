//! ARA 999 · Central Suprema de Inteligência — o hub final que
//! encerra e conecta toda a família ARA 9xx (Inteligência &
//! Pesquisa), 100% local em português.
//!
//! Catálogo completo dos 99 agentes de 900 a 998, com categorias,
//! busca sem acento, filtros por linguagem e categoria, ficha com
//! porta local NNN0, repo e comando de cada agente, e o painel
//! sinóptico de 99 luzes sob a cúpula do observatório supremo.
//! Só stdlib: nenhuma crate externa, nenhuma rede (o servidor
//! escuta apenas em 127.0.0.1:9990).

pub mod catalogo;
pub mod grafico;
pub mod json;
pub mod nucleo;
pub mod web;
