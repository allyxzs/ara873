//! ARA 873 — Ópera & Musical (biblioteca).
//!
//! Servidor local em 127.0.0.1:8730, API JSON e análise de libretos.
//! Só biblioteca padrão, sem crates externas.

pub mod grafico;
pub mod nucleo;
pub mod web;

use nucleo::{
    analisar_libreto, contagem_tipos, duracao_cena_min, duracao_total_min,
    mapa_numeros, resumo_atos, Libreto, LIBRETO_DEMO,
};

pub const PORTA: u16 = 8730;

fn esc_json(s: &str) -> String {
    let mut saida = String::with_capacity(s.len() + 2);
    for c in s.chars() {
        match c {
            '"' => saida.push_str("\\\""),
            '\\' => saida.push_str("\\\\"),
            '\n' => saida.push_str("\\n"),
            '\r' => saida.push_str("\\r"),
            '\t' => saida.push_str("\\t"),
            c if (c as u32) < 0x20 => saida.push_str(&format!("\\u{:04x}", c as u32)),
            c => saida.push(c),
        }
    }
    saida
}

fn num(v: f64) -> String {
    if (v - v.round()).abs() < 0.001 {
        format!("{}", v.round() as i64)
    } else {
        format!("{v:.1}")
    }
}

pub fn libreto_json(libreto: &Libreto) -> String {
    let personagens: Vec<String> = libreto
        .personagens
        .iter()
        .map(|p| {
            format!(
                "{{\"nome\":\"{}\",\"voz\":\"{}\",\"falas\":{},\"palavras\":{},\"numeros\":{}}}",
                esc_json(&p.nome),
                esc_json(&p.voz),
                p.falas,
                p.palavras,
                p.numeros
            )
        })
        .collect();
    let resumos = resumo_atos(libreto);
    let atos: Vec<String> = libreto
        .atos
        .iter()
        .map(|ato| {
            let resumo = resumos.iter().find(|r| r.numero == ato.numero).unwrap();
            let cenas: Vec<String> = ato
                .cenas
                .iter()
                .map(|cena| {
                    let numeros: Vec<String> = cena
                        .numeros
                        .iter()
                        .map(|n| {
                            format!(
                                "{{\"tipo\":\"{}\",\"titulo\":\"{}\",\"quem\":\"{}\"}}",
                                esc_json(&n.tipo),
                                esc_json(&n.titulo),
                                esc_json(&n.quem)
                            )
                        })
                        .collect();
                    format!(
                        "{{\"numero\":{},\"titulo\":\"{}\",\"falas\":{},\"palavras\":{},\"duracaoMin\":{},\"numeros\":[{}]}}",
                        cena.numero,
                        esc_json(&cena.titulo),
                        cena.falas,
                        cena.palavras,
                        num(duracao_cena_min(cena)),
                        numeros.join(",")
                    )
                })
                .collect();
            format!(
                "{{\"numero\":{},\"duracaoMin\":{},\"cenas\":[{}]}}",
                ato.numero,
                num(resumo.duracao_min),
                cenas.join(",")
            )
        })
        .collect();
    let numeros: Vec<String> = mapa_numeros(libreto)
        .iter()
        .map(|n| {
            format!(
                "{{\"tipo\":\"{}\",\"titulo\":\"{}\",\"quem\":\"{}\",\"ato\":{},\"cena\":{}}}",
                esc_json(&n.tipo),
                esc_json(&n.titulo),
                esc_json(&n.quem),
                n.ato,
                n.cena
            )
        })
        .collect();
    let tipos: Vec<String> = contagem_tipos(libreto)
        .iter()
        .map(|(tipo, n)| format!("\"{}\":{}", esc_json(tipo), n))
        .collect();
    format!(
        "{{\"titulo\":\"{}\",\"personagens\":[{}],\"atos\":[{}],\"totalCenas\":{},\"numeros\":[{}],\"tipos\":{{{}}},\"duracaoTotalMin\":{}}}",
        esc_json(&libreto.titulo),
        personagens.join(","),
        atos.join(","),
        libreto.atos.iter().map(|a| a.cenas.len()).sum::<usize>(),
        numeros.join(","),
        tipos.join(","),
        num(duracao_total_min(libreto))
    )
}

/// Extrai o campo "libreto" de um corpo JSON simples (com escapes).
pub fn extrair_libreto_json(corpo: &str) -> Option<String> {
    let inicio = corpo.find("\"libreto\"")?;
    let resto = &corpo[inicio + 9..];
    let abre = resto.find('"')?;
    let mut chars = resto[abre + 1..].chars();
    let mut saida = String::new();
    while let Some(c) = chars.next() {
        match c {
            '"' => return Some(saida),
            '\\' => match chars.next()? {
                'n' => saida.push('\n'),
                'r' => saida.push('\r'),
                't' => saida.push('\t'),
                '"' => saida.push('"'),
                '\\' => saida.push('\\'),
                '/' => saida.push('/'),
                'u' => {
                    let hex: String = chars.by_ref().take(4).collect();
                    let codigo = u32::from_str_radix(&hex, 16).ok()?;
                    saida.push(char::from_u32(codigo)?);
                }
                outro => saida.push(outro),
            },
            c => saida.push(c),
        }
    }
    None
}

/// Roteador puro (testável): devolve (status, content-type, corpo).
pub fn processar(metodo: &str, caminho: &str, corpo: &str) -> (u16, &'static str, String) {
    match (metodo, caminho) {
        ("GET", "/") => (200, "text/html; charset=utf-8", web::pagina_html()),
        ("GET", "/api/health") => (
            200,
            "application/json; charset=utf-8",
            format!("{{\"ok\":true,\"agente\":\"ara873\",\"porta\":{PORTA}}}"),
        ),
        ("GET", "/api/demo") => {
            let libreto = analisar_libreto(LIBRETO_DEMO).expect("demo válida");
            (200, "application/json; charset=utf-8", libreto_json(&libreto))
        }
        ("POST", "/api/analisar") => {
            let texto = if corpo.trim_start().starts_with('{') {
                match extrair_libreto_json(corpo) {
                    Some(t) => t,
                    None => {
                        return (
                            400,
                            "application/json; charset=utf-8",
                            "{\"erro\":\"esperado JSON com o campo \\\"libreto\\\"\"}"
                                .to_string(),
                        )
                    }
                }
            } else {
                corpo.to_string()
            };
            match analisar_libreto(&texto) {
                Ok(libreto) => {
                    (200, "application/json; charset=utf-8", libreto_json(&libreto))
                }
                Err(e) => (
                    400,
                    "application/json; charset=utf-8",
                    format!("{{\"erro\":\"{}\"}}", esc_json(&e)),
                ),
            }
        }
        _ => (
            404,
            "application/json; charset=utf-8",
            "{\"erro\":\"rota não encontrada\"}".to_string(),
        ),
    }
}
