//! JSON mínimo escrito à mão (sem crates): serialização do catálogo
//! e leitura de campos string dos POSTs e do arquivo de consulta.

use crate::catalogo::{categorias, Agente, CATALOGO};
use crate::nucleo::{filtrar, por_linguagem, Filtro};

/// Escapa uma string para JSON (aspas, barra, controles).
pub fn escapar(s: &str) -> String {
    let mut out = String::with_capacity(s.len() + 2);
    for c in s.chars() {
        match c {
            '"' => out.push_str("\\\""),
            '\\' => out.push_str("\\\\"),
            '\n' => out.push_str("\\n"),
            '\r' => out.push_str("\\r"),
            '\t' => out.push_str("\\t"),
            c if (c as u32) < 0x20 => out.push_str(&format!("\\u{:04x}", c as u32)),
            c => out.push(c),
        }
    }
    out
}

fn aspas(s: &str) -> String {
    format!("\"{}\"", escapar(s))
}

/// Um agente do catálogo como objeto JSON completo.
pub fn agente_json(ag: &Agente) -> String {
    format!(
        "{{\"numero\":{},\"nome\":{},\"funcao\":{},\"categoria\":{},\"objeto\":{},\"linguagem\":{},\"porta\":{},\"endereco\":{},\"repo\":{},\"comando\":{}}}",
        ag.numero,
        aspas(ag.nome),
        aspas(ag.funcao),
        aspas(ag.categoria),
        aspas(ag.objeto),
        aspas(ag.linguagem()),
        ag.porta(),
        aspas(&ag.endereco()),
        aspas(&ag.repo()),
        aspas(&ag.comando())
    )
}

pub fn agentes_json(agentes: &[&Agente]) -> String {
    let itens: Vec<String> = agentes.iter().map(|ag| agente_json(ag)).collect();
    format!("[{}]", itens.join(","))
}

/// Catálogo inteiro com contagens, para a página acender as 99 luzes.
pub fn catalogo_json() -> String {
    let linguagens: Vec<String> = por_linguagem()
        .iter()
        .map(|(nome, n)| format!("{}:{}", aspas(nome), n))
        .collect();
    let cats: Vec<String> = categorias()
        .iter()
        .map(|(nome, qtd, primeiro, ultimo)| {
            format!(
                "{{\"nome\":{},\"agentes\":{},\"primeiro\":{},\"ultimo\":{}}}",
                aspas(nome),
                qtd,
                primeiro,
                ultimo
            )
        })
        .collect();
    let todos: Vec<&Agente> = CATALOGO.iter().collect();
    format!(
        "{{\"agente\":\"ara999\",\"familia\":\"ARA 9xx — Inteligência & Pesquisa\",\"total\":{},\"primeiro\":{},\"ultimo\":{},\"por_linguagem\":{{{}}},\"categorias\":[{}],\"catalogo\":{}}}",
        CATALOGO.len(),
        CATALOGO.first().map(|a| a.numero).unwrap_or(0),
        CATALOGO.last().map(|a| a.numero).unwrap_or(0),
        linguagens.join(","),
        cats.join(","),
        agentes_json(&todos)
    )
}

/// Resumo da demonstração para a API: totais e buscas de exemplo.
pub fn demo_json() -> String {
    let clima = filtrar(&Filtro {
        busca: "clima".into(),
        ..Default::default()
    });
    let rust = filtrar(&Filtro {
        linguagem: "Rust".into(),
        ..Default::default()
    });
    let nums = |v: &[&Agente]| {
        v.iter()
            .map(|a| a.numero.to_string())
            .collect::<Vec<_>>()
            .join(",")
    };
    let linguagens: Vec<String> = por_linguagem()
        .iter()
        .map(|(nome, n)| format!("{}:{}", aspas(nome), n))
        .collect();
    format!(
        "{{\"agente\":\"ara999\",\"total\":{},\"primeiro\":900,\"ultimo\":998,\"categorias\":{},\"por_linguagem\":{{{}}},\"busca_clima\":[{}],\"filtro_rust\":[{}]}}",
        CATALOGO.len(),
        categorias().len(),
        linguagens.join(","),
        nums(&clima),
        nums(&rust)
    )
}

/// Lê um campo string de um objeto JSON simples: `"campo": "valor"`,
/// com escapes básicos e `\uXXXX`. Suficiente para os POSTs locais e
/// para o arquivo de consulta de exemplo.
pub fn campo_string(corpo: &str, campo: &str) -> Option<String> {
    let chave = format!("\"{}\"", campo);
    let inicio = corpo.find(&chave)? + chave.len();
    let resto = corpo[inicio..].trim_start();
    let resto = resto.strip_prefix(':')?.trim_start();
    let mut chars = resto.chars();
    if chars.next()? != '"' {
        return None;
    }
    let mut out = String::new();
    let mut it = chars.peekable();
    while let Some(c) = it.next() {
        match c {
            '"' => return Some(out),
            '\\' => match it.next()? {
                '"' => out.push('"'),
                '\\' => out.push('\\'),
                '/' => out.push('/'),
                'n' => out.push('\n'),
                'r' => out.push('\r'),
                't' => out.push('\t'),
                'b' => out.push('\u{0008}'),
                'f' => out.push('\u{000C}'),
                'u' => {
                    let hex: String = it.by_ref().take(4).collect();
                    let codigo = u32::from_str_radix(&hex, 16).ok()?;
                    out.push(char::from_u32(codigo)?);
                }
                _ => return None,
            },
            c => out.push(c),
        }
    }
    None
}
