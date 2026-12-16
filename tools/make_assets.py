#!/usr/bin/env python3
"""Gera assets/print.png e assets/demo.gif do ARA 873 (palco de ópera)."""
import math
import os

from PIL import Image, ImageDraw, ImageFont

RAIZ = os.path.join(os.path.dirname(os.path.abspath(__file__)), "..")
ASSETS = os.path.join(RAIZ, "assets")
FONTE = "/usr/share/fonts/truetype/dejavu/DejaVuSans.ttf"
FONTE_B = "/usr/share/fonts/truetype/dejavu/DejaVuSans-Bold.ttf"
SERIF = "/usr/share/fonts/truetype/dejavu/DejaVuSerif.ttf"
SERIF_B = "/usr/share/fonts/truetype/dejavu/DejaVuSerif-Bold.ttf"


def f(caminho, tamanho):
    return ImageFont.truetype(caminho, tamanho)


def palco(largura, altura, fase):
    img = Image.new("RGB", (largura, altura), (20, 10, 14))
    d = ImageDraw.Draw(img)
    d.text((largura // 2, 38), "ARA 873 — Ópera & Musical", font=f(SERIF_B, 40),
           fill=(232, 196, 118), anchor="mm")
    d.text((largura // 2, 76), "libretos · árias · encenação",
           font=f(SERIF, 20), fill=(216, 196, 154), anchor="mm")
    px0, py0, px1, py1 = 70, 108, largura - 70, altura - 70
    d.rounded_rectangle([px0, py0, px1, py1], 12, fill=(36, 16, 25),
                        outline=(138, 106, 47), width=4)
    # bambolina ondulada
    for x in range(px0, px1, 60):
        d.pieslice([x - 8, py0 - 46, x + 68, py0 + 64], 0, 180, fill=(127, 13, 46))
    d.line([px0, py0 + 58, px1, py0 + 58], fill=(232, 196, 118), width=6)
    # fundo do palco com facho de luz
    cx = largura // 2
    d.polygon([(cx - 60, py0 + 70), (cx + 60, py0 + 70),
               (cx + 300, py1 - 90), (cx - 300, py1 - 90)],
              fill=(58, 32, 40))
    d.ellipse([cx - 300, py1 - 130, cx + 300, py1 - 50], fill=(84, 48, 52))
    # cortinas laterais (abrem com a fase)
    abertura = int(46 + 40 * (0.5 + 0.5 * math.sin(fase)))
    for lado in (0, 1):
        largura_cortina = 150 - abertura
        x_ini = px0 if lado == 0 else px1 - largura_cortina
        for i in range(0, largura_cortina, 16):
            cor = (94, 10, 34) if (i // 16) % 2 == 0 else (164, 19, 60)
            if (i // 16) % 3 == 2:
                cor = (127, 13, 46)
            d.rectangle([x_ini + i, py0 + 58, x_ini + i + 16, py1 - 26], fill=cor)
        borda = x_ini + largura_cortina if lado == 0 else x_ini
        d.line([borda, py0 + 58, borda, py1 - 26], fill=(232, 196, 118), width=5)
    # camarotes com luzinha
    for lado in (0, 1):
        bx = px0 + 26 if lado == 0 else px1 - 112
        d.rounded_rectangle([bx, py0 + 150, bx + 86, py0 + 262], 38,
                            fill=(46, 20, 32), outline=(138, 106, 47), width=3)
        brilho = 200 + int(55 * math.sin(fase * 3 + lado))
        d.ellipse([bx + 31, py0 + 172, bx + 55, py0 + 196],
                  fill=(255, 217, 138))
        d.ellipse([bx + 22, py0 + 163, bx + 64, py0 + 205],
                  outline=(brilho, 180, 100), width=2)
        d.text((bx + 43, py0 + 228), "CAMAROTE", font=f(FONTE_B, 12),
               fill=(201, 168, 106), anchor="mm")
    # programa no centro do palco
    d.text((cx, py0 + 168), "PROGRAMA DA NOITE", font=f(FONTE_B, 16),
           fill=(201, 168, 106), anchor="mm")
    d.text((cx, py0 + 222), "A Noite do Farol", font=f(SERIF_B, 46),
           fill=(247, 234, 208), anchor="mm")
    linhas = ["Ato 1 — O cais ao entardecer · [Ária] “Degraus de pedra”",
              "Ato 1 — A torre do farol · [Dueto] “Duas chamas”",
              "Ato 2 — A tempestade · [Ária] “Prece da maré”",
              "Ato 2 — O amanhecer · [Ensemble] “A luz que fica”"]
    destaque = int(fase * 1.4) % len(linhas)
    for i, linha in enumerate(linhas):
        cor = (255, 217, 138) if i == destaque else (216, 196, 154)
        fonte = f(SERIF_B, 20) if i == destaque else f(SERIF, 20)
        d.text((cx, py0 + 282 + i * 40), linha, font=fonte, fill=cor, anchor="mm")
    # tábuas do palco
    for x in range(px0, px1, 70):
        cor = (74, 52, 33) if (x // 70) % 2 == 0 else (62, 42, 23)
        d.rectangle([x, py1 - 26, min(x + 70, px1), py1], fill=cor)
    d.line([px0, py1 - 26, px1, py1 - 26], fill=(138, 106, 47), width=3)
    return img


def main():
    os.makedirs(ASSETS, exist_ok=True)
    palco(1200, 760, 1.1).save(os.path.join(ASSETS, "print.png"))
    quadros = [palco(960, 620, i * 0.45) for i in range(16)]
    quadros[0].save(os.path.join(ASSETS, "demo.gif"), save_all=True,
                    append_images=quadros[1:], duration=150, loop=0)
    print("assets gerados: print.png, demo.gif")


if __name__ == "__main__":
    main()
