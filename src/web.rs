//! Servidor web local (só 127.0.0.1:9990) e a cúpula do observatório
//! supremo: painel sinóptico com as 99 luzes de 900 a 998, busca e
//! filtros por linguagem e categoria, ficha de cada agente com porta
//! e comando. Sem CDN, sem fontes externas: 100% offline.

use std::io::{Read, Write};
use std::net::{TcpListener, TcpStream};

use crate::catalogo::por_numero;
use crate::json::{agente_json, agentes_json, campo_string, catalogo_json, demo_json, escapar};
use crate::nucleo::{filtrar, Filtro};

pub const PORTA_PADRAO: u16 = 9990;
const JSON: &str = "application/json; charset=utf-8";

pub fn servir(porta: u16) -> std::io::Result<()> {
    let listener = TcpListener::bind(("127.0.0.1", porta))?;
    println!(
        "ARA 999 · Central Suprema de Inteligência — cúpula e painel das 99 luzes em http://127.0.0.1:{}/ (Ctrl+C para fechar)",
        porta
    );
    for fluxo in listener.incoming() {
        match fluxo {
            Ok(mut s) => {
                let _ = atender(&mut s);
            }
            Err(_) => continue,
        }
    }
    Ok(())
}

fn atender(s: &mut TcpStream) -> std::io::Result<()> {
    // Lê cabeçalhos + corpo inteiro (Content-Length), com teto de 256 KiB.
    let mut dados: Vec<u8> = Vec::new();
    let mut buf = [0u8; 8192];
    let mut fim_cabecalho: Option<usize> = None;
    let mut tamanho_corpo = 0usize;
    loop {
        let lidos = s.read(&mut buf)?;
        if lidos == 0 {
            break;
        }
        dados.extend_from_slice(&buf[..lidos]);
        if dados.len() > 262_144 {
            break;
        }
        if fim_cabecalho.is_none() {
            if let Some(pos) = dados.windows(4).position(|w| w == b"\r\n\r\n") {
                fim_cabecalho = Some(pos + 4);
                let cab = String::from_utf8_lossy(&dados[..pos]).to_lowercase();
                for linha in cab.lines() {
                    if let Some(v) = linha.strip_prefix("content-length:") {
                        tamanho_corpo = v.trim().parse().unwrap_or(0);
                    }
                }
            }
        }
        if let Some(fim) = fim_cabecalho {
            if dados.len() >= fim + tamanho_corpo {
                break;
            }
        }
    }
    let pedido = String::from_utf8_lossy(&dados).to_string();
    let mut partes = pedido.split_whitespace();
    let metodo = partes.next().unwrap_or("").to_string();
    let caminho = partes.next().unwrap_or("/").to_string();
    let corpo = pedido
        .split("\r\n\r\n")
        .nth(1)
        .unwrap_or("")
        .to_string();
    let (status, tipo, texto) = rotear(&metodo, &caminho, &corpo);
    let resposta = format!(
        "HTTP/1.1 {}\r\nContent-Type: {}\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{}",
        status,
        tipo,
        texto.len(),
        texto
    );
    s.write_all(resposta.as_bytes())
}

fn erro(status: &'static str, msg: &str) -> (&'static str, &'static str, String) {
    (
        status,
        JSON,
        format!("{{\"erro\":\"{}\"}}", escapar(msg)),
    )
}

/// Decodifica %XX e '+' de uma query string (UTF-8).
fn decodificar_url(s: &str) -> String {
    let bytes = s.as_bytes();
    let mut out: Vec<u8> = Vec::with_capacity(bytes.len());
    let mut i = 0;
    while i < bytes.len() {
        match bytes[i] {
            b'+' => {
                out.push(b' ');
                i += 1;
            }
            b'%' if i + 2 < bytes.len() => {
                let hex = std::str::from_utf8(&bytes[i + 1..i + 3]).unwrap_or("");
                match u8::from_str_radix(hex, 16) {
                    Ok(b) => {
                        out.push(b);
                        i += 3;
                    }
                    Err(_) => {
                        out.push(bytes[i]);
                        i += 1;
                    }
                }
            }
            b => {
                out.push(b);
                i += 1;
            }
        }
    }
    String::from_utf8_lossy(&out).to_string()
}

