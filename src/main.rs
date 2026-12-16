//! CLI do ARA 999 · Central Suprema de Inteligência: demo, catalogo,
//! busca, consultar (arquivo JSON), ficha, categorias, grafico,
//! serve, --version/--help.

use std::process::ExitCode;

use ara999::catalogo::{categorias, por_numero};
use ara999::grafico::grafico_svg;
use ara999::json::campo_string;
use ara999::nucleo::{ficha, filtrar, linha, relatorio_demo, Filtro};
use ara999::web::{servir, PORTA_PADRAO};

const VERSAO: &str = "ara999 1.0.0";

const AJUDA: &str = "\
ARA 999 · Central Suprema de Inteligência — a cúpula que fecha a família 9xx
Catálogo completo dos 99 agentes de 900 a 998, com categorias, busca,
portas locais NNN0, repos e comandos. Hub final, 100% local e offline.

Uso:
  ara999 demo                          varre o catálogo inteiro (determinístico)
  ara999 catalogo [termos...]          lista os agentes (filtro opcional)
  ara999 busca <termos...>             busca por texto, sem acento nem caixa
  ara999 consultar <arquivo.json>      consulta por arquivo JSON
                                       (ex.: exemplo/consulta.json)
  ara999 ficha <numero>                ficha completa de um agente (900–998)
  ara999 categorias                    as 12 faixas temáticas do catálogo
  ara999 grafico [saida.svg]           painel sinóptico das 99 luzes em SVG
                                       (padrão: assets/grafico.svg)
  ara999 serve [porta]                 cúpula e painel em http://127.0.0.1:9990/
  ara999 --version                     versão
  ara999 --help                        esta ajuda

Opções (catalogo, busca, consultar):
  --linguagem NOME    só Go, TypeScript, Python ou Rust
  --categoria NOME    só uma categoria (veja ara999 categorias)

Formato do arquivo de consulta (campos opcionais):
  {\"busca\": \"clima\", \"linguagem\": \"\", \"categoria\": \"\"}

Exemplos:
  ara999 busca clima
  ara999 catalogo --linguagem Rust
  ara999 consultar exemplo/consulta.json
  ara999 ficha 975

Nada sai da sua máquina: o servidor escuta só em 127.0.0.1 e não há rede,
contas nem telemetria. Sem crates externas — só a stdlib do Rust.";

fn erro(msg: &str) -> ExitCode {
    eprintln!("erro: {}", msg);
    ExitCode::from(2)
}

/// Separa termos livres de `--linguagem X` e `--categoria Y`.
fn analisar_args(args: &[String]) -> Result<(Vec<String>, Filtro), String> {
    let mut termos: Vec<String> = Vec::new();
    let mut filtro = Filtro::default();
    let mut i = 0;
    while i < args.len() {
        match args[i].as_str() {
            "--linguagem" => {
                i += 1;
                filtro.linguagem = args
                    .get(i)
                    .ok_or("--linguagem precisa de um nome")?
                    .clone();
            }
            "--categoria" => {
                i += 1;
                filtro.categoria = args
                    .get(i)
                    .ok_or("--categoria precisa de um nome")?
                    .clone();
            }
            outro => termos.push(outro.to_string()),
        }
        i += 1;
    }
    Ok((termos, filtro))
}

/// Imprime os agentes que casam com o filtro; erro se nenhum casar.
fn imprimir_filtro(filtro: &Filtro, rotulo: &str) -> ExitCode {
    let achados = filtrar(filtro);
    if achados.is_empty() {
        return erro(&format!(
            "nenhuma luz acendeu para {} — afrouxe a busca (ara999 categorias lista as faixas)",
            rotulo
        ));
    }
    println!("{} — {} de 99 luzes acesas:", rotulo, achados.len());
    for ag in &achados {
        println!("{}", linha(ag));
    }
    ExitCode::SUCCESS
}

fn main() -> ExitCode {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let comando = args.first().map(|s| s.as_str()).unwrap_or("--help");
    let resto = if args.is_empty() { &[][..] } else { &args[1..] };

    match comando {
        "--help" | "-h" | "help" => {
            println!("{}", AJUDA);
            ExitCode::SUCCESS
        }
        "--version" | "-V" | "version" => {
            println!("{}", VERSAO);
            ExitCode::SUCCESS
        }
        "demo" => {
            print!("{}", relatorio_demo());
            ExitCode::SUCCESS
        }
        "serve" => {
            let porta = match resto.first() {
                None => PORTA_PADRAO,
                Some(v) => match v.parse::<u16>() {
                    Ok(p) => p,
                    Err(_) => return erro(&format!("porta inválida: '{}'", v)),
                },
            };
            match servir(porta) {
                Ok(()) => ExitCode::SUCCESS,
                Err(e) => erro(&format!("não consegui subir o servidor: {}", e)),
            }
        }
        "catalogo" | "busca" => {
            let (termos, mut filtro) = match analisar_args(resto) {
                Ok(v) => v,
                Err(e) => return erro(&e),
            };
            if comando == "busca" && termos.is_empty() {
                return erro("uso: ara999 busca <termos...> (ex.: ara999 busca clima)");
            }
            filtro.busca = termos.join(" ");
            let rotulo = if filtro.busca.is_empty() {
                "catálogo da família 9xx".to_string()
            } else {
                format!("busca \"{}\"", filtro.busca)
            };
            imprimir_filtro(&filtro, &rotulo)
        }
        "consultar" => {
            let caminho = match resto.first() {
                Some(c) => c.clone(),
                None => return erro("uso: ara999 consultar <arquivo.json>"),
            };
            let texto = match std::fs::read_to_string(&caminho) {
                Ok(t) => t,
                Err(e) => return erro(&format!("não consegui ler '{}': {}", caminho, e)),
            };
            let filtro = Filtro {
                busca: campo_string(&texto, "busca").unwrap_or_default(),
                linguagem: campo_string(&texto, "linguagem").unwrap_or_default(),
                categoria: campo_string(&texto, "categoria").unwrap_or_default(),
            };
            imprimir_filtro(&filtro, &format!("consulta de {}", caminho))
        }
        "ficha" => {
            let numero = resto.first().and_then(|v| v.parse::<u16>().ok());
            match numero.and_then(por_numero) {
                Some(ag) => {
                    print!("{}", ficha(ag));
                    ExitCode::SUCCESS
                }
                None => erro("uso: ara999 ficha <numero entre 900 e 998> (o 999 é esta Central)"),
            }
        }
        "categorias" => {
            println!("Categorias do catálogo supremo (12 faixas, 99 agentes):");
            for (nome, qtd, primeiro, ultimo) in categorias() {
                println!("  {:<38} {:>2} agentes ({}–{})", nome, qtd, primeiro, ultimo);
            }
            ExitCode::SUCCESS
        }
        "grafico" => {
            let saida = resto
                .first()
                .cloned()
                .unwrap_or_else(|| "assets/grafico.svg".to_string());
            match std::fs::write(&saida, grafico_svg()) {
                Ok(()) => {
                    println!("painel sinóptico gravado em {}", saida);
                    ExitCode::SUCCESS
                }
                Err(e) => erro(&format!("não consegui gravar '{}': {}", saida, e)),
            }
        }
        outro => erro(&format!(
            "comando desconhecido: '{}' (tente ara999 --help)",
            outro
        )),
    }
}
