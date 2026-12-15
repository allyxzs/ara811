# Changelog — ARA 811 · Modelagem 3D

## 1.0.0 — 2026-12-15

- Primeira versão: bancada de escultura local em Rust (só stdlib, sem
  crates externas, sem IA de nuvem).
- Malhas (vértices/faces) e seis primitivas: caixa, esfera UV, cilindro,
  cone, toro e pirâmide; transformações com matrizes próprias
  (transladar/rotacionar/escalar).
- Cena a partir de descrição textual simples, uma primitiva por linha
  (ex.: `esfera em 0,1,0 raio 2`), com posição, rotação e escala.
- Export/import OBJ, volume (divergência), área de superfície e caixa
  envolvente por objeto e da cena.
- Projeção perspectiva wireframe para SVG com backface culling e
  ordenação por profundidade (painter).
- Bancada em 127.0.0.1:8110: torno com o modelo em arame girando por
  arrastar (canvas), descrição editável e download do OBJ.
- CLI demo/gerar/cena/importar/grafico/serve; demo offline com valores
  fixos; `assets/grafico.svg` gerado pelo próprio código e conferido
  byte a byte no CI.