fn parametro(query: &str, nome: &str) -> Option<String> {
    let prefixo = format!("{}=", nome);
    query
        .split('&')
        .find_map(|par| par.strip_prefix(&prefixo))
        .map(decodificar_url)
}

/// Roteamento puro, testável sem socket: (status, content-type, corpo).
pub fn rotear(metodo: &str, caminho: &str, corpo: &str) -> (&'static str, &'static str, String) {
    let (rota, query) = match caminho.split_once('?') {
        Some((r, q)) => (r, q),
        None => (caminho, ""),
    };
    match (metodo, rota) {
        ("GET", "/") => ("200 OK", "text/html; charset=utf-8", pagina()),
        ("GET", "/api/health") => (
            "200 OK",
            JSON,
            "{\"ok\":true,\"agente\":\"ara999\",\"nome\":\"Central Suprema de Inteligência\",\"porta\":9990}"
                .to_string(),
        ),
        ("GET", "/api/demo") => ("200 OK", JSON, demo_json()),
        ("GET", "/api/catalogo") => ("200 OK", JSON, catalogo_json()),
        ("GET", "/api/ficha") => {
            let numero = parametro(query, "numero")
                .and_then(|v| v.parse::<u16>().ok());
            match numero.and_then(por_numero) {
                Some(ag) => ("200 OK", JSON, agente_json(ag)),
                None => erro(
                    "404 Not Found",
                    "informe ?numero= entre 900 e 998 (o 999 é esta Central)",
                ),
            }
        }
        ("POST", "/api/busca") => {
            let filtro = Filtro {
                busca: campo_string(corpo, "busca").unwrap_or_default(),
                linguagem: campo_string(corpo, "linguagem").unwrap_or_default(),
                categoria: campo_string(corpo, "categoria").unwrap_or_default(),
            };
            let achados = filtrar(&filtro);
            (
                "200 OK",
                JSON,
                format!(
                    "{{\"total\":{},\"agentes\":{}}}",
                    achados.len(),
                    agentes_json(&achados)
                ),
            )
        }
        _ => {
            let conhecidas = [
                "/",
                "/api/health",
                "/api/demo",
                "/api/catalogo",
                "/api/ficha",
                "/api/busca",
            ];
            if conhecidas.contains(&rota) {
                erro("405 Method Not Allowed", "método não aceito nesta rota")
            } else {
                erro("404 Not Found", "rota não existe nesta cúpula")
            }
        }
    }
}

/// A cúpula do observatório supremo sobre o painel sinóptico: céu de
/// latão e azul-noite, fenda aberta com telescópio, grade de 99 luzes
/// coloridas por linguagem e a ficha de plantão ao lado.
pub fn pagina() -> String {
    PAGINA.to_string()
}

