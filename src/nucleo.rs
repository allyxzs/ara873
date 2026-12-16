//! ARA 873 — Ópera & Musical: núcleo.
//!
//! Lê um libreto em texto simples e devolve a estrutura de atos e cenas,
//! o mapa de árias/duetos/coros, o elenco com suas vozes e uma estimativa
//! de duração de palco. Só biblioteca padrão, tudo local e offline.

use std::collections::BTreeMap;

#[derive(Debug, Clone, PartialEq)]
pub struct Personagem {
    pub nome: String,
    pub voz: String,
    pub falas: usize,
    pub palavras: usize,
    pub numeros: usize,
}

#[derive(Debug, Clone, PartialEq)]
pub struct Numero {
    pub tipo: String, // Ária, Dueto, Coro, Ensemble, Recitativo
    pub titulo: String,
    pub quem: String,
    pub ato: usize,
    pub cena: usize,
}

#[derive(Debug, Clone, PartialEq)]
pub struct Cena {
    pub numero: usize,
    pub titulo: String,
    pub falas: usize,
    pub palavras: usize,
    pub numeros: Vec<Numero>,
}

#[derive(Debug, Clone, PartialEq)]
pub struct Ato {
    pub numero: usize,
    pub cenas: Vec<Cena>,
}

#[derive(Debug, Clone, PartialEq)]
pub struct Libreto {
    pub titulo: String,
    pub personagens: Vec<Personagem>,
    pub atos: Vec<Ato>,
}

pub const LIBRETO_DEMO: &str = "\
TITULO: A Noite do Farol
ELENCO:
- Aurora | soprano
- Tomás | tenor
- Capitão Rui | barítono
- Dona Maré | mezzo-soprano
ATO 1
CENA 1 — O cais ao entardecer
[Coro] \"Redes ao vento\" — Pescadores
CAPITÃO RUI: O farol apagou outra vez, e a maré não espera ninguém.
AURORA: Eu subo a torre, pai. Conheço cada degrau no escuro.
[Ária] \"Degraus de pedra\" — Aurora
CENA 2 — A torre do farol
TOMÁS: Aurora, trouxe o óleo e a chave da sala da lâmpada.
AURORA: Então fica. A luz volta antes da meia-noite.
[Dueto] \"Duas chamas\" — Aurora e Tomás
ATO 2
CENA 1 — A tempestade
[Coro] \"O mar se levanta\" — Pescadores e Marujos
DONA MARÉ: Rezem, que o vento está virando a vela do mundo.
[Ária] \"Prece da maré\" — Dona Maré
CENA 2 — O amanhecer
TOMÁS: A luz voltou. Olhem: o barco do capitão entrou na baía.
CAPITÃO RUI: Minha filha acendeu o farol e a manhã inteira.
[Ensemble] \"A luz que fica\" — Todos
";

fn normalizar(s: &str) -> String {
    s.trim()
        .to_lowercase()
        .chars()
        .map(|c| match c {
            'á' | 'à' | 'ã' | 'â' => 'a',
            'é' | 'ê' => 'e',
            'í' => 'i',
            'ó' | 'õ' | 'ô' => 'o',
            'ú' => 'u',
            'ç' => 'c',
            outro => outro,
        })
        .collect()
}

fn numero_romano(s: &str) -> Option<usize> {
    match s.trim().to_uppercase().as_str() {
        "I" | "1" => Some(1),
        "II" | "2" => Some(2),
        "III" | "3" => Some(3),
        "IV" | "4" => Some(4),
        "V" | "5" => Some(5),
        outro => outro.parse().ok(),
    }
}

fn tipo_numero(rotulo: &str) -> Option<&'static str> {
    match normalizar(rotulo).as_str() {
        "aria" => Some("Ária"),
        "dueto" | "duetto" => Some("Dueto"),
        "coro" => Some("Coro"),
        "ensemble" | "conjunto" => Some("Ensemble"),
        "recitativo" => Some("Recitativo"),
        "terceto" => Some("Terceto"),
        "quarteto" => Some("Quarteto"),
        _ => None,
    }
}

