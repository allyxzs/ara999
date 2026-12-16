#!/usr/bin/env python3
"""Assets do ARA 999 · Central Suprema de Inteligência (PIL).

Desenha a cúpula do observatório supremo sobre o painel sinóptico
de 99 luzes (900–998, coloridas por linguagem): logo.svg, print.png
(820×460) e demo.gif com as luzes acendendo categoria a categoria
até a busca "clima" destacar as suas 9. Determinístico, offline.
"""
import os

from PIL import Image, ImageDraw, ImageFont

RAIZ = os.path.join(os.path.dirname(os.path.abspath(__file__)), "..")
ASSETS = os.path.join(RAIZ, "assets")

NOITE = (12, 18, 32)
PAINEL = (16, 24, 43)
LATAO = (176, 141, 79)
CREME = (232, 220, 192)
AZUL = (29, 42, 71)
CORES = [(42, 157, 143), (74, 127, 181), (217, 164, 65), (198, 93, 59)]  # Go TS Py Rust
# Tamanhos das 12 categorias (900–998), para acender faixa a faixa.
CATEGORIAS = [12, 8, 10, 10, 10, 6, 6, 7, 8, 8, 8, 6]
CLIMA = {917, 977, 978, 979, 980, 981, 982, 983, 984}


def fonte(tamanho, negrito=False):
    nomes = [
        "/usr/share/fonts/truetype/dejavu/DejaVuSerif-Bold.ttf" if negrito
        else "/usr/share/fonts/truetype/dejavu/DejaVuSerif.ttf",
        "/usr/share/fonts/truetype/dejavu/DejaVuSans-Bold.ttf" if negrito
        else "/usr/share/fonts/truetype/dejavu/DejaVuSans.ttf",
    ]
    for caminho in nomes:
        if os.path.exists(caminho):
            return ImageFont.truetype(caminho, tamanho)
    return ImageFont.load_default()