const PAGINA: &str = r##"<!DOCTYPE html>
<html lang="pt-BR">
<head>
<meta charset="utf-8">
<meta name="viewport" content="width=device-width, initial-scale=1">
<title>ARA 999 · Central Suprema de Inteligência</title>
<style>
  * { box-sizing: border-box; }
  body { margin: 0; background: #0c1220; color: #e8dcc0;
         font-family: Georgia, "Times New Roman", serif; }
  header { text-align: center; padding: 18px 16px 4px; }
  h1 { margin: 6px 0 2px; font-size: 30px; font-weight: normal; letter-spacing: .5px; }
  .slogan { color: #b9c4dd; font-style: italic; margin: 0 0 6px; }
  .cupula { display: block; margin: 0 auto; max-width: 620px; width: 92%; }
  .controles { display: flex; flex-wrap: wrap; gap: 10px; justify-content: center;
               align-items: end; padding: 14px 16px 6px; }
  label { display: flex; flex-direction: column; gap: 4px; font-size: 13px;
          color: #b9c4dd; text-align: left; }
  input, select { background: #16203a; color: #f0e3c0; border: 1px solid #b08d4f;
                  border-radius: 6px; padding: 8px 10px; font: inherit; font-size: 15px; }
  input { width: 240px; }
  button.acao { background: #b08d4f; color: #10182b; border: 0; border-radius: 6px;
                padding: 9px 18px; font: inherit; font-weight: bold; cursor: pointer; }
  #placar { text-align: center; color: #b9c4dd; margin: 8px 0 2px; font-size: 15px; }
  main { display: flex; flex-wrap: wrap; gap: 18px; justify-content: center;
         padding: 12px 18px 26px; align-items: flex-start; }
  #painel { background: #10182b; border: 3px solid #b08d4f; border-radius: 14px;
            padding: 16px; display: grid; grid-template-columns: repeat(11, 52px);
            gap: 9px; box-shadow: inset 0 0 40px #000a; }
  .luz { width: 52px; height: 52px; border-radius: 50%; border: 2px solid #e8dcc0;
         color: #10182b; font: bold 13px monospace; cursor: pointer; padding: 0;
         box-shadow: 0 0 12px #000; }
  .luz:hover { outline: 2px solid #f0e3c0; }
  .luz.apagada { opacity: .13; box-shadow: none; }
  .luz.escolhida { outline: 3px solid #fff3d6; }
  #ficha { width: 330px; background: #f4ecd8; color: #26304a; border-radius: 6px;
           padding: 18px 20px; box-shadow: 0 6px 24px #000c;
           background-image: repeating-linear-gradient(#f4ecd8, #f4ecd8 27px, #e2d5b8 28px); }
  #ficha h2 { margin: 0 0 4px; font-size: 21px; }
  #ficha p { margin: 6px 0; line-height: 1.45; }
  #ficha code { background: #e7dcbf; padding: 1px 6px; border-radius: 4px;
                font-size: 13px; }
  .carimbo { display: inline-block; border: 2px solid #8a6d35; color: #8a6d35;
             border-radius: 4px; padding: 1px 8px; transform: rotate(-3deg);
             font-size: 12px; letter-spacing: 1px; margin-top: 8px; }
  footer { text-align: center; color: #8fa0c2; font-size: 13px; padding: 0 16px 22px; }
  .legenda span { margin: 0 10px; }
  .ponto { display: inline-block; width: 11px; height: 11px; border-radius: 50%;
           border: 1px solid #e8dcc0; vertical-align: -1px; margin-right: 5px; }
</style>
</head>
<body>
<header>
  <svg class="cupula" viewBox="0 0 620 190" role="img" aria-label="Cúpula do observatório supremo com a fenda aberta e o telescópio apontado para as estrelas">
    <rect width="620" height="190" fill="#0c1220"/>
    <g fill="#e8dcc0"><circle cx="60" cy="30" r="2"/><circle cx="140" cy="18" r="1.5"/>
    <circle cx="480" cy="24" r="2"/><circle cx="560" cy="44" r="1.5"/>
    <circle cx="90" cy="80" r="1.5"/><circle cx="540" cy="95" r="2"/>
    <circle cx="205" cy="40" r="1.5"/><circle cx="420" cy="52" r="1.5"/></g>
    <path d="M140 168 A170 170 0 0 1 480 168 Z" fill="#1d2a47" stroke="#b08d4f" stroke-width="4"/>
    <path d="M300 6 L320 6 L326 168 L294 168 Z" fill="#0c1220"/>
    <line x1="310" y1="156" x2="372" y2="44" stroke="#d9c08a" stroke-width="9" stroke-linecap="round"/>
    <circle cx="310" cy="156" r="12" fill="#b08d4f"/>
    <rect x="118" y="168" width="384" height="16" fill="#243354" stroke="#b08d4f" stroke-width="3"/>
  </svg>
  <h1>ARA 999 · Central Suprema de Inteligência</h1>
  <p class="slogan">A cúpula que fecha a família 9xx: 99 luzes, de 900 a 998, todas na sua máquina.</p>
  <p class="legenda" id="legenda"></p>
</header>
<div class="controles">
  <label>Buscar no catálogo
    <input id="busca" type="search" placeholder="clima, robô, 975, cofre…">
  </label>
  <label>Linguagem
    <select id="linguagem">
      <option value="">todas</option><option>Go</option><option>TypeScript</option>
      <option>Python</option><option>Rust</option>
    </select>
  </label>
  <label>Categoria
    <select id="categoria"><option value="">todas</option></select>
  </label>
  <button class="acao" id="procurar">Acender as luzes</button>
</div>
<p id="placar">carregando o painel…</p>
<main>
  <section id="painel" aria-label="Painel sinóptico com as 99 luzes de 900 a 998"></section>
  <aside id="ficha" aria-live="polite"></aside>
</main>
<footer>Hub final da família ARA 9xx — Inteligência &amp; Pesquisa · cada agente roda só em
127.0.0.1:NNN0, sem nuvem, sem conta, sem telemetria · a primeira central (929) segue no catálogo.</footer>
<script>
"use strict";
const cores = { Go: "#2a9d8f", TypeScript: "#4a7fb5", Python: "#d9a441", Rust: "#c65d3b" };
let catalogo = [];
const painel = document.getElementById("painel");
const ficha = document.getElementById("ficha");
const placar = document.getElementById("placar");

function mostrarFicha(ag) {
  document.querySelectorAll(".luz").forEach(b =>
    b.classList.toggle("escolhida", Number(b.dataset.numero) === ag.numero));
  ficha.innerHTML =
    "<h2>" + ag.numero + " · " + ag.nome + "</h2>" +
    "<p><em>" + ag.funcao + "</em></p>" +
    "<p>Categoria: <strong>" + ag.categoria + "</strong><br>" +
    "Objeto da página: " + ag.objeto + "<br>" +
    "Linguagem: <strong>" + ag.linguagem + "</strong> (só biblioteca padrão)</p>" +
    "<p>Endereço local: <code>" + ag.endereco + "</code><br>" +
    "Repo: <code>" + ag.repo + "</code><br>" +
    "Subir: <code>" + ag.comando + "</code></p>" +
    "<span class='carimbo'>LUZ " + ag.numero + " DO PAINEL SUPREMO</span>";
}

async function procurar() {
  const corpo = {
    busca: document.getElementById("busca").value,
    linguagem: document.getElementById("linguagem").value,
    categoria: document.getElementById("categoria").value
  };
  const resposta = await fetch("/api/busca", {
    method: "POST",
    headers: { "Content-Type": "application/json" },
    body: JSON.stringify(corpo)
  });
  const dados = await resposta.json();
  const acesas = new Set(dados.agentes.map(a => a.numero));
  document.querySelectorAll(".luz").forEach(b =>
    b.classList.toggle("apagada", !acesas.has(Number(b.dataset.numero))));
  placar.textContent = dados.total + " de 99 luzes acesas" +
    (dados.total ? ": " + dados.agentes.map(a => a.numero).join(", ") : " — nenhuma casou, afrouxe a busca");
  if (dados.agentes.length) mostrarFicha(dados.agentes[0]);
}

async function iniciar() {
  const dados = await (await fetch("/api/catalogo")).json();
  catalogo = dados.catalogo;
  document.getElementById("legenda").innerHTML = Object.entries(dados.por_linguagem)
    .map(([nome, n]) => "<span><span class='ponto' style='background:" + cores[nome] +
      "'></span>" + nome + " · " + n + "</span>").join("");
  const sel = document.getElementById("categoria");
  dados.categorias.forEach(c => {
    const op = document.createElement("option");
    op.value = c.nome;
    op.textContent = c.nome + " (" + c.primeiro + "–" + c.ultimo + ")";
    sel.appendChild(op);
  });
  catalogo.forEach(ag => {
    const b = document.createElement("button");
    b.className = "luz";
    b.dataset.numero = ag.numero;
    b.style.background = cores[ag.linguagem];
    b.textContent = ag.numero;
    b.title = ag.numero + " · " + ag.nome + " — " + ag.funcao;
    b.addEventListener("click", () => mostrarFicha(ag));
    painel.appendChild(b);
  });
  placar.textContent = "99 de 99 luzes acesas — clique numa luz para ver a ficha";
  mostrarFicha(catalogo[catalogo.length - 1]);
}
document.getElementById("procurar").addEventListener("click", procurar);
document.getElementById("busca").addEventListener("keydown", e => {
  if (e.key === "Enter") procurar();
});
iniciar();
</script>
</body>
</html>
"##;
