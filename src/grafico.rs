//! assets/grafico.svg: wireframe da cena demo, gerado pelo próprio código.

use crate::nucleo::{cena_demo, fmt, resumir, wireframe_svg};

pub fn grafico_svg() -> String {
    let cena = cena_demo();
    let r = resumir(&cena);
    let svg = wireframe_svg(&cena, 820, 460, -32.0, 18.0,
                            "ARA 811 · cena demo em arame (backface culling)");
    let legenda = format!(
        "<text x=\"410\" y=\"438\" text-anchor=\"middle\" font-family=\"Georgia,serif\" \
         font-size=\"13\" fill=\"#6b4f2e\">{} objetos · {} vértices · {} faces · \
         volume {} · área {}</text>\n",
        r.objetos, r.vertices, r.faces, fmt(r.volume, 2), fmt(r.area, 2));
    svg.replace("</svg>", &format!("{}</svg>", legenda))
}
