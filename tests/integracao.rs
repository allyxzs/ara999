//! Testes de integração do ARA 999: catálogo completo 900–998,
//! busca/filtros, demo e gráfico determinísticos e a API local
//! (health/demo/catálogo/ficha/busca/página), sem socket.

use ara999::catalogo::{categorias, linguagem, por_numero, CATALOGO};
use ara999::grafico::grafico_svg;
use ara999::json::{campo_string, catalogo_json, demo_json};
use ara999::nucleo::{ficha, filtrar, normalizar, por_linguagem, relatorio_demo, Filtro};
use ara999::web::{pagina, rotear, PORTA_PADRAO};

fn numeros(filtro: &Filtro) -> Vec<u16> {
    filtrar(filtro).iter().map(|a| a.numero).collect()
}

#[test]
fn catalogo_tem_99_agentes_de_900_a_998_sem_buraco() {
    assert_eq!(CATALOGO.len(), 99);
    for (i, ag) in CATALOGO.iter().enumerate() {
        assert_eq!(ag.numero, 900 + i as u16);
        assert!(!ag.nome.is_empty() && !ag.funcao.is_empty());
        assert!(!ag.categoria.is_empty() && !ag.objeto.is_empty());
    }
    assert_eq!(CATALOGO.first().unwrap().nome, "Orquestrador Multiagente");
    assert_eq!(CATALOGO.last().unwrap().nome, "Internet Interplanetária");
}

#[test]
fn primeira_central_e_hub_anterior_estao_no_catalogo() {
    let hub = por_numero(929).expect("929 no catálogo");
    assert_eq!(hub.nome, "Central de Inteligência");
    assert_eq!(hub.porta(), 9290);
    assert!(por_numero(999).is_none(), "o 999 é esta Central, não luz");
    assert!(por_numero(899).is_none());
}

#[test]
fn linguagem_segue_a_rotacao_da_familia() {
    assert_eq!(linguagem(900), "Go");
    assert_eq!(linguagem(901), "TypeScript");
    assert_eq!(linguagem(902), "Python");
    assert_eq!(linguagem(903), "Rust");
    assert_eq!(linguagem(929), "TypeScript");
    assert_eq!(linguagem(999), "Rust");
    assert_eq!(
        por_linguagem(),
        vec![
            ("Go", 25),
            ("TypeScript", 25),
            ("Python", 25),
            ("Rust", 24)
        ]
    );
}

#[test]
fn porta_repo_e_comando_de_cada_agente() {
    for ag in CATALOGO {
        assert_eq!(ag.porta(), ag.numero * 10);
        assert_eq!(ag.repo(), format!("allyxzs/ara{}", ag.numero));
        assert_eq!(ag.comando(), format!("./bin/ara{} serve", ag.numero));
        assert_eq!(
            ag.endereco(),
            format!("http://127.0.0.1:{}/", ag.numero * 10)
        );
    }
}

#[test]
fn doze_categorias_cobrem_as_99_luzes() {
    let cats = categorias();
    assert_eq!(cats.len(), 12);
    assert_eq!(cats.iter().map(|c| c.1).sum::<usize>(), 99);
    assert_eq!(cats[0], ("Fundamentos da inteligência", 12, 900, 911));
    assert_eq!(cats[11], ("Fronteiras", 6, 993, 998));
    // Faixas contíguas, sem buraco nem sobreposição.
    for par in cats.windows(2) {
        assert_eq!(par[0].3 + 1, par[1].2);
    }
}

#[test]
fn busca_sem_acento_nem_caixa() {
    assert_eq!(normalizar("Simulação ÇÃ"), "simulacao ca");
    let com_acento = numeros(&Filtro {
        busca: "robótica".into(),
        ..Default::default()
    });
    let sem_acento = numeros(&Filtro {
        busca: "ROBOTICA".into(),
        ..Default::default()
    });
    assert_eq!(com_acento, sem_acento);
    assert!(com_acento.contains(&906));
}

#[test]
fn busca_clima_acende_nove_luzes() {
    assert_eq!(
        numeros(&Filtro {
            busca: "clima".into(),
            ..Default::default()
        }),
        vec![917, 977, 978, 979, 980, 981, 982, 983, 984]
    );
}

#[test]
fn filtros_por_linguagem_e_categoria_combinam() {
    let rust = numeros(&Filtro {
        linguagem: "rust".into(),
        ..Default::default()
    });
    assert_eq!(rust.len(), 24);
    assert_eq!(rust.first(), Some(&903));
    assert_eq!(rust.last(), Some(&995));
    assert_eq!(
        numeros(&Filtro {
            categoria: "Agentes em sociedade".into(),
            ..Default::default()
        }),
        (930..=939).collect::<Vec<u16>>()
    );
    // Busca + linguagem ao mesmo tempo.
    assert_eq!(
        numeros(&Filtro {
            busca: "clima".into(),
            linguagem: "Rust".into(),
            ..Default::default()
        }),
        vec![979, 983]
    );
    assert!(numeros(&Filtro {
        busca: "xilofone marciano".into(),
        ..Default::default()
    })
    .is_empty());
}

