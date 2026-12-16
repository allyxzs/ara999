//! Núcleo da Central Suprema: busca e filtros sobre o catálogo
//! 900–998, contagens por linguagem e categoria e a demonstração
//! determinística que varre a família inteira. Sem rede: a Central
//! cataloga e aponta para as portas locais; quem conversa com cada
//! agente é você, na sua máquina.

use crate::catalogo::{categorias, por_numero, Agente, CATALOGO};

/// Minúsculas sem acento, para a busca achar "simulacao" e "simulação".
pub fn normalizar(texto: &str) -> String {
    texto
        .chars()
        .map(|c| match c {
            'á' | 'à' | 'â' | 'ã' | 'ä' | 'Á' | 'À' | 'Â' | 'Ã' | 'Ä' => 'a',
            'é' | 'è' | 'ê' | 'ë' | 'É' | 'È' | 'Ê' | 'Ë' => 'e',
            'í' | 'ì' | 'î' | 'ï' | 'Í' | 'Ì' | 'Î' | 'Ï' => 'i',
            'ó' | 'ò' | 'ô' | 'õ' | 'ö' | 'Ó' | 'Ò' | 'Ô' | 'Õ' | 'Ö' => 'o',
            'ú' | 'ù' | 'û' | 'ü' | 'Ú' | 'Ù' | 'Û' | 'Ü' => 'u',
            'ç' | 'Ç' => 'c',
            'ñ' | 'Ñ' => 'n',
            outro => outro.to_ascii_lowercase(),
        })
        .collect::<String>()
        .trim()
        .to_string()
}

/// Filtro de consulta ao catálogo: texto livre + linguagem + categoria.
#[derive(Debug, Default, Clone)]
pub struct Filtro {
    pub busca: String,
    pub linguagem: String,
    pub categoria: String,
}

/// Agentes que casam com o filtro, em ordem numérica. A busca é por
/// termos (todos precisam aparecer) sobre número, nome, função,
/// categoria, objeto e linguagem, sem acento nem caixa.
pub fn filtrar(filtro: &Filtro) -> Vec<&'static Agente> {
    let busca = normalizar(&filtro.busca);
    let linguagem = normalizar(&filtro.linguagem);
    let categoria = normalizar(&filtro.categoria);
    CATALOGO
        .iter()
        .filter(|ag| {
            if !linguagem.is_empty() && normalizar(ag.linguagem()) != linguagem {
                return false;
            }
            if !categoria.is_empty() && normalizar(ag.categoria) != categoria {
                return false;
            }
            if busca.is_empty() {
                return true;
            }
            let alvo = normalizar(&format!(
                "{} {} {} {} {} {} ara{}",
                ag.numero,
                ag.nome,
                ag.funcao,
                ag.categoria,
                ag.objeto,
                ag.linguagem(),
                ag.numero
            ));
            busca.split_whitespace().all(|termo| alvo.contains(termo))
        })
        .collect()
}

/// Quantos agentes por linguagem, na ordem da rotação da família.
pub fn por_linguagem() -> Vec<(&'static str, usize)> {
    ["Go", "TypeScript", "Python", "Rust"]
        .iter()
        .map(|ling| {
            (
                *ling,
                CATALOGO.iter().filter(|ag| ag.linguagem() == *ling).count(),
            )
        })
        .collect()
}

/// Linha compacta de um agente no catálogo impresso.
pub fn linha(ag: &Agente) -> String {
    format!(
        "  {}  {:<32} {:<10} 127.0.0.1:{:<5} {}",
        ag.numero,
        ag.nome,
        ag.linguagem(),
        ag.porta(),
        ag.categoria
    )
}

/// Ficha completa de um agente: função, objeto, porta, repo e comando.
pub fn ficha(ag: &Agente) -> String {
    format!(
        "ARA {} · {}\n  função:    {}\n  categoria: {}\n  objeto:    {}\n  linguagem: {} (só biblioteca padrão)\n  endereço:  {} (só na sua máquina)\n  repo:      {}\n  comando:   {}   ·   demo: ./bin/ara{} demo\n",
        ag.numero,
        ag.nome,
        ag.funcao,
        ag.categoria,
        ag.objeto,
        ag.linguagem(),
        ag.endereco(),
        ag.repo(),
        ag.comando(),
        ag.numero
    )
}

/// Resumo da família em poucas linhas (cabeçalho da demo e da página).
pub fn resumo() -> String {
    let linguagens = por_linguagem()
        .iter()
        .map(|(nome, n)| format!("{} {}", nome, n))
        .collect::<Vec<_>>()
        .join(" · ");
    format!(
        "ARA 9xx — Inteligência & Pesquisa: {} agentes catalogados ({}–{}) + esta Central Suprema (999)\nlinguagens: {}\ncategorias: {} faixas temáticas · portas locais 127.0.0.1:9000–9980 (NNN0 de cada agente)",
        CATALOGO.len(),
        CATALOGO.first().map(|a| a.numero).unwrap_or(0),
        CATALOGO.last().map(|a| a.numero).unwrap_or(0),
        linguagens,
        categorias().len()
    )
}

fn numeros(agentes: &[&Agente]) -> String {
    agentes
        .iter()
        .map(|a| a.numero.to_string())
        .collect::<Vec<_>>()
        .join(", ")
}

/// Demonstração determinística e offline: varre o catálogo inteiro,
/// conta por linguagem e categoria e mostra buscas de exemplo.
pub fn relatorio_demo() -> String {
    let mut out = String::new();
    out.push_str("ARA 999 · Central Suprema de Inteligência — a cúpula que fecha a família 9xx\n");
    out.push_str("Painel sinóptico com as 99 luzes de 900 a 998, tudo local e offline.\n\n");
    out.push_str(&resumo());
    out.push_str("\n\nCategorias:\n");
    for (nome, qtd, primeiro, ultimo) in categorias() {
        out.push_str(&format!(
            "  {:<38} {:>2} agentes ({}–{})\n",
            nome, qtd, primeiro, ultimo
        ));
    }
    out.push_str("\nCatálogo completo:\n");
    for ag in CATALOGO {
        out.push_str(&linha(ag));
        out.push('\n');
    }
    let clima = filtrar(&Filtro {
        busca: "clima".into(),
        ..Default::default()
    });
    let rust = filtrar(&Filtro {
        linguagem: "Rust".into(),
        ..Default::default()
    });
    let agentes = filtrar(&Filtro {
        categoria: "Agentes em sociedade".into(),
        ..Default::default()
    });
    out.push_str(&format!(
        "\nBusca de exemplo \"clima\": {}\nFiltro de exemplo Rust ({} agentes): {}\nCategoria de exemplo \"Agentes em sociedade\": {}\n",
        numeros(&clima),
        rust.len(),
        numeros(&rust),
        numeros(&agentes)
    ));
    if let Some(hub) = por_numero(929) {
        out.push_str(&format!(
            "\nA primeira central continua no posto: {} · {} em {}.\n",
            hub.numero,
            hub.nome,
            hub.endereco()
        ));
    }
    out.push_str("Ficha de qualquer luz: ./bin/ara999 ficha 975 · painel no navegador: ./bin/ara999 serve\n");
    out
}
