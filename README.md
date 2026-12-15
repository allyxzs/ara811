# ARA 811 — Modelagem 3D

![Demonstração da bancada de escultura do ARA 811](assets/demo.gif)

<img src="assets/logo.svg" width="96" align="left" alt="Logo do ARA 811">

**Objetos e cenas 3D a partir de texto — em arame e argila, na sua bancada.**

O ARA 811 modela **primitivas e malhas** (caixa, esfera UV, cilindro,
cone, toro, pirâmide) a partir de uma **descrição textual simples**, uma
primitiva por linha, com posição, rotação e escala. Calcula **volume**
(pelo teorema da divergência), **área de superfície** e **caixa
envolvente**, exporta e importa **OBJ**, e projeta a cena em
**wireframe SVG com remoção de faces ocultas** (backface culling +
ordenação por profundidade). É Rust só com a biblioteca padrão, sem
crates externas e sem IA de nuvem: "a partir de texto" aqui é uma
gramática honesta e determinística — o que você descreve é o que nasce,
sempre igual, e nada sai da máquina.

![Print da bancada de escultura com a cena demo](assets/print.png)

## A cena demo (valores conferidos, offline)

```
caixa em 0,-1.1,0 largura 6.4 altura 0.8 profundidade 4.4
esfera em -1.7,0.5,0 raio 1.2
cilindro em 1.9,0.3,0 raio 0.7 altura 2
cone em 0.1,0.2,-0.9 raio 0.85 altura 1.8
toro em -0.1,0.6,1.3 raio 0.85 tubo 0.3 gira x 65
piramide em 2.7,-0.1,1.2 base 1.3 altura 1.5 gira y 25
```

| Objeto | Vértices | Faces | Volume | Área |
|---|---|---|---|---|
| caixa (o pedestal) | 8 | 6 | 22,528 | 73,600 |
| esfera | 234 | 216 | 6,971 | 17,759 |
| cilindro | 50 | 72 | 3,044 | 11,815 |
| cone | 26 | 48 | 1,346 | 7,536 |
| toro | 392 | 392 | 1,448 | 9,930 |
| pirâmide | 5 | 5 | 0,845 | 5,940 |
| **total** | **715** | **739** (1.378 triângulos) | **36,182** | **126,581** |

Caixa envolvente da cena: (−3,20, −1,50, −2,20) → (3,56, 1,70, 2,20).
Os volumes das superfícies curvas são os da malha discretizada — a
esfera de raio 1,2, por exemplo, mede 6,971 contra 7,238 do valor
analítico; mais segmentos (`lat`/`lon`/`seg`), mais perto do ideal.

![Wireframe da cena demo gerado pelo próprio código](assets/grafico.svg)

## Como rodar

Só Rust (cargo) — nenhuma crate externa é baixada.

```bash
./bin/ara811 demo                                  # cena demo e suas medidas
./bin/ara811 cena exemplo/cena.txt                 # medidas da sua descrição
./bin/ara811 cena --texto "esfera em 0,1,0 raio 2"
./bin/ara811 cena exemplo/cena.txt --obj cena.obj --svg cena.svg
./bin/ara811 gerar esfera raio 2 > esfera.obj      # OBJ de uma primitiva
./bin/ara811 gerar toro raio 1 tubo 0.35 seg 48
./bin/ara811 importar exemplo/cena.obj             # lê um OBJ e mede
./bin/ara811 grafico                               # regenera assets/grafico.svg
./bin/ara811 serve                                 # http://127.0.0.1:8110
```

### Gramática da descrição

Uma primitiva por linha; `#` comenta. Parâmetros são pares `chave valor`:

- `em x,y,z` — posição do centro (padrão `0,0,0`)
- `gira x|y|z graus` — rotação (pode repetir)
- `escala n` — escala uniforme
- por primitiva: caixa `largura/altura/profundidade`; esfera
  `raio/lat/lon`; cilindro e cone `raio/altura/seg`; toro
  `raio/tubo/seg/segmenor`; pirâmide `base/altura`

## Interface web

Em `http://127.0.0.1:8110` (só localhost) fica a **bancada de
escultura**: o torno com o modelo em arame — **arraste para girar**
(canvas, com o mesmo backface culling do SVG) —, a caixa de ferramentas
e a folha de descrição editável. "Modelar" reconstrói a cena pela API
local; "Baixar OBJ" exporta a malha.

## API JSON

| Rota | O que faz |
|---|---|
| `GET /api/health` | saúde do agente |
| `GET /api/demo` | descrição + malhas + medidas da cena demo |
| `GET /api/grafico.svg` | wireframe SVG da demo |
| `POST /api/cena` `{"descricao": "esfera em 0,1,0 raio 2"}` | malhas e medidas |
| `POST /api/obj` `{"descricao": "…"}` | OBJ da cena descrita |

Respostas 200/400/404/405 conforme o caso.

## Testes

```bash
make test   # ou: cargo test
```

10 testes de integração, todos offline: volume/área exatos da caixa e
da pirâmide, aproximação analítica de esfera/cilindro/cone/toro,
primitivas inválidas, transformações (translação, rotação de 90°,
escala composta), OBJ roundtrip (incl. índices negativos e `f a/b/c`),
cena por texto (e seus erros), valores fixos da demo, wireframe com
culling conferido contra o `grafico.svg` byte a byte e o servidor HTTP
real (health, página, POST de cena, 404). O CI roda em ubuntu-24.04.

## Estrutura

```
bin/ara811               lançador (usa target/release ou cargo run)
src/
  nucleo.rs              malhas, primitivas, matrizes, OBJ, cena, wireframe
  grafico.rs             assets/grafico.svg a partir da cena demo
  web.rs                 bancada de escultura + servidor 127.0.0.1:8110
  json.rs                JSON mínimo (só stdlib)
  main.rs                CLI demo/gerar/cena/importar/grafico/serve
exemplo/                 cena.txt (a descrição demo) e cena.obj exportado
tests/integracao.rs      testes offline
tools/make_assets.py     print.png/demo.gif do OBJ real da demo
assets/                  logo, demo.gif, print.png, grafico.svg
```

## Privacidade e limites honestos

- 100% local: sem rede externa, sem conta, sem telemetria, sem fonte
  externa; o servidor escuta só em 127.0.0.1.
- Não é um modelador de malha livre nem gera formas orgânicas por IA:
  são seis primitivas paramétricas compostas por descrição — previsível
  e reproduzível, do jeito que uma bancada de verdade é.
- Sem materiais/texturas no OBJ (só geometria `v`/`f` por objeto).

## Licença

MIT © 2026 allyxzs — veja [LICENSE](LICENSE).
