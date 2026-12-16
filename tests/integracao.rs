use ara873::grafico::grafico_svg;
use ara873::nucleo::{
    analisar_libreto, contagem_tipos, duracao_total_min, mapa_numeros, resumo_atos,
    texto_demo, LIBRETO_DEMO,
};
use ara873::{extrair_libreto_json, libreto_json, processar};

#[test]
fn demo_tem_dois_atos_e_quatro_cenas() {
    let libreto = analisar_libreto(LIBRETO_DEMO).unwrap();
    assert_eq!(libreto.titulo, "A Noite do Farol");
    assert_eq!(libreto.atos.len(), 2);
    assert_eq!(
        libreto.atos.iter().map(|a| a.cenas.len()).sum::<usize>(),
        4
    );
    assert_eq!(libreto.atos[0].cenas[0].titulo, "O cais ao entardecer");
}

#[test]
fn elenco_com_vozes_e_falas() {
    let libreto = analisar_libreto(LIBRETO_DEMO).unwrap();
    let aurora = libreto
        .personagens
        .iter()
        .find(|p| p.nome == "Aurora")
        .unwrap();
    assert_eq!(aurora.voz, "soprano");
    assert_eq!(aurora.falas, 2);
    assert_eq!(aurora.numeros, 2); // ária solo + dueto
    let capitao = libreto
        .personagens
        .iter()
        .find(|p| p.nome == "Capitão Rui")
        .unwrap();
    assert_eq!(capitao.voz, "barítono");
    assert_eq!(capitao.falas, 2);
}

#[test]
fn mapa_de_numeros_por_tipo() {
    let libreto = analisar_libreto(LIBRETO_DEMO).unwrap();
    let numeros = mapa_numeros(&libreto);
    assert_eq!(numeros.len(), 6);
    assert_eq!(numeros[1].tipo, "Ária");
    assert_eq!(numeros[1].titulo, "Degraus de pedra");
    assert_eq!((numeros[1].ato, numeros[1].cena), (1, 1));
    let tipos = contagem_tipos(&libreto);
    assert!(tipos.contains(&("Ária".to_string(), 2)));
    assert!(tipos.contains(&("Coro".to_string(), 2)));
    assert!(tipos.contains(&("Dueto".to_string(), 1)));
    assert!(tipos.contains(&("Ensemble".to_string(), 1)));
}

#[test]
fn duracao_estimada_soma_atos() {
    let libreto = analisar_libreto(LIBRETO_DEMO).unwrap();
    let resumos = resumo_atos(&libreto);
    assert_eq!(resumos.len(), 2);
    let soma: f64 = resumos.iter().map(|r| r.duracao_min).sum();
    assert!((duracao_total_min(&libreto) - soma).abs() < 0.2);
    assert!(duracao_total_min(&libreto) > 20.0);
}

#[test]
fn libreto_sem_atos_e_erro_claro() {
    let erro = analisar_libreto("TITULO: Nada\nAURORA: oi\n").unwrap_err();
    assert!(erro.contains("sem atos"), "{erro}");
    let erro = analisar_libreto("CENA 1 — Solta\n").unwrap_err();
    assert!(erro.contains("fora de ato"), "{erro}");
}

#[test]
fn atos_romanos_e_tipos_sem_acento() {
    let texto = "ATO I\nCENA 1 — Abertura\n[ARIA] \"Sol\" — Ana\nANA: Bom dia.\n";
    let libreto = analisar_libreto(texto).unwrap();
    assert_eq!(libreto.atos[0].numero, 1);
    assert_eq!(mapa_numeros(&libreto)[0].tipo, "Ária");
    // Ana entrou no elenco mesmo sem declaração
    assert!(libreto.personagens.iter().any(|p| p.nome == "Ana"));
}

#[test]
fn demo_e_grafico_deterministicos() {
    assert_eq!(texto_demo(), texto_demo());
    assert!(texto_demo().contains("A Noite do Farol"));
    assert_eq!(grafico_svg(), grafico_svg());
    assert!(grafico_svg().contains("duração estimada por cena"));
}

#[test]
fn json_do_libreto_e_completo() {
    let libreto = analisar_libreto(LIBRETO_DEMO).unwrap();
    let json = libreto_json(&libreto);
    assert!(json.contains("\"titulo\":\"A Noite do Farol\""));
    assert!(json.contains("\"voz\":\"soprano\""));
    assert!(json.contains("\"totalCenas\":4"));
    assert!(json.contains("\"Ária\":2"));
}

#[test]
fn extrai_libreto_do_json_com_escapes() {
    let corpo = "{\"libreto\":\"ATO 1\\nCENA 1 — X\\nANA: \\\"oi\\\"\\n\"}";
    let texto = extrair_libreto_json(corpo).unwrap();
    assert!(texto.contains("ATO 1\nCENA 1"));
    assert!(texto.contains("\"oi\""));
    assert!(extrair_libreto_json("{}").is_none());
}

#[test]
fn servidor_health_demo_post_e_pagina() {
    let (status, _, corpo) = processar("GET", "/api/health", "");
    assert_eq!(status, 200);
    assert_eq!(corpo, "{\"ok\":true,\"agente\":\"ara873\",\"porta\":8730}");

    let (status, _, corpo) = processar("GET", "/api/demo", "");
    assert_eq!(status, 200);
    assert!(corpo.contains("A Noite do Farol"));

    let pedido = format!(
        "{{\"libreto\":\"{}\"}}",
        LIBRETO_DEMO.replace('\\', "\\\\").replace('"', "\\\"").replace('\n', "\\n")
    );
    let (status, _, corpo) = processar("POST", "/api/analisar", &pedido);
    assert_eq!(status, 200, "{corpo}");
    assert!(corpo.contains("\"duracaoTotalMin\""));

    let (status, _, corpo) = processar("POST", "/api/analisar", "sem atos aqui");
    assert_eq!(status, 400);
    assert!(corpo.contains("erro"));

    let (status, tipo, corpo) = processar("GET", "/", "");
    assert_eq!(status, 200);
    assert!(tipo.starts_with("text/html"));
    assert!(corpo.contains("Ópera"));
    assert!(corpo.contains("CAMAROTE"));

    let (status, _, _) = processar("GET", "/nada", "");
    assert_eq!(status, 404);
}