/// Duração típica de palco, em minutos, por tipo de número musical.
pub fn duracao_numero_min(tipo: &str) -> f64 {
    match tipo {
        "Ária" => 4.0,
        "Dueto" => 5.0,
        "Terceto" => 5.5,
        "Quarteto" => 6.0,
        "Coro" => 3.5,
        "Ensemble" => 6.0,
        "Recitativo" => 2.0,
        _ => 3.0,
    }
}

pub fn analisar_libreto(texto: &str) -> Result<Libreto, String> {
    let mut titulo = String::from("Libreto sem título");
    let mut elenco: Vec<(String, String)> = Vec::new();
    let mut atos: Vec<Ato> = Vec::new();
    let mut em_elenco = false;
    // falas/palavras por nome normalizado -> (nome exibido, falas, palavras)
    let mut falas: BTreeMap<String, (String, usize, usize)> = BTreeMap::new();

    for linha_bruta in texto.lines() {
        let linha = linha_bruta.trim();
        if linha.is_empty() || linha.starts_with('#') {
            continue;
        }
        let minuscula = normalizar(linha);
        if let Some(resto) = minuscula.strip_prefix("titulo:") {
            let _ = resto;
            titulo = linha[linha.find(':').unwrap() + 1..].trim().to_string();
            em_elenco = false;
            continue;
        }
        if minuscula == "elenco:" || minuscula == "personagens:" {
            em_elenco = true;
            continue;
        }
        if let Some(resto) = minuscula.strip_prefix("ato ") {
            let numero = numero_romano(resto.split_whitespace().next().unwrap_or(""))
                .ok_or_else(|| format!("número de ato inválido: \"{linha}\""))?;
            atos.push(Ato { numero, cenas: Vec::new() });
            em_elenco = false;
            continue;
        }
        if let Some(resto) = minuscula.strip_prefix("cena ") {
            let ato = atos
                .last_mut()
                .ok_or_else(|| format!("cena fora de ato: \"{linha}\""))?;
            let mut partes = resto.splitn(2, ['—', '-', ':']);
            let numero = numero_romano(partes.next().unwrap_or("").trim())
                .unwrap_or(ato.cenas.len() + 1);
            // título original depois do primeiro separador, se houver
            let titulo_cena = linha
                .split_once(['—', ':'])
                .map(|(_, t)| t.trim().to_string())
                .filter(|t| !t.is_empty())
                .unwrap_or_else(|| format!("Cena {numero}"));
            ato.cenas.push(Cena {
                numero,
                titulo: titulo_cena,
                falas: 0,
                palavras: 0,
                numeros: Vec::new(),
            });
            em_elenco = false;
            continue;
        }
        if em_elenco {
            let item = linha.trim_start_matches(['-', '*', '•']).trim();
            if let Some((nome, voz)) = item.split_once('|') {
                elenco.push((nome.trim().to_string(), voz.trim().to_string()));
            } else if !item.is_empty() {
                elenco.push((item.to_string(), "voz não indicada".to_string()));
            }
            continue;
        }
        if linha.starts_with('[') {
            if let Some(fim) = linha.find(']') {
                if let Some(tipo) = tipo_numero(&linha[1..fim]) {
                    let resto = linha[fim + 1..].trim();
                    let (titulo_num, quem) = match resto.rsplit_once('—') {
                        Some((t, q)) => (
                            t.trim().trim_matches('"').to_string(),
                            q.trim().to_string(),
                        ),
                        None => (resto.trim_matches('"').to_string(), String::new()),
                    };
                    let ato = atos
                        .last_mut()
                        .ok_or_else(|| format!("número musical fora de ato: \"{linha}\""))?;
                    let numero_ato = ato.numero;
                    let cena = ato
                        .cenas
                        .last_mut()
                        .ok_or_else(|| format!("número musical fora de cena: \"{linha}\""))?;
                    let numero_cena = cena.numero;
                    cena.numeros.push(Numero {
                        tipo: tipo.to_string(),
                        titulo: titulo_num,
                        quem,
                        ato: numero_ato,
                        cena: numero_cena,
                    });
                    continue;
                }
            }
        }
        if linha.starts_with('(') && linha.ends_with(')') {
            continue; // rubrica de encenação
        }
        // Fala: NOME: texto (nome curto, sem espaços demais)
        if let Some((nome, fala)) = linha.split_once(':') {
            let nome = nome.trim();
            if !nome.is_empty()
                && nome.chars().count() <= 30
                && nome == nome.to_uppercase()
                && nome.chars().any(|c| c.is_alphabetic())
            {
                if let Some(ato) = atos.last_mut() {
                    if let Some(cena) = ato.cenas.last_mut() {
                        let palavras = fala.split_whitespace().count();
                        cena.falas += 1;
                        cena.palavras += palavras;
                        let chave = normalizar(nome);
                        let entrada = falas
                            .entry(chave)
                            .or_insert_with(|| (titulo_proprio(nome), 0, 0));
                        entrada.1 += 1;
                        entrada.2 += palavras;
                        continue;
                    }
                }
            }
        }
        // linha solta: conta como texto da cena atual, se houver
        if let Some(ato) = atos.last_mut() {
            if let Some(cena) = ato.cenas.last_mut() {
                cena.palavras += linha.split_whitespace().count();
            }
        }
    }

    if atos.is_empty() {
        return Err(
            "libreto sem atos: inclua linhas como \"ATO 1\" e \"CENA 1 — título\""
                .to_string(),
        );
    }

    // Personagens: elenco declarado + quem fala/canta sem estar no elenco.
    let mut personagens: Vec<Personagem> = Vec::new();
    let mut vistos: Vec<String> = Vec::new();
    for (nome, voz) in &elenco {
        vistos.push(normalizar(nome));
        personagens.push(Personagem {
            nome: nome.clone(),
            voz: voz.clone(),
            falas: 0,
            palavras: 0,
            numeros: 0,
        });
    }
    for (chave, (nome, n_falas, palavras)) in &falas {
        if let Some(p) = personagens
            .iter_mut()
            .find(|p| normalizar(&p.nome) == *chave)
        {
            p.falas = *n_falas;
            p.palavras = *palavras;
        } else if !vistos.contains(chave) {
            personagens.push(Personagem {
                nome: nome.clone(),
                voz: "voz não indicada".to_string(),
                falas: *n_falas,
                palavras: *palavras,
                numeros: 0,
            });
        }
    }
    // números por personagem (quem aparece no campo "quem")
    let numeros = mapa_numeros(&Libreto {
        titulo: titulo.clone(),
        personagens: Vec::new(),
        atos: atos.clone(),
    });
    for numero in &numeros {
        for p in personagens.iter_mut() {
            if normalizar(&numero.quem).contains(&normalizar(&p.nome)) {
                p.numeros += 1;
            }
        }
    }

    Ok(Libreto { titulo, personagens, atos })
}

