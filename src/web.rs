//! Página web do ARA 873: palco de ópera com cortina dourada e camarotes.

use crate::nucleo::LIBRETO_DEMO;

pub fn pagina_html() -> String {
    format!(
        r##"<!DOCTYPE html>
<html lang="pt-BR">
<head>
<meta charset="utf-8">
<meta name="viewport" content="width=device-width, initial-scale=1">
<title>ARA 873 — Ópera &amp; Musical</title>
<style>
  * {{ box-sizing: border-box; }}
  body {{ margin:0; font-family:Georgia,'Times New Roman',serif; background:#140a0e; color:#f3e5c3; }}
  header {{ text-align:center; padding:26px 16px 4px; }}
  header .selo {{ font-family:ui-monospace,monospace; letter-spacing:.35em; font-size:12px; color:#c9a86a; }}
  h1 {{ margin:6px 0 2px; font-size:42px; font-weight:400; }}
  h1 em {{ color:#e8c476; }}
  header p {{ margin:0; font-style:italic; color:#d8c49a; }}
  .palco {{ max-width:1080px; margin:24px auto 8px; position:relative; overflow:hidden;
    border:3px solid #8a6a2f; border-radius:10px; background:#241019;
    box-shadow:0 30px 70px rgba(0,0,0,.7); }}
  .bambolina {{ height:74px; background:
      radial-gradient(circle at 30px -18px, transparent 34px, #7f0d2e 35px);
    background-size:60px 74px; border-bottom:6px solid #e8c476; }}
  .cortina {{ position:absolute; top:74px; bottom:0; width:120px; z-index:2;
    background:repeating-linear-gradient(90deg,#5e0a22 0 14px,#a4133c 14px 28px,#7f0d2e 28px 42px);
    box-shadow:inset -18px 0 30px rgba(0,0,0,.55); }}
  .cortina.esq {{ left:0; border-right:5px solid #e8c476; border-radius:0 0 60px 0; }}
  .cortina.dir {{ right:0; border-left:5px solid #e8c476; border-radius:0 0 0 60px;
    box-shadow:inset 18px 0 30px rgba(0,0,0,.55); }}
  .camarote {{ position:absolute; top:120px; width:86px; z-index:3; text-align:center;
    background:#2e1420; border:2px solid #8a6a2f; border-radius:40px 40px 8px 8px; padding:14px 4px 10px; }}
  .camarote.esq {{ left:14px; }} .camarote.dir {{ right:14px; }}
  .camarote .luz {{ width:12px; height:12px; margin:0 auto 8px; border-radius:50%;
    background:#ffd98a; box-shadow:0 0 16px 5px rgba(255,217,138,.55); }}
  .camarote span {{ font-size:11px; letter-spacing:.2em; color:#c9a86a; }}
  .cena {{ padding:34px 170px 44px; text-align:center; position:relative; z-index:1;
    background:radial-gradient(ellipse 62% 78% at 50% 30%, #4a2130 0%, #241019 72%); }}
  .cena .programa {{ font-family:ui-monospace,monospace; letter-spacing:.3em; font-size:12px; color:#c9a86a; }}
  .cena h2 {{ font-size:36px; font-weight:400; margin:10px 0 4px; color:#f7ead0; }}
  .cena .resumo-palco {{ color:#d8c49a; font-style:italic; line-height:1.65; max-width:560px; margin:10px auto 0; }}
  .tabuas {{ height:26px; background:repeating-linear-gradient(90deg,#4a3421 0 70px,#3e2a17 70px 140px);
    border-top:3px solid #8a6a2f; }}
  main {{ max-width:1080px; margin:22px auto 36px; padding:0 16px; display:grid;
    grid-template-columns:1fr 1fr; gap:20px; }}
  section {{ background:#241019; border:1px solid #8a6a2f; border-radius:12px; padding:20px; }}
  h3 {{ margin:0 0 10px; font-weight:400; font-size:23px; color:#e8c476; }}
  textarea {{ width:100%; height:380px; background:#170b10; color:#f3e5c3;
    border:1px solid #8a6a2f; border-radius:8px; padding:12px;
    font-family:ui-monospace,monospace; font-size:12.5px; line-height:1.55; }}
  button {{ margin-top:12px; background:#a4133c; color:#f7ead0; border:1px solid #e8c476;
    border-radius:8px; padding:11px 22px; font-family:inherit; font-size:16px; cursor:pointer; }}
  button:hover {{ background:#c21847; }}
  ul {{ margin:0; padding-left:20px; line-height:1.65; }}
  .numero {{ color:#ffd98a; }}
  .erro {{ color:#ff9d8a; }}
  footer {{ text-align:center; color:#a98d5f; font-style:italic; padding:0 16px 30px; }}
  @media (max-width:860px) {{ main {{ grid-template-columns:1fr; }}
    .cena {{ padding:28px 130px 36px; }} .camarote {{ display:none; }} }}
</style>
</head>
<body>
<header>
  <div class="selo">127.0.0.1:8730 · LOCAL E PRIVADO</div>
  <h1>ARA 873 — <em>Ópera &amp; Musical</em></h1>
  <p>Libretos, árias e encenação — o programa da noite, montado na sua máquina.</p>
</header>

<div class="palco" aria-label="Palco de ópera com cortina dourada e camarotes">
  <div class="bambolina"></div>
  <div class="cortina esq"></div><div class="cortina dir"></div>
  <div class="camarote esq"><div class="luz"></div><span>CAMAROTE</span></div>
  <div class="camarote dir"><div class="luz"></div><span>CAMAROTE</span></div>
  <div class="cena">
    <div class="programa">PROGRAMA DA NOITE</div>
    <h2 id="titulo-palco">A Noite do Farol</h2>
    <p class="resumo-palco" id="resumo-palco">Analise um libreto abaixo e o palco mostra
    atos, cenas, números musicais e a duração estimada da montagem.</p>
  </div>
  <div class="tabuas"></div>
</div>

<main>
  <section>
    <h3>Seu libreto (texto)</h3>
    <p>Formato: <code>TITULO:</code>, <code>ELENCO:</code> com <code>- Nome | voz</code>,
    <code>ATO 1</code>, <code>CENA 1 — título</code>, números como
    <code>[Ária] "Título" — Quem</code> e falas <code>NOME: texto</code>.</p>
    <textarea id="entrada" spellcheck="false">{libreto}</textarea>
    <button id="analisar">Levantar a cortina ▸</button>
    <p class="erro" id="erro"></p>
  </section>
  <section>
    <h3>Estrutura da montagem</h3>
    <div id="saida"><p style="font-style:italic;color:#c9a86a">A cortina sobe e a estrutura aparece aqui.</p></div>
  </section>
</main>
<footer>ARA 873 roda só nesta máquina. Nenhum libreto sai daqui.</footer>

<script>
async function analisar() {{
  const erro = document.getElementById('erro');
  erro.textContent = '';
  const resp = await fetch('/api/analisar', {{ method:'POST',
    headers:{{'content-type':'application/json'}},
    body: JSON.stringify({{ libreto: document.getElementById('entrada').value }}) }});
  const corpo = await resp.json();
  if (!resp.ok) {{ erro.textContent = corpo.erro || 'erro ao analisar'; return; }}
  document.getElementById('titulo-palco').textContent = corpo.titulo;
  document.getElementById('resumo-palco').textContent =
    corpo.atos.length + ' ato(s) · ' + corpo.totalCenas + ' cena(s) · ' +
    corpo.numeros.length + ' número(s) musical(is) · duração estimada de palco: ' +
    corpo.duracaoTotalMin + ' min.';
  let html = '<h3>Elenco e vozes</h3><ul>' + corpo.personagens.map(p =>
    '<li><strong>' + p.nome + '</strong> — ' + p.voz + ' · ' + p.falas +
    ' fala(s) · ' + p.numeros + ' número(s)</li>').join('') + '</ul>';
  for (const ato of corpo.atos) {{
    html += '<h3 style="margin-top:18px">Ato ' + ato.numero + ' (~' + ato.duracaoMin + ' min)</h3><ul>';
    for (const cena of ato.cenas) {{
      html += '<li>Cena ' + cena.numero + ' — ' + cena.titulo +
        ' (' + cena.falas + ' fala(s), ~' + cena.duracaoMin + ' min)';
      if (cena.numeros.length) html += '<ul>' + cena.numeros.map(n =>
        '<li class="numero">[' + n.tipo + '] “' + n.titulo + '” — ' + n.quem + '</li>'
      ).join('') + '</ul>';
      html += '</li>';
    }}
    html += '</ul>';
  }}
  document.getElementById('saida').innerHTML = html;
}}
document.getElementById('analisar').addEventListener('click', analisar);
analisar();
</script>
</body>
</html>
"##,
        libreto = LIBRETO_DEMO
    )
}
