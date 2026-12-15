#!/usr/bin/env python3
"""Gera assets/print.png e assets/demo.gif (820x460): a bancada de
escultura com o wireframe real da cena demo (lido do OBJ que o próprio
binário exporta); o GIF gira o torno."""
import math
import os
import subprocess
import sys
import tempfile

from PIL import Image, ImageDraw, ImageFont

W, H = 820, 460
RAIZ = os.path.join(os.path.dirname(os.path.abspath(__file__)), "..")
CORES = [(176, 137, 104), (127, 85, 57), (88, 129, 87),
         (163, 177, 138), (188, 108, 37), (221, 161, 94)]


def fonte(tamanho, negrito=False):
    nome = "DejaVuSerif-Bold.ttf" if negrito else "DejaVuSerif.ttf"
    for caminho in (f"/usr/share/fonts/truetype/dejavu/{nome}",
                    "/usr/share/fonts/truetype/dejavu/DejaVuSans.ttf"):
        if os.path.exists(caminho):
            return ImageFont.truetype(caminho, tamanho)
    return ImageFont.load_default()


def cena_do_binario():
    """Exporta a cena demo em OBJ pelo binário e lê vértices/faces."""
    with tempfile.NamedTemporaryFile(suffix=".obj", delete=False) as f:
        caminho = f.name
    subprocess.run([os.path.join(RAIZ, "bin", "ara811"), "cena",
                    "--obj", caminho], check=True, capture_output=True)
    objetos, atual, vertices = [], None, []
    with open(caminho) as f:
        for linha in f:
            p = linha.split()
            if not p:
                continue
            if p[0] == "o":
                atual = {"nome": p[1], "faces": []}
                objetos.append(atual)
            elif p[0] == "v":
                vertices.append(tuple(float(x) for x in p[1:4]))
            elif p[0] == "f":
                atual["faces"].append([int(x) - 1 for x in p[1:]])
    os.unlink(caminho)
    return objetos, vertices


def desenha_cena(d, objetos, vertices, az_graus, el_graus=18):
    az, el = math.radians(az_graus), math.radians(el_graus)
    mins = [min(v[i] for v in vertices) for i in range(3)]
    maxs = [max(v[i] for v in vertices) for i in range(3)]
    centro = [(mins[i] + maxs[i]) / 2 for i in range(3)]
    raio = max((maxs[i] - mins[i]) / 2 for i in range(3))
    dist, esc = raio * 4, 150 / raio
    cx, cy = W // 2, 225

    def girar(v):
        x, y, z = (v[i] - centro[i] for i in range(3))
        x1 = x * math.cos(az) + z * math.sin(az)
        z1 = -x * math.sin(az) + z * math.cos(az)
        y2 = y * math.cos(el) - z1 * math.sin(el)
        z2 = y * math.sin(el) + z1 * math.cos(el)
        return x1, y2, z2

    girados = [girar(v) for v in vertices]
    faces = []
    for oi, obj in enumerate(objetos):
        for face in obj["faces"]:
            a, b, c = (girados[face[i]] for i in range(3))
            u = [b[i] - a[i] for i in range(3)]
            w = [c[i] - a[i] for i in range(3)]
            if u[0] * w[1] - u[1] * w[0] <= 0:  # backface culling
                continue
            prof = sum(girados[i][2] for i in face) / len(face)
            pontos = []
            for i in face:
                x, y, z = girados[i]
                s = dist / (dist - z)
                pontos.append((cx + x * esc * s, cy - y * esc * s))
            faces.append((prof, oi, pontos))
    for _, oi, pontos in sorted(faces):
        cor = CORES[oi % len(CORES)]
        d.polygon(pontos, fill=cor + (46,) if False else
                  tuple(int(c + (243 - c) * 0.72) for c in cor), outline=cor)


def cena(objetos, vertices, az):
    im = Image.new("RGB", (W, H), (231, 220, 195))
    d = ImageDraw.Draw(im)
    d.rounded_rectangle([18, 14, W - 18, H - 14], 10, fill=(150, 108, 64),
                        outline=(93, 63, 34), width=4)
    d.text((W // 2, 44), "BANCADA DE ESCULTURA · ARA 811", font=fonte(20, True),
           fill=(253, 246, 227), anchor="mm")
    d.text((W // 2, 70), "Modelagem 3D — objetos e cenas a partir de texto",
           font=fonte(14), fill=(240, 223, 188), anchor="mm")
    # torno: prato elíptico + pedestal
    d.ellipse([170, 352, W - 170, 396], fill=(107, 79, 46),
              outline=(67, 48, 29), width=3)
    d.rectangle([W // 2 - 60, 388, W // 2 + 60, 408], fill=(67, 48, 29))
    d.rounded_rectangle([120, 92, W - 120, 372], 12, fill=(243, 234, 216),
                        outline=(93, 63, 34), width=3)
    desenha_cena(d, objetos, vertices, az)
    d.text((W // 2, 430), "6 objetos · 715 vértices · 739 faces · volume 36,18",
           font=fonte(15, True), fill=(253, 246, 227), anchor="mm")
    return im


def main():
    objetos, vertices = cena_do_binario()
    assets = os.path.join(RAIZ, "assets")
    os.makedirs(assets, exist_ok=True)
    cena(objetos, vertices, -32).save(os.path.join(assets, "print.png"))
    quadros = [cena(objetos, vertices, -32 + i * 30) for i in range(12)]
    quadros[0].save(os.path.join(assets, "demo.gif"), save_all=True,
                    append_images=quadros[1:], duration=360, loop=0)
    print("assets gerados: print.png, demo.gif")


if __name__ == "__main__":
    main()