fn titulo_proprio(nome: &str) -> String {
    nome.to_lowercase()
        .split_whitespace()
        .map(|palavra| {
            let mut chars = palavra.chars();
            match chars.next() {
                Some(primeira) => {
                    primeira.to_uppercase().collect::<String>() + chars.as_str()
                }
                None => String::new(),
            }
        })
        .collect::<Vec<_>>()
        .join(" ")
}

pub fn mapa_numeros(libreto: &Libreto) -> Vec<Numero> {
    libreto
        .atos
        .iter()
        .flat_map(|ato| ato.cenas.iter().flat_map(|cena| cena.numeros.clone()))
        .collect()
}

#[derive(Debug, Clone, PartialEq)]
pub struct ResumoAto {
    pub numero: usize,
    pub cenas: usize,
    pub numeros: usize,
    pub falas: usize,
    pub duracao_min: f64,
}

pub fn duracao_cena_min(cena: &Cena) -> f64 {
    // texto falado/cantado ~140 palavras/min + duração típica dos números
    let texto = cena.palavras as f64 / 140.0;
    let musica: f64 = cena
        .numeros
        .iter()
        .map(|n| duracao_numero_min(&n.tipo))
        .sum();
    ((texto + musica) * 10.0).round() / 10.0
}

pub fn resumo_atos(libreto: &Libreto) -> Vec<ResumoAto> {
    libreto
        .atos
        .iter()
        .map(|ato| ResumoAto {
            numero: ato.numero,
            cenas: ato.cenas.len(),
            numeros: ato.cenas.iter().map(|c| c.numeros.len()).sum(),
            falas: ato.cenas.iter().map(|c| c.falas).sum(),
            duracao_min: (ato.cenas.iter().map(duracao_cena_min).sum::<f64>() * 10.0)
                .round()
                / 10.0,
        })
        .collect()
}

