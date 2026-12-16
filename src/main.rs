//! ARA 873 — Ópera & Musical (CLI e servidor local).

use std::io::{Read, Write};
use std::net::TcpListener;
use std::process::ExitCode;

use ara873::grafico::grafico_svg;
use ara873::nucleo::{analisar_libreto, texto_demo, texto_resumo};
use ara873::{processar, PORTA};

fn ajuda() -> String {
    [
        "ARA 873 — Ópera & Musical (local e privado, 127.0.0.1:8730)",
        "",
        "Uso:",
        "  ara873 demo                 libreto de exemplo determinístico",
        "  ara873 analisar <arquivo>   estrutura, elenco, números e duração",
        "  ara873 grafico [arquivo]    SVG da duração estimada por cena (demo)",
        "  ara873 serve [--porta N]    palco web em 127.0.0.1 (padrão 8730)",
        "  ara873 --version",
        "",
        "Formato do libreto (texto): TITULO:, ELENCO: com '- Nome | voz',",
        "ATO 1, CENA 1 — título, [Ária] \"Título\" — Quem, NOME: fala.",
    ]
    .join("\n")
}

fn servir(porta: u16) -> Result<(), String> {
    let ouvinte = TcpListener::bind(("127.0.0.1", porta))
        .map_err(|e| format!("não consegui escutar em 127.0.0.1:{porta}: {e}"))?;
    println!("ARA 873 — Ópera & Musical em http://127.0.0.1:{porta} (só nesta máquina)");
    for fluxo in ouvinte.incoming() {
        let mut fluxo = match fluxo {
            Ok(f) => f,
            Err(_) => continue,
        };
        std::thread::spawn(move || {
            let mut buffer = Vec::new();
            let mut pedaco = [0u8; 8192];
            // lê cabeçalho e corpo (content-length), com teto de 256 KiB
            let mut esperado: Option<usize> = None;
            loop {
                match fluxo.read(&mut pedaco) {
                    Ok(0) => break,
                    Ok(n) => {
                        buffer.extend_from_slice(&pedaco[..n]);
                        if buffer.len() > 262_144 {
                            break;
                        }
                        if esperado.is_none() {
                            if let Some(fim) = encontrar(&buffer, b"\r\n\r\n") {
                                let cabecalho =
                                    String::from_utf8_lossy(&buffer[..fim]).to_lowercase();
                                let tamanho: usize = cabecalho
                                    .lines()
                                    .find_map(|l| l.strip_prefix("content-length:"))
                                    .and_then(|v| v.trim().parse().ok())
                                    .unwrap_or(0);
                                esperado = Some(fim + 4 + tamanho);
                            }
                        }
                        if let Some(total) = esperado {
                            if buffer.len() >= total {
                                break;
                            }
                        }
                    }
                    Err(_) => break,
                }
            }
            let requisicao = String::from_utf8_lossy(&buffer);
            let mut linhas = requisicao.lines();
            let primeira = linhas.next().unwrap_or("");
            let mut partes = primeira.split_whitespace();
            let metodo = partes.next().unwrap_or("GET");
            let caminho = partes.next().unwrap_or("/").split('?').next().unwrap_or("/");
            let corpo = requisicao
                .split_once("\r\n\r\n")
                .map(|(_, c)| c)
                .unwrap_or("");
            let (status, tipo, resposta) = processar(metodo, caminho, corpo);
            let razao = match status {
                200 => "OK",
                400 => "Bad Request",
                _ => "Not Found",
            };
            let saida = format!(
                "HTTP/1.1 {status} {razao}\r\ncontent-type: {tipo}\r\ncontent-length: {}\r\nconnection: close\r\n\r\n{resposta}",
                resposta.len()
            );
            let _ = fluxo.write_all(saida.as_bytes());
        });
    }
    Ok(())
}

fn encontrar(buffer: &[u8], padrao: &[u8]) -> Option<usize> {
    buffer
        .windows(padrao.len())
        .position(|janela| janela == padrao)
}

fn executar(args: &[String]) -> Result<(), String> {
    match args.first().map(|s| s.as_str()) {
        None | Some("ajuda") | Some("--help") | Some("-h") => {
            println!("{}", ajuda());
            Ok(())
        }
        Some("--version") | Some("versao") => {
            println!("ara873 {}", env!("CARGO_PKG_VERSION"));
            Ok(())
        }
        Some("demo") => {
            print!("{}", texto_demo());
            Ok(())
        }
        Some("analisar") => {
            let arquivo = args
                .get(1)
                .ok_or("uso: ara873 analisar <libreto.txt>")?;
            let texto = std::fs::read_to_string(arquivo)
                .map_err(|e| format!("não consegui ler {arquivo}: {e}"))?;
            let libreto = analisar_libreto(&texto)?;
            print!("{}", texto_resumo(&libreto, false));
            Ok(())
        }
        Some("grafico") => {
            let svg = grafico_svg();
            match args.get(1) {
                Some(arquivo) => {
                    std::fs::write(arquivo, svg)
                        .map_err(|e| format!("não consegui escrever {arquivo}: {e}"))?;
                    println!("gráfico escrito em {arquivo}");
                }
                None => print!("{svg}"),
            }
            Ok(())
        }
        Some("serve") => {
            let mut porta = PORTA;
            let mut i = 1;
            while i < args.len() {
                if args[i] == "--porta" {
                    porta = args
                        .get(i + 1)
                        .and_then(|v| v.parse().ok())
                        .ok_or("porta inválida")?;
                    i += 2;
                } else {
                    return Err(format!("argumento desconhecido: {}", args[i]));
                }
            }
            servir(porta)
        }
        Some(outro) => Err(format!("comando desconhecido: {outro}\n\n{}", ajuda())),
    }
}

fn main() -> ExitCode {
    let args: Vec<String> = std::env::args().skip(1).collect();
    match executar(&args) {
        Ok(()) => ExitCode::SUCCESS,
        Err(e) => {
            eprintln!("erro: {e}");
            ExitCode::FAILURE
        }
    }
}
