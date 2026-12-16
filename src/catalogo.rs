//! Catálogo completo da família ARA 9xx — Inteligência & Pesquisa:
//! os 99 agentes de 900 a 998 que esta Central Suprema conecta.
//! Nomes de 900–968 lidos dos READMEs locais de cada agente; os de
//! 969–998 vêm das atribuições da Edith. Linguagem segue a rotação
//! da família (NNN % 4: 0=Go, 1=TypeScript, 2=Python, 3=Rust) e a
//! porta local de cada agente é NNN0 em 127.0.0.1.

/// Um agente da família no catálogo da Central Suprema.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Agente {
    pub numero: u16,
    pub nome: &'static str,
    pub funcao: &'static str,
    pub categoria: &'static str,
    /// A UI-objeto de cada agente (o objeto físico da sua página).
    pub objeto: &'static str,
}

const fn a(
    numero: u16,
    nome: &'static str,
    funcao: &'static str,
    categoria: &'static str,
    objeto: &'static str,
) -> Agente {
    Agente { numero, nome, funcao, categoria, objeto }
}

/// Os 99 agentes catalogados, de 900 a 998, em ordem numérica.
pub const CATALOGO: &[Agente] = &[
    a(900, "Orquestrador Multiagente", "equipes de agentes trabalhando juntas", "Fundamentos da inteligência", "central de despacho ferroviário"),
    a(901, "Pesquisa Profunda", "investigação longa com fontes e evidências", "Fundamentos da inteligência", "dossiê de investigador com barbante"),
    a(902, "Previsão & Cenários", "futuros prováveis, sinais fracos e apostas", "Fundamentos da inteligência", "barômetro de latão"),
    a(903, "Grafos de Conhecimento", "entidades, relações e perguntas complexas", "Fundamentos da inteligência", "carta celeste de constelações"),
    a(904, "Gêmeo Digital", "réplicas vivas de sistemas, casas e cidades", "Fundamentos da inteligência", "maquete de casa em corte"),
    a(905, "Simulação Social", "sociedades simuladas para testar ideias", "Fundamentos da inteligência", "praça de cidadezinha vista de cima"),
    a(906, "Robótica", "percepção, planejamento e controle de robôs", "Fundamentos da inteligência", "bancada com braço robótico"),
    a(907, "Visão Computacional", "máquinas que enxergam e entendem cenas", "Fundamentos da inteligência", "câmera de fole antiga"),
    a(908, "Semântica", "significado, contexto e linguagem profunda", "Fundamentos da inteligência", "fichário de biblioteca"),
    a(909, "Raciocínio", "lógica, prova e resolução de problemas difíceis", "Fundamentos da inteligência", "lousa de demonstração com giz"),
    a(910, "Memória Longa", "memória persistente e seletiva para agentes", "Fundamentos da inteligência", "arquivo de gavetas de madeira"),
    a(911, "Aprendizado Contínuo", "agentes que melhoram com a experiência", "Fundamentos da inteligência", "escada de treino de academia antiga"),
    a(912, "Ética & Alinhamento", "valores, limites e decisões responsáveis", "Confiança, ciência e vida", "balança de tribunal"),
    a(913, "Segurança de IA", "defesa contra abusos, injeções e vazamentos", "Confiança, ciência e vida", "porta blindada de cofre"),
    a(914, "Interpretabilidade", "por que o modelo decidiu o que decidiu", "Confiança, ciência e vida", "microscópio de latão"),
    a(915, "Ciência Aberta", "papers, dados e reprodutibilidade para todos", "Confiança, ciência e vida", "estante de biblioteca pública"),
    a(916, "Descoberta Científica", "hipóteses, experimentos e análise assistida", "Confiança, ciência e vida", "bancada de laboratório com frascos"),
    a(917, "Clima & Planeta", "dados climáticos, riscos e adaptação", "Confiança, ciência e vida", "globo terrestre de mesa"),
    a(918, "Espaço", "astronomia, missões e o céu em tempo real", "Confiança, ciência e vida", "observatório com cúpula e telescópio"),
    a(919, "Biologia Computacional", "genomas, proteínas e vida em dados", "Confiança, ciência e vida", "fita de sequenciamento"),
    a(920, "Economia & Mercados", "sinais, ciclos e leitura de mercados", "Sociedade, corpo e a primeira central", "pregão antigo com fita ticker"),
    a(921, "Cidades Inteligentes", "mobilidade, serviços e vida urbana em dados", "Sociedade, corpo e a primeira central", "planta de cidade em mesa de urbanismo"),
    a(922, "Energia", "geração, rede e transição energética inteligente", "Sociedade, corpo e a primeira central", "usina em corte com turbinas"),
    a(923, "Transporte Autônomo", "veículos que percebem, decidem e dirigem", "Sociedade, corpo e a primeira central", "pista de testes vista de cima"),
    a(924, "Saúde de Precisão", "pesquisa médica personalizada e evidências", "Sociedade, corpo e a primeira central", "bancada de laboratório clínico"),
    a(925, "Educação do Futuro", "tutores, currículos vivos e novas escolas", "Sociedade, corpo e a primeira central", "sala de aula com trilha de pegadas"),
    a(926, "Interfaces Neurais", "cérebro e máquina conversando", "Sociedade, corpo e a primeira central", "capacete de eletrodos com osciloscópio"),
    a(927, "Computação Quântica", "algoritmos e simuladores do mundo quântico", "Sociedade, corpo e a primeira central", "esfera de Bloch de latão"),
    a(928, "Vida Artificial", "evolução, emergência e criaturas digitais", "Sociedade, corpo e a primeira central", "terrário de vidro com criaturinhas"),
    a(929, "Central de Inteligência", "hub da primeira leva, catálogo 900–928", "Sociedade, corpo e a primeira central", "cúpula de observatório sobre o painel sinóptico"),
    a(930, "Autonomia Controlada", "agentes autônomos com limites, supervisão e freio", "Agentes em sociedade", "cabine de locomotiva com alavanca de freio"),
    a(931, "Planejamento de Longo Prazo", "planos de meses e anos que se adaptam ao caminho", "Agentes em sociedade", "mapa de trilha de montanha com acampamentos-base"),
    a(932, "Teoria da Mente", "agentes que modelam crenças e intenções alheias", "Agentes em sociedade", "teatro de fantoches com balões de pensamento"),
    a(933, "Negociação entre Agentes", "acordos negociados por agentes em nome de pessoas", "Agentes em sociedade", "mesa de feira antiga com balança de pratos"),
    a(934, "Leilões de Agentes", "tarefas disputadas e alocadas por leilão inteligente", "Agentes em sociedade", "salão de leilão com martelo e placas numeradas"),
    a(935, "Mercados de Agentes", "serviços de agentes comprados e vendidos com confiança", "Agentes em sociedade", "pregão antigo com quadro de cotações e sineta"),
    a(936, "Reputação de Agentes", "histórico e confiança mensuráveis entre agentes", "Agentes em sociedade", "caderneta de fiado de mercearia com carimbos"),
    a(937, "Identidade de Agentes", "quem é cada agente, provado e verificável", "Agentes em sociedade", "cartório com livro de registro e carimbos"),
    a(938, "Governança de Agentes", "regras, papéis e responsabilidade em ecossistemas de agentes", "Agentes em sociedade", "sala de conselho com mesa oval e ata"),
    a(939, "Auditoria de Agentes", "decisões de agentes revisadas e explicadas", "Agentes em sociedade", "sala de arquivo com caixas de processo e lupa"),
    a(940, "Benchmarks de IA", "modelos comparados com testes honestos e abertos", "Avaliação, defesa e privacidade", "pista de atletismo com raias e pódio"),
    a(941, "Avaliação Contínua de Modelos", "qualidade do modelo vigiada depois do lançamento", "Avaliação, defesa e privacidade", "sala de monitoramento com sinais vitais"),
    a(942, "Red Teaming de IA", "ataques simulados para fortalecer o modelo (defensivo)", "Avaliação, defesa e privacidade", "campo de treinamento com bonecos de palha e escudos"),
    a(943, "Jailbreak Lab", "tentativas de fuga estudadas e bloqueadas (defensivo)", "Avaliação, defesa e privacidade", "cofre de banco com grades e sensores"),
    a(944, "Detecção de Deepfakes", "mídia sintética identificada com evidências", "Avaliação, defesa e privacidade", "laboratório forense com mesa de luz"),
    a(945, "Proveniência de Conteúdo", "origem e edição de qualquer mídia rastreáveis", "Avaliação, defesa e privacidade", "corrente de elos dourados entre molduras"),
    a(946, "Marca d'Água de IA", "conteúdo gerado marcado de forma invisível e robusta", "Avaliação, defesa e privacidade", "papel-moeda sob luz UV"),
    a(947, "Privacidade Diferencial", "aprender com dados sem expor ninguém", "Avaliação, defesa e privacidade", "véu de renda sobre uma multidão"),
    a(948, "Aprendizado Federado", "modelos treinados sem centralizar dados pessoais", "Avaliação, defesa e privacidade", "colmeia com abelhas levando só os pesos"),
    a(949, "Computação Confidencial", "código e dados protegidos até durante o uso", "Avaliação, defesa e privacidade", "cofre de vidro fosco dentro de uma sala"),
    a(950, "Modelos Pequenos", "IA capaz rodando no seu bolso, sem nuvem", "Modelos e hardware", "mochila de bolso com etiquetas de peso"),
    a(951, "Destilação de Modelos", "modelos grandes ensinando modelos leves", "Modelos e hardware", "alambique de cobre destilando gota a gota"),
    a(952, "Quantização de Modelos", "modelos comprimidos sem perder a inteligência", "Modelos e hardware", "prensa de queijo apertando a forma"),
    a(953, "Inferência Eficiente", "respostas rápidas gastando pouca energia", "Modelos e hardware", "relógio de bolso com medidor de bateria"),
    a(954, "Hardware de IA", "chips e aceleradores desenhados para modelos", "Modelos e hardware", "placa de circuito vista de cima"),
    a(955, "Chips Neuromórficos", "processadores que imitam o cérebro e gastam quase nada", "Modelos e hardware", "rede de sinapses luminosas"),
    a(956, "Robôs Humanoides", "robôs com corpo humanoide aprendendo tarefas reais", "Robótica e corpo", "marionete humanoide de madeira com fios"),
    a(957, "Drones Inteligentes", "voo autônomo, mapeamento e entrega aérea", "Robótica e corpo", "vista aérea de bairro com quadricóptero"),
    a(958, "Enxames Robóticos", "muitos robôs simples resolvendo juntos o complexo", "Robótica e corpo", "formigueiro visto em corte"),
    a(959, "Cirurgia Robótica", "pesquisa em precisão cirúrgica assistida por robôs", "Robótica e corpo", "braço robótico sobre manequim de treino"),
    a(960, "Próteses Inteligentes", "membros artificiais que aprendem com o corpo", "Robótica e corpo", "bancada de protético com mão mecânica"),
    a(961, "Exoesqueletos", "força e mobilidade ampliadas com segurança", "Robótica e corpo", "armadura articulada em manequim de oficina"),
    a(962, "Longevidade", "ciência do envelhecimento e vida longa saudável", "Mente, vida e planeta", "árvore centenária com anéis de crescimento"),
    a(963, "Neurociência Computacional", "cérebro modelado, simulado e compreendido", "Mente, vida e planeta", "lâmina de microscópio com neurônios corados"),
    a(964, "Consciência & Cognição", "o que é perceber, pensar e ser consciente", "Mente, vida e planeta", "farol aceso dentro de uma cabeça em silhueta"),
    a(965, "Linguagem Animal", "comunicação de outras espécies decodificada", "Mente, vida e planeta", "clareira com pássaros e balões de som"),
    a(966, "Bioacústica", "sons da natureza monitorados e interpretados", "Mente, vida e planeta", "gravador de campo com microfone parabólico"),
    a(967, "Ecossistemas em Dados", "florestas, rios e espécies em tempo real", "Mente, vida e planeta", "diorama de bacia hidrográfica em caixa de vidro"),
    a(968, "Oceanos Inteligentes", "mares monitorados por sensores e satélites", "Mente, vida e planeta", "carta náutica com boias amarelas"),
    a(969, "Florestas em Tempo Real", "desmatamento e saúde da mata vigiados do espaço", "Planeta, matéria e cosmos", "visor de satélite com grade de varredura"),
    a(970, "Agricultura de Precisão", "pesquisa para produzir mais com menos impacto", "Planeta, matéria e cosmos", "talhão aéreo com pivô central de irrigação"),
    a(971, "Materiais por IA", "novos materiais descobertos por simulação e IA", "Planeta, matéria e cosmos", "tabela periódica em azulejos de laboratório"),
    a(972, "Química Generativa", "moléculas desenhadas para remédios e materiais", "Planeta, matéria e cosmos", "kit de modelos moleculares de esferas e varetas"),
    a(973, "Física Computacional", "universo simulado em equações e código", "Planeta, matéria e cosmos", "quadro-negro de física com órbitas a giz"),
    a(974, "Matemática Assistida", "provas formais verificadas por máquina", "Planeta, matéria e cosmos", "pergaminho de prova com selo de verificação"),
    a(975, "Exoplanetas", "mundos distantes detectados e caracterizados", "Planeta, matéria e cosmos", "telescópio apontado para céu estrelado com curva de luz"),
    a(976, "Defesa Planetária", "asteroides vigiados e desvios planejados", "Planeta, matéria e cosmos", "sala de rastreamento com radar circular"),
    a(977, "Colonização Espacial", "habitats, recursos e vida fora da Terra", "Energia, clima e futuro", "cúpula de habitat marciano em corte"),
    a(978, "Fusão Nuclear", "energia das estrelas dominada em laboratório", "Energia, clima e futuro", "anel de tokamak com plasma luminoso"),
    a(979, "Baterias do Futuro", "armazenamento de energia mais denso e limpo", "Energia, clima e futuro", "prateleira de células de bateria"),
    a(980, "Hidrogênio Verde", "produção, transporte e uso do hidrogênio limpo", "Energia, clima e futuro", "planta de eletrólise com tanques esféricos"),
    a(981, "Captura de Carbono", "CO2 removido do ar e guardado com segurança", "Energia, clima e futuro", "ventiladores gigantes de captura direta"),
    a(982, "Geoengenharia Responsável", "intervenções climáticas estudadas com cautela e ética", "Energia, clima e futuro", "guarda-sol planetário com placas de cautela"),
    a(983, "Previsão de Desastres", "enchentes, incêndios e terremotos antecipados", "Energia, clima e futuro", "torre de vigia com sirene e mapa de risco"),
    a(984, "Infraestrutura Adaptativa", "pontes, redes e cidades que se adaptam ao clima", "Energia, clima e futuro", "ponte levadiça sobre rio cheio com sensores"),
    a(985, "Democracia Digital", "participação cidadã ampliada com tecnologia confiável", "Sociedade, cultura e futuros", "praça pública com urna transparente"),
    a(986, "Políticas Públicas em Dados", "decisões de governo baseadas em evidências", "Sociedade, cultura e futuros", "mesa de gabinete com gráficos impressos"),
    a(987, "Justiça Algorítmica", "algoritmos justos, auditáveis e contestáveis", "Sociedade, cultura e futuros", "balança da justiça com pesos de dados"),
    a(988, "Arqueologia Digital", "passado reconstruído com escaneamento e IA", "Sociedade, cultura e futuros", "escavação em grade com fragmentos numerados"),
    a(989, "Línguas em Extinção", "idiomas raros documentados e revitalizados", "Sociedade, cultura e futuros", "gravador antigo com fitas e fichas de palavras"),
    a(990, "Tradução Universal", "qualquer língua para qualquer língua, com nuance", "Sociedade, cultura e futuros", "torre de Babel em miniatura com balões"),
    a(991, "História Contrafactual", "e se tivesse sido diferente? cenários rigorosos", "Sociedade, cultura e futuros", "encruzilhada antiga com placas para futuros alternativos"),
    a(992, "Futurologia", "tendências, sinais e futuros de longo prazo", "Sociedade, cultura e futuros", "observatório com luneta e cartas de cenários"),
    a(993, "Pós-humanismo", "humanidade ampliada: ética, corpo e mente", "Fronteiras", "vitruviano redesenhado com circuitos e próteses"),
    a(994, "Mentes Digitais", "cognição em substratos não biológicos, em debate", "Fronteiras", "cérebro de vidro com circuitos em redoma de museu"),
    a(995, "Simulação de Universos", "mundos inteiros simulados em detalhe crescente", "Fronteiras", "esfera armilar antiga com órbitas e estrelas"),
    a(996, "Computação Biológica", "células programadas computando e produzindo", "Fronteiras", "placa de Petri gigante com colônias-circuito"),
    a(997, "DNA Storage", "arquivos guardados em moléculas por milênios", "Fronteiras", "tubo de ensaio com hélice de DNA"),
    a(998, "Internet Interplanetária", "comunicação com atraso de minutos entre planetas", "Fronteiras", "estação com antena parabólica apontada a Marte"),
];

