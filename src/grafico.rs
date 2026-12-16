//! Gráfico SVG determinístico: duração estimada e números por ato (demo).

use crate::nucleo::{analisar_libreto, duracao_cena_min, formatar_min, LIBRETO_DEMO};

fn esc(s: &str) -> String {
    s.replace('&', "&amp;")
        .replace('<', "&lt;")
        .replace('>', "&gt;")
}

pub fn grafico_svg() -> String {
    let libreto = analisar_libreto(LIBRETO_DEMO).expect("libreto da demo é válido");
    let (w, h) = (880, 430);
    let (x0, x1, y_topo, y_base) = (80.0, 830.0, 90.0, 340.0);
    // uma barra por cena, agrupada por ato
    let cenas: Vec<(usize, String, f64, usize)> = libreto
        .atos
        .iter()
        .flat_map(|ato| {
            ato.cenas.iter().map(move |cena| {
                (
                    ato.numero,
                    format!("A{}.{}", ato.numero, cena.numero),
                    duracao_cena_min(cena),
                    cena.numeros.len(),
                )
            })
        })
        .collect();
    let maximo = cenas.iter().map(|c| c.2).fold(1.0_f64, f64::max) * 1.15;
    let passo = (x1 - x0) / cenas.len() as f64;
    let largura_barra = passo * 0.55;
    let mut partes: Vec<String> = vec![
        format!(
            "<svg xmlns=\"http://www.w3.org/2000/svg\" width=\"{w}\" height=\"{h}\" viewBox=\"0 0 {w} {h}\">"
        ),
        format!("<rect width=\"{w}\" height=\"{h}\" fill=\"#1d0f14\"/>"),
        format!(
            "<text x=\"80\" y=\"44\" font-family=\"Georgia,serif\" font-size=\"22\" fill=\"#e8c476\">ARA 873 · duração estimada por cena — {}</text>",
            esc(&libreto.titulo)
        ),
    ];
    for (i, (ato, rotulo, duracao, numeros)) in cenas.iter().enumerate() {
        let cx = x0 + passo * i as f64 + passo / 2.0;
        let altura = (duracao / maximo) * (y_base - y_topo);
        let y = y_base - altura;
        let cor = if ato % 2 == 1 { "#a4133c" } else { "#e8c476" };
        partes.push(format!(
            "<rect x=\"{:.1}\" y=\"{y:.1}\" width=\"{largura_barra:.1}\" height=\"{altura:.1}\" fill=\"{cor}\"/>",
            cx - largura_barra / 2.0
        ));
        partes.push(format!(
            "<text x=\"{cx:.1}\" y=\"{:.1}\" font-family=\"monospace\" font-size=\"13\" fill=\"#f3e5c3\" text-anchor=\"middle\">{} min</text>",
            y - 10.0,
            formatar_min(*duracao)
        ));
        for n in 0..*numeros {
            partes.push(format!(
                "<circle cx=\"{:.1}\" cy=\"{:.1}\" r=\"6\" fill=\"#1d0f14\" stroke=\"#e8c476\" stroke-width=\"2\"/>",
                cx - (*numeros as f64 - 1.0) * 9.0 + n as f64 * 18.0,
                y_base + 24.0
            ));
        }
        partes.push(format!(
            "<text x=\"{cx:.1}\" y=\"{:.1}\" font-family=\"monospace\" font-size=\"13\" fill=\"#c9a86a\" text-anchor=\"middle\">{rotulo}</text>",
            y_base + 50.0
        ));
    }
    partes.push(format!(
        "<line x1=\"{x0}\" y1=\"{y_base}\" x2=\"{x1}\" y2=\"{y_base}\" stroke=\"#e8c476\" stroke-width=\"2\"/>"
    ));
    partes.push(format!(
        "<text x=\"80\" y=\"{}\" font-family=\"monospace\" font-size=\"12\" fill=\"#c9a86a\">barras = minutos de palco estimados por cena (texto + números) · círculos = números musicais · A1.1 = ato 1, cena 1</text>",
        h - 16
    ));
    partes.push("</svg>".to_string());
    partes.join("\n") + "\n"
}