#[test]
fn ficha_traz_funcao_porta_repo_e_comando() {
    let texto = ficha(por_numero(975).unwrap());
    assert!(texto.contains("ARA 975 · Exoplanetas"));
    assert!(texto.contains("http://127.0.0.1:9750/"));
    assert!(texto.contains("allyxzs/ara975"));
    assert!(texto.contains("./bin/ara975 serve"));
}

#[test]
fn demo_e_deterministica_e_varre_o_catalogo() {
    let a = relatorio_demo();
    assert_eq!(a, relatorio_demo());
    assert!(a.contains("99 agentes catalogados (900–998)"));
    assert!(a.contains("Go 25 · TypeScript 25 · Python 25 · Rust 24"));
    assert!(a.contains("900  Orquestrador Multiagente"));
    assert!(a.contains("998  Internet Interplanetária"));
    assert!(a.contains("Busca de exemplo \"clima\": 917, 977"));
    // Uma linha por agente no catálogo impresso.
    assert_eq!(a.matches("127.0.0.1:").count(), 99 + 2);
}

#[test]
fn grafico_tem_as_99_luzes_e_e_deterministico() {
    let svg = grafico_svg();
    assert_eq!(svg, grafico_svg());
    assert!(svg.starts_with("<svg "));
    for ag in CATALOGO {
        assert!(svg.contains(&format!(">{}</text>", ag.numero)), "luz {}", ag.numero);
    }
    assert!(svg.contains("Central Suprema de Inteligência"));
    assert!(svg.contains("Go · 25") && svg.contains("Rust · 24"));
}

#[test]
fn json_do_catalogo_e_da_demo() {
    let cat = catalogo_json();
    assert!(cat.contains("\"total\":99"));
    assert!(cat.contains("\"primeiro\":900,\"ultimo\":998"));
    assert!(cat.contains("\"numero\":998"));
    assert!(cat.contains("\"repo\":\"allyxzs/ara975\""));
    let demo = demo_json();
    assert!(demo.contains("\"busca_clima\":[917,977,978,979,980,981,982,983,984]"));
    assert!(demo.contains("\"categorias\":12"));
}

#[test]
fn campo_string_le_consulta_e_post() {
    let texto = "{\"busca\": \"clima\", \"linguagem\": \"Rust\"}";
    assert_eq!(campo_string(texto, "busca").as_deref(), Some("clima"));
    assert_eq!(campo_string(texto, "linguagem").as_deref(), Some("Rust"));
    assert_eq!(campo_string(texto, "categoria"), None);
}

#[test]
fn api_health_demo_catalogo_e_ficha() {
    assert_eq!(PORTA_PADRAO, 9990);
    let (status, _, corpo) = rotear("GET", "/api/health", "");
    assert_eq!(status, "200 OK");
    assert!(corpo.contains("\"ok\":true"));
    assert!(corpo.contains("\"agente\":\"ara999\""));
    assert!(corpo.contains("\"porta\":9990"));

    let (status, _, corpo) = rotear("GET", "/api/demo", "");
    assert_eq!(status, "200 OK");
    assert!(corpo.contains("\"total\":99"));

    let (status, _, corpo) = rotear("GET", "/api/catalogo", "");
    assert_eq!(status, "200 OK");
    assert!(corpo.contains("\"numero\":900") && corpo.contains("\"numero\":998"));

    let (status, _, corpo) = rotear("GET", "/api/ficha?numero=975", "");
    assert_eq!(status, "200 OK");
    assert!(corpo.contains("Exoplanetas"));
    let (status, _, _) = rotear("GET", "/api/ficha?numero=999", "");
    assert_eq!(status, "404 Not Found");
    let (status, _, _) = rotear("GET", "/api/ficha", "");
    assert_eq!(status, "404 Not Found");
}

#[test]
fn api_busca_post_e_erros() {
    let (status, _, corpo) = rotear("POST", "/api/busca", "{\"busca\":\"clima\"}");
    assert_eq!(status, "200 OK");
    assert!(corpo.contains("\"total\":9"));
    assert!(corpo.contains("\"numero\":917"));

    let (status, _, corpo) = rotear(
        "POST",
        "/api/busca",
        "{\"linguagem\":\"Python\",\"categoria\":\"Fronteiras\"}",
    );
    assert_eq!(status, "200 OK");
    assert!(corpo.contains("\"numero\":994") && corpo.contains("\"numero\":998"));

    let (status, _, _) = rotear("GET", "/api/busca", "");
    assert_eq!(status, "405 Method Not Allowed");
    let (status, _, _) = rotear("GET", "/api/inexistente", "");
    assert_eq!(status, "404 Not Found");
    let (status, _, _) = rotear("POST", "/api/health", "");
    assert_eq!(status, "405 Method Not Allowed");
}

#[test]
fn pagina_da_cupula_e_offline_e_tem_o_painel() {
    let html = pagina();
    assert!(html.contains("Central Suprema de Inteligência"));
    assert!(html.contains("99 luzes"));
    assert!(html.contains("/api/catalogo") && html.contains("/api/busca"));
    assert!(!html.contains("http://") && !html.contains("https://"));
    assert!(!html.contains("cdn"));
    let (status, tipo, _) = rotear("GET", "/", "");
    assert_eq!(status, "200 OK");
    assert!(tipo.starts_with("text/html"));
}