/// Linguagem de um número da família, pela rotação consolidada.
pub fn linguagem(numero: u16) -> &'static str {
    match numero % 4 {
        0 => "Go",
        1 => "TypeScript",
        2 => "Python",
        _ => "Rust",
    }
}

impl Agente {
    pub fn linguagem(&self) -> &'static str {
        linguagem(self.numero)
    }
    /// Porta local do agente: NNN0 (900 → 9000, 998 → 9980).
    pub fn porta(&self) -> u16 {
        self.numero * 10
    }
    pub fn repo(&self) -> String {
        format!("allyxzs/ara{}", self.numero)
    }
    /// Comando para subir o agente na própria máquina.
    pub fn comando(&self) -> String {
        format!("./bin/ara{} serve", self.numero)
    }
    pub fn endereco(&self) -> String {
        format!("http://127.0.0.1:{}/", self.porta())
    }
}

/// Categorias do catálogo, na ordem em que aparecem (12 faixas).
pub fn categorias() -> Vec<(&'static str, usize, u16, u16)> {
    let mut out: Vec<(&'static str, usize, u16, u16)> = Vec::new();
    for ag in CATALOGO {
        match out.iter_mut().find(|(nome, ..)| *nome == ag.categoria) {
            Some((_, qtd, _, ultimo)) => {
                *qtd += 1;
                *ultimo = ag.numero;
            }
            None => out.push((ag.categoria, 1, ag.numero, ag.numero)),
        }
    }
    out
}

/// Ficha de um agente pelo número, se ele está no catálogo.
pub fn por_numero(numero: u16) -> Option<&'static Agente> {
    CATALOGO.iter().find(|ag| ag.numero == numero)
}