pub fn duracao_total_min(libreto: &Libreto) -> f64 {
    (resumo_atos(libreto).iter().map(|a| a.duracao_min).sum::<f64>() * 10.0).round()
        / 10.0
}

pub fn contagem_tipos(libreto: &Libreto) -> Vec<(String, usize)> {
    let mut mapa: BTreeMap<String, usize> = BTreeMap::new();
    for numero in mapa_numeros(libreto) {
        *mapa.entry(numero.tipo).or_insert(0) += 1;
    }
    mapa.into_iter().collect()
}

pub fn texto_demo() -> String {
    let libreto = analisar_libreto(LIBRETO_DEMO).expect("libreto da demo é válido");
    texto_resumo(&libreto, true)
}

pub fn texto_resumo(libreto: &Libreto, demo: bool) -> String {
    let mut linhas: Vec<String> = Vec::new();
    if demo {
        linhas.push(
            "ARA 873 — Ópera & Musical (demo determinística, 2026-12-16)".to_string(),
        );
    }
    linhas.push(format!(
        "Libreto: \"{}\" · {} ato(s) · {} cena(s) · duração estimada de palco: {} min",
        libreto.titulo,
        libreto.atos.len(),
        libreto.atos.iter().map(|a| a.cenas.len()).sum::<usize>(),
        formatar_min(duracao_total_min(libreto)),
    ));
    linhas.push(String::new());
    linhas.push("Elenco e vozes:".to_string());
    for p in &libreto.personagens {
        linhas.push(format!(
            "  {} — {} · {} fala(s), {} palavra(s), {} número(s) musical(is)",
            p.nome, p.voz, p.falas, p.palavras, p.numeros
        ));
    }
    linhas.push(String::new());
    linhas.push("Estrutura e mapa de números:".to_string());
    for ato in &libreto.atos {
        let resumo = resumo_atos(libreto)
            .into_iter()
            .find(|r| r.numero == ato.numero)
            .unwrap();
        linhas.push(format!(
            "  ATO {} — {} cena(s), {} número(s), ~{} min",
            ato.numero,
            resumo.cenas,
            resumo.numeros,
            formatar_min(resumo.duracao_min)
        ));
        for cena in &ato.cenas {
            linhas.push(format!(
                "    Cena {} — {} ({} fala(s), ~{} min)",
                cena.numero,
                cena.titulo,
                cena.falas,
                formatar_min(duracao_cena_min(cena))
            ));
            for numero in &cena.numeros {
                linhas.push(format!(
                    "      [{}] \"{}\" — {}",
                    numero.tipo, numero.titulo, numero.quem
                ));
            }
        }
    }
    let tipos: Vec<String> = contagem_tipos(libreto)
        .iter()
        .map(|(tipo, n)| format!("{n} {tipo}"))
        .collect();
    linhas.push(String::new());
    linhas.push(format!("Números musicais: {}.", tipos.join(", ")));
    linhas.join("\n") + "\n"
}

pub fn formatar_min(min: f64) -> String {
    if (min - min.round()).abs() < 0.05 {
        format!("{}", min.round() as i64)
    } else {
        format!("{min:.1}").replace('.', ",")
    }
}
