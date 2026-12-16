//! O painel sinóptico em SVG, gerado pelo próprio código: a cúpula
//! do observatório supremo sobre a grade de 99 luzes (11 × 9), uma
//! por agente de 900 a 998, colorida pela linguagem. Determinístico
//! byte a byte — o `make check` confere com diff.

use crate::catalogo::CATALOGO;
use crate::nucleo::por_linguagem;

/// Cor da luz de cada linguagem no painel (latão, céu e ferrugem).
pub fn cor_linguagem(linguagem: &str) -> &'static str {
    match linguagem {
        "Go" => "#2a9d8f",
        "TypeScript" => "#4a7fb5",
        "Python" => "#d9a441",
        _ => "#c65d3b", // Rust
    }
}

fn escapar_xml(s: &str) -> String {
    s.replace('&', "&amp;")
        .replace('<', "&lt;")
        .replace('>', "&gt;")
}

/// Painel sinóptico completo: cúpula, telescópio, 99 luzes e legenda.
pub fn grafico_svg() -> String {
    let largura = 1100;
    let altura = 780;
    let mut s = String::new();
    s.push_str(&format!(
        "<svg xmlns=\"http://www.w3.org/2000/svg\" width=\"{}\" height=\"{}\" viewBox=\"0 0 {} {}\">\n",
        largura, altura, largura, altura
    ));
    s.push_str("<rect width=\"1100\" height=\"780\" fill=\"#10182b\"/>\n");
    // Estrelas fixas do céu da cúpula (posições determinísticas).
    for i in 0..60u32 {
        let x = (i * 173 + 41) % 1060 + 20;
        let y = (i * 97 + 13) % 150 + 14;
        let r = if i % 5 == 0 { 2 } else { 1 };
        s.push_str(&format!(
            "<circle cx=\"{}\" cy=\"{}\" r=\"{}\" fill=\"#e8dcc0\" opacity=\"0.8\"/>\n",
            x, y, r
        ));
    }
    // Cúpula do observatório supremo, com a fenda aberta e o telescópio.
    s.push_str("<path d=\"M350 210 A200 200 0 0 1 750 210 Z\" fill=\"#1d2a47\" stroke=\"#b08d4f\" stroke-width=\"4\"/>\n");
    s.push_str("<path d=\"M540 22 L560 22 L566 210 L534 210 Z\" fill=\"#10182b\"/>\n");
    s.push_str("<g stroke=\"#d9c08a\" stroke-width=\"7\" stroke-linecap=\"round\"><line x1=\"550\" y1=\"196\" x2=\"618\" y2=\"74\"/></g>\n");
    s.push_str("<circle cx=\"550\" cy=\"196\" r=\"11\" fill=\"#b08d4f\"/>\n");
    s.push_str("<rect x=\"320\" y=\"210\" width=\"460\" height=\"26\" fill=\"#243354\" stroke=\"#b08d4f\" stroke-width=\"3\"/>\n");
    s.push_str("<text x=\"550\" y=\"52\" text-anchor=\"middle\" font-family=\"Georgia, serif\" font-size=\"30\" fill=\"#f0e3c0\">ARA 999 · Central Suprema de Inteligência</text>\n");
    s.push_str("<text x=\"550\" y=\"80\" text-anchor=\"middle\" font-family=\"Georgia, serif\" font-size=\"16\" fill=\"#b9c4dd\">as 99 luzes da família 9xx — Inteligência &amp; Pesquisa (900–998)</text>\n");
    // Grade sinóptica: 11 colunas × 9 linhas = 99 luzes.
    let x0 = 70;
    let y0 = 268;
    let passo_x = 88;
    let passo_y = 46;
    for (i, ag) in CATALOGO.iter().enumerate() {
        let col = (i % 11) as i32;
        let lin = (i / 11) as i32;
        let cx = x0 + col * passo_x + 38;
        let cy = y0 + lin * passo_y + 18;
        let cor = cor_linguagem(ag.linguagem());
        s.push_str(&format!(
            "<g><title>{} · {} — {}</title><circle cx=\"{}\" cy=\"{}\" r=\"17\" fill=\"{}\" fill-opacity=\"0.25\"/><circle cx=\"{}\" cy=\"{}\" r=\"11\" fill=\"{}\" stroke=\"#e8dcc0\" stroke-width=\"1.5\"/><text x=\"{}\" y=\"{}\" text-anchor=\"middle\" font-family=\"monospace\" font-size=\"10\" fill=\"#10182b\" font-weight=\"bold\">{}</text></g>\n",
            ag.numero,
            escapar_xml(ag.nome),
            escapar_xml(ag.categoria),
            cx, cy, cor, cx, cy, cor, cx, cy + 3, ag.numero
        ));
    }
    // Legenda das linguagens com as contagens reais do catálogo.
    let mut lx = 70;
    for (nome, qtd) in por_linguagem() {
        s.push_str(&format!(
            "<circle cx=\"{}\" cy=\"716\" r=\"9\" fill=\"{}\" stroke=\"#e8dcc0\"/><text x=\"{}\" y=\"721\" font-family=\"Georgia, serif\" font-size=\"16\" fill=\"#e8dcc0\">{} · {}</text>\n",
            lx,
            cor_linguagem(nome),
            lx + 16,
            nome,
            qtd
        ));
        lx += 240;
    }
    s.push_str("<text x=\"550\" y=\"756\" text-anchor=\"middle\" font-family=\"Georgia, serif\" font-size=\"14\" fill=\"#8fa0c2\">cada luz é um agente local em 127.0.0.1:NNN0 · painel gerado pelo próprio ara999 (comando grafico)</text>\n");
    s.push_str("</svg>\n");
    s
}