def desenhar(acesas, destaque=None, legenda=""):
    """Uma cena 820×460: cúpula, painel de 99 luzes e ficha de plantão."""
    img = Image.new("RGB", (820, 460), NOITE)
    d = ImageDraw.Draw(img)
    # Estrelas fixas.
    for i in range(70):
        x = (i * 173 + 41) % 800 + 10
        y = (i * 97 + 13) % 120 + 8
        r = 2 if i % 5 == 0 else 1
        d.ellipse([x - r, y - r, x + r, y + r], fill=CREME)
    # Cúpula com fenda aberta e telescópio.
    d.pieslice([235, -70, 585, 210], 180, 360, fill=AZUL, outline=LATAO, width=4)
    d.polygon([(402, 0), (418, 0), (424, 140), (396, 140)], fill=NOITE)
    d.line([(410, 132), (462, 30)], fill=(217, 192, 138), width=9)
    d.ellipse([398, 120, 422, 144], fill=LATAO)
    d.rectangle([215, 140, 605, 158], fill=(36, 51, 84), outline=LATAO, width=3)
    d.text((410, 166), "ARA 999 · Central Suprema de Inteligência",
           font=fonte(21, True), fill=(240, 227, 192), anchor="ma")
    # Painel sinóptico 11 × 9.
    d.rounded_rectangle([36, 204, 560, 438], 12, fill=PAINEL, outline=LATAO, width=3)
    for i in range(99):
        numero = 900 + i
        col, lin = i % 11, i // 11
        cx = 66 + col * 46
        cy = 230 + lin * 24
        cor = CORES[numero % 4]
        if numero in acesas:
            if destaque and numero not in destaque:
                cor = tuple(c // 4 for c in cor)
            d.ellipse([cx - 13, cy - 13, cx + 13, cy + 13],
                      fill=tuple(c // 3 for c in cor))
            d.ellipse([cx - 10, cy - 10, cx + 10, cy + 10],
                      fill=cor, outline=CREME, width=1)
            d.text((cx, cy), str(numero), font=fonte(8, True),
                   fill=NOITE, anchor="mm")
        else:
            d.ellipse([cx - 10, cy - 10, cx + 10, cy + 10],
                      fill=(24, 32, 54), outline=(70, 82, 112), width=1)
    # Ficha de plantão.
    d.rounded_rectangle([578, 204, 796, 438], 8, fill=(244, 236, 216))
    for y in range(232, 430, 24):
        d.line([(590, y), (784, y)], fill=(226, 213, 184))
    d.text((594, 214), "998 · Internet", font=fonte(17, True), fill=(38, 48, 74))
    d.text((594, 238), "Interplanetária", font=fonte(17, True), fill=(38, 48, 74))
    linhas = ["comunicação com atraso", "de minutos entre planetas",
              "Fronteiras · Python", "127.0.0.1:9980",
              "allyxzs/ara998", "./bin/ara998 serve"]
    for j, linha in enumerate(linhas):
        d.text((594, 268 + j * 23), linha, font=fonte(13), fill=(60, 70, 96))
    d.rectangle([594, 404, 742, 428], outline=(138, 109, 53), width=2)
    d.text((668, 416), "LUZ 998 DO PAINEL", font=fonte(11, True),
           fill=(138, 109, 53), anchor="mm")
    if legenda:
        d.text((298, 446), legenda, font=fonte(13), fill=(185, 196, 221), anchor="ma")
    return img


def logo_svg():
    luzes = []
    for i in range(99):
        numero = 900 + i
        col, lin = i % 11, i // 11
        cx, cy = 26 + col * 15, 118 + lin * 13
        cor = "#%02x%02x%02x" % CORES[numero % 4]
        luzes.append(f'<circle cx="{cx}" cy="{cy}" r="5.5" fill="{cor}" '
                     f'stroke="#e8dcc0" stroke-width="0.8"/>')
    return (
        '<svg xmlns="http://www.w3.org/2000/svg" width="200" height="240" '
        'viewBox="0 0 200 240">\n'
        '<rect width="200" height="240" fill="#0c1220" rx="14"/>\n'
        '<path d="M35 92 A65 65 0 0 1 165 92 Z" fill="#1d2a47" '
        'stroke="#b08d4f" stroke-width="3.5"/>\n'
        '<path d="M96 30 L104 30 L106 92 L94 92 Z" fill="#0c1220"/>\n'
        '<line x1="100" y1="86" x2="128" y2="38" stroke="#d9c08a" '
        'stroke-width="6" stroke-linecap="round"/>\n'
        '<circle cx="100" cy="86" r="6" fill="#b08d4f"/>\n'
        '<rect x="26" y="92" width="148" height="9" fill="#243354" '
        'stroke="#b08d4f" stroke-width="2.5"/>\n'
        + "\n".join(luzes)
        + '\n<text x="100" y="234" text-anchor="middle" '
          'font-family="Georgia, serif" font-size="13" fill="#f0e3c0">'
          'ARA 999 · 900–998</text>\n</svg>\n'
    )


def main():
    os.makedirs(ASSETS, exist_ok=True)
    with open(os.path.join(ASSETS, "logo.svg"), "w", encoding="utf-8") as f:
        f.write(logo_svg())
    todas = set(range(900, 999))
    desenhar(todas).save(os.path.join(ASSETS, "print.png"))
    # GIF: as 12 categorias acendendo em sequência, depois a busca
    # "clima" destacando as suas 9 luzes, e o painel inteiro no fim.
    quadros = []
    acesas = set()
    numero = 900
    for qtd in CATEGORIAS:
        acesas.update(range(numero, numero + qtd))
        numero += qtd
        quadros.append(desenhar(set(acesas),
                                legenda=f"{len(acesas)} de 99 luzes acesas"))
    quadros.append(desenhar(todas, destaque=CLIMA,
                            legenda='busca "clima": 9 luzes em destaque'))
    quadros.append(desenhar(todas, destaque=CLIMA,
                            legenda='busca "clima": 9 luzes em destaque'))
    quadros.append(desenhar(todas, legenda="99 de 99 — família 9xx completa"))
    quadros[0].save(os.path.join(ASSETS, "demo.gif"), save_all=True,
                    append_images=quadros[1:], duration=420, loop=0)
    print("assets: logo.svg, print.png, demo.gif (%d quadros)" % len(quadros))


if __name__ == "__main__":
    main()
