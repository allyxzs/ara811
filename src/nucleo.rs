//! Núcleo do ARA 811 — Modelagem 3D local e determinística.
//!
//! Malhas (vértices/faces), primitivas, transformações com matrizes
//! próprias, OBJ import/export, volume/área/caixa envolvente, cena a
//! partir de descrição textual e projeção perspectiva wireframe com
//! remoção de faces ocultas (backface culling). Só stdlib, sem nuvem:
//! "a partir de texto" aqui é uma gramática simples e honesta, não IA.

use std::f64::consts::PI;

pub const VERSAO: &str = "1.0.0";

#[derive(Clone, Debug, PartialEq)]
pub struct Malha {
    pub nome: String,
    pub vertices: Vec<[f64; 3]>,
    pub faces: Vec<Vec<usize>>,
}

impl Malha {
    pub fn nova(nome: &str) -> Self {
        Malha { nome: nome.to_string(), vertices: Vec::new(), faces: Vec::new() }
    }

    pub fn triangulos(&self) -> Vec<[usize; 3]> {
        let mut saida = Vec::new();
        for face in &self.faces {
            for i in 1..face.len().saturating_sub(1) {
                saida.push([face[0], face[i], face[i + 1]]);
            }
        }
        saida
    }

    /// Volume pelo teorema da divergência (soma de tetraedros assinados).
    pub fn volume(&self) -> f64 {
        let mut soma = 0.0;
        for [a, b, c] in self.triangulos() {
            let (a, b, c) = (self.vertices[a], self.vertices[b], self.vertices[c]);
            soma += dot(a, cross(b, c)) / 6.0;
        }
        soma.abs()
    }

    pub fn area_superficie(&self) -> f64 {
        let mut soma = 0.0;
        for [a, b, c] in self.triangulos() {
            let (a, b, c) = (self.vertices[a], self.vertices[b], self.vertices[c]);
            soma += 0.5 * norma(cross(sub(b, a), sub(c, a)));
        }
        soma
    }

    pub fn caixa_envolvente(&self) -> ([f64; 3], [f64; 3]) {
        let mut min = [f64::INFINITY; 3];
        let mut max = [f64::NEG_INFINITY; 3];
        for v in &self.vertices {
            for i in 0..3 {
                min[i] = min[i].min(v[i]);
                max[i] = max[i].max(v[i]);
            }
        }
        (min, max)
    }

    pub fn transformar(&self, m: &Matriz) -> Malha {
        Malha {
            nome: self.nome.clone(),
            vertices: self.vertices.iter().map(|v| m.aplicar(*v)).collect(),
            faces: self.faces.clone(),
        }
    }

    pub fn fundir(&mut self, outra: &Malha) {
        let base = self.vertices.len();
        self.vertices.extend_from_slice(&outra.vertices);
        for face in &outra.faces {
            self.faces.push(face.iter().map(|i| i + base).collect());
        }
    }
}

pub fn sub(a: [f64; 3], b: [f64; 3]) -> [f64; 3] {
    [a[0] - b[0], a[1] - b[1], a[2] - b[2]]
}
pub fn cross(a: [f64; 3], b: [f64; 3]) -> [f64; 3] {
    [a[1] * b[2] - a[2] * b[1], a[2] * b[0] - a[0] * b[2], a[0] * b[1] - a[1] * b[0]]
}
pub fn dot(a: [f64; 3], b: [f64; 3]) -> f64 {
    a[0] * b[0] + a[1] * b[1] + a[2] * b[2]
}
pub fn norma(a: [f64; 3]) -> f64 {
    dot(a, a).sqrt()
}

// ------------------------------------------------------------------ matrizes
#[derive(Clone, Copy, Debug)]
pub struct Matriz(pub [[f64; 4]; 4]);

impl Matriz {
    pub fn identidade() -> Self {
        Matriz([[1.0, 0.0, 0.0, 0.0], [0.0, 1.0, 0.0, 0.0],
                [0.0, 0.0, 1.0, 0.0], [0.0, 0.0, 0.0, 1.0]])
    }
    pub fn translacao(x: f64, y: f64, z: f64) -> Self {
        let mut m = Self::identidade();
        m.0[0][3] = x; m.0[1][3] = y; m.0[2][3] = z;
        m
    }
    pub fn escala(x: f64, y: f64, z: f64) -> Self {
        let mut m = Self::identidade();
        m.0[0][0] = x; m.0[1][1] = y; m.0[2][2] = z;
        m
    }
    pub fn rotacao_x(graus: f64) -> Self {
        let (s, c) = graus.to_radians().sin_cos();
        Matriz([[1.0, 0.0, 0.0, 0.0], [0.0, c, -s, 0.0],
                [0.0, s, c, 0.0], [0.0, 0.0, 0.0, 1.0]])
    }
    pub fn rotacao_y(graus: f64) -> Self {
        let (s, c) = graus.to_radians().sin_cos();
        Matriz([[c, 0.0, s, 0.0], [0.0, 1.0, 0.0, 0.0],
                [-s, 0.0, c, 0.0], [0.0, 0.0, 0.0, 1.0]])
    }
    pub fn rotacao_z(graus: f64) -> Self {
        let (s, c) = graus.to_radians().sin_cos();
        Matriz([[c, -s, 0.0, 0.0], [s, c, 0.0, 0.0],
                [0.0, 0.0, 1.0, 0.0], [0.0, 0.0, 0.0, 1.0]])
    }
    /// self ∘ outra (aplica `outra` primeiro, depois `self`).
    pub fn multiplicar(&self, outra: &Matriz) -> Matriz {
        let mut r = [[0.0; 4]; 4];
        for i in 0..4 {
            for j in 0..4 {
                r[i][j] = (0..4).map(|k| self.0[i][k] * outra.0[k][j]).sum();
            }
        }
        Matriz(r)
    }
    pub fn aplicar(&self, v: [f64; 3]) -> [f64; 3] {
        let p = [v[0], v[1], v[2], 1.0];
        let mut r = [0.0; 3];
        for i in 0..3 {
            r[i] = (0..4).map(|k| self.0[i][k] * p[k]).sum();
        }
        r
    }
}

// ---------------------------------------------------------------- primitivas
fn positivo(nome: &str, v: f64) -> Result<f64, String> {
    if v > 0.0 { Ok(v) } else { Err(format!("{} precisa ser positivo (veio {})", nome, v)) }
}

pub fn caixa(largura: f64, altura: f64, profundidade: f64) -> Result<Malha, String> {
    let (x, y, z) = (positivo("largura", largura)? / 2.0,
                     positivo("altura", altura)? / 2.0,
                     positivo("profundidade", profundidade)? / 2.0);
    let mut m = Malha::nova("caixa");
    m.vertices = vec![
        [-x, -y, -z], [x, -y, -z], [x, y, -z], [-x, y, -z],
        [-x, -y, z], [x, -y, z], [x, y, z], [-x, y, z],
    ];
    m.faces = vec![
        vec![0, 3, 2, 1], vec![4, 5, 6, 7], vec![0, 1, 5, 4],
        vec![2, 3, 7, 6], vec![0, 4, 7, 3], vec![1, 2, 6, 5],
    ];
    Ok(m)
}

pub fn esfera(raio: f64, lat: usize, lon: usize) -> Result<Malha, String> {
    positivo("raio", raio)?;
    if lat < 2 || lon < 3 {
        return Err("esfera pede lat >= 2 e lon >= 3".into());
    }
    let mut m = Malha::nova("esfera");
    for i in 0..=lat {
        let phi = PI * i as f64 / lat as f64; // 0 = polo norte
        for j in 0..lon {
            let theta = 2.0 * PI * j as f64 / lon as f64;
            m.vertices.push([
                raio * phi.sin() * theta.cos(),
                raio * phi.cos(),
                raio * phi.sin() * theta.sin(),
            ]);
        }
    }
    for i in 0..lat {
        for j in 0..lon {
            let a = i * lon + j;
            let b = i * lon + (j + 1) % lon;
            let c = (i + 1) * lon + (j + 1) % lon;
            let d = (i + 1) * lon + j;
            m.faces.push(vec![a, b, c, d]);
        }
    }
    Ok(m)
}

pub fn cilindro(raio: f64, altura: f64, seg: usize) -> Result<Malha, String> {
    positivo("raio", raio)?;
    positivo("altura", altura)?;
    if seg < 3 { return Err("cilindro pede seg >= 3".into()); }
    let mut m = Malha::nova("cilindro");
    for i in 0..seg {
        let t = 2.0 * PI * i as f64 / seg as f64;
        m.vertices.push([raio * t.cos(), -altura / 2.0, raio * t.sin()]);
    }
    for i in 0..seg {
        let t = 2.0 * PI * i as f64 / seg as f64;
        m.vertices.push([raio * t.cos(), altura / 2.0, raio * t.sin()]);
    }
    let base = m.vertices.len();
    m.vertices.push([0.0, -altura / 2.0, 0.0]);
    let topo = m.vertices.len();
    m.vertices.push([0.0, altura / 2.0, 0.0]);
    for i in 0..seg {
        let j = (i + 1) % seg;
        m.faces.push(vec![i, seg + i, seg + j, j]);
        m.faces.push(vec![base, i, j]);
        m.faces.push(vec![topo, seg + j, seg + i]);
    }
    Ok(m)
}

pub fn cone(raio: f64, altura: f64, seg: usize) -> Result<Malha, String> {
    positivo("raio", raio)?;
    positivo("altura", altura)?;
    if seg < 3 { return Err("cone pede seg >= 3".into()); }
    let mut m = Malha::nova("cone");
    for i in 0..seg {
        let t = 2.0 * PI * i as f64 / seg as f64;
        m.vertices.push([raio * t.cos(), -altura / 2.0, raio * t.sin()]);
    }
    let apice = m.vertices.len();
    m.vertices.push([0.0, altura / 2.0, 0.0]);
    let base = m.vertices.len();
    m.vertices.push([0.0, -altura / 2.0, 0.0]);
    for i in 0..seg {
        let j = (i + 1) % seg;
        m.faces.push(vec![i, apice, j]);
        m.faces.push(vec![base, i, j]);
    }
    Ok(m)
}

pub fn toro(raio: f64, tubo: f64, seg_maior: usize, seg_menor: usize)
    -> Result<Malha, String> {
    positivo("raio", raio)?;
    positivo("tubo", tubo)?;
    if seg_maior < 3 || seg_menor < 3 {
        return Err("toro pede segmentos >= 3".into());
    }
    let mut m = Malha::nova("toro");
    for i in 0..seg_maior {
        let u = 2.0 * PI * i as f64 / seg_maior as f64;
        for j in 0..seg_menor {
            let v = 2.0 * PI * j as f64 / seg_menor as f64;
            let r = raio + tubo * v.cos();
            m.vertices.push([r * u.cos(), tubo * v.sin(), r * u.sin()]);
        }
    }
    for i in 0..seg_maior {
        for j in 0..seg_menor {
            let a = i * seg_menor + j;
            let b = ((i + 1) % seg_maior) * seg_menor + j;
            let c = ((i + 1) % seg_maior) * seg_menor + (j + 1) % seg_menor;
            let d = i * seg_menor + (j + 1) % seg_menor;
            m.faces.push(vec![a, d, c, b]);
        }
    }
    Ok(m)
}

pub fn piramide(base: f64, altura: f64) -> Result<Malha, String> {
    let b = positivo("base", base)? / 2.0;
    positivo("altura", altura)?;
    let mut m = Malha::nova("piramide");
    m.vertices = vec![
        [-b, -altura / 2.0, -b], [b, -altura / 2.0, -b],
        [b, -altura / 2.0, b], [-b, -altura / 2.0, b],
        [0.0, altura / 2.0, 0.0],
    ];
    m.faces = vec![
        vec![0, 1, 2, 3], vec![0, 4, 1], vec![1, 4, 2],
        vec![2, 4, 3], vec![3, 4, 0],
    ];
    Ok(m)
}

pub fn primitiva(nome: &str, p: &dyn Fn(&str, f64) -> f64) -> Result<Malha, String> {
    match nome {
        "caixa" => caixa(p("largura", 2.0), p("altura", 2.0), p("profundidade", 2.0)),
        "esfera" => esfera(p("raio", 1.0), p("lat", 12.0) as usize, p("lon", 18.0) as usize),
        "cilindro" => cilindro(p("raio", 1.0), p("altura", 2.0), p("seg", 24.0) as usize),
        "cone" => cone(p("raio", 1.0), p("altura", 2.0), p("seg", 24.0) as usize),
        "toro" => toro(p("raio", 1.0), p("tubo", 0.35),
                       p("seg", 28.0) as usize, p("segmenor", 14.0) as usize),
        "piramide" | "pirâmide" => piramide(p("base", 2.0), p("altura", 2.0)),
        outro => Err(format!(
            "primitiva desconhecida: {} (caixa, esfera, cilindro, cone, toro, piramide)",
            outro)),
    }
}

// ----------------------------------------------------------------------- OBJ
pub fn exportar_obj(malhas: &[Malha]) -> String {
    let mut s = String::from("# ARA 811 Modelagem 3D — exportação OBJ local\n");
    let mut base = 0usize;
    for m in malhas {
        s.push_str(&format!("o {}\n", m.nome));
        for v in &m.vertices {
            s.push_str(&format!("v {:.6} {:.6} {:.6}\n", v[0], v[1], v[2]));
        }
        for face in &m.faces {
            let idx: Vec<String> = face.iter().map(|i| (i + base + 1).to_string()).collect();
            s.push_str(&format!("f {}\n", idx.join(" ")));
        }
        base += m.vertices.len();
    }
    s
}

pub fn importar_obj(texto: &str) -> Result<Malha, String> {
    let mut m = Malha::nova("importada");
    for (n, linha) in texto.lines().enumerate() {
        let partes: Vec<&str> = linha.split_whitespace().collect();
        if partes.is_empty() { continue; }
        match partes[0] {
            "v" => {
                if partes.len() < 4 {
                    return Err(format!("linha {}: vértice incompleto", n + 1));
                }
                let mut v = [0.0; 3];
                for i in 0..3 {
                    v[i] = partes[i + 1].parse()
                        .map_err(|_| format!("linha {}: número inválido", n + 1))?;
                }
                m.vertices.push(v);
            }
            "f" => {
                let mut face = Vec::new();
                for tok in &partes[1..] {
                    let bruto: i64 = tok.split('/').next().unwrap_or("")
                        .parse().map_err(|_| format!("linha {}: índice inválido", n + 1))?;
                    let idx = if bruto > 0 {
                        (bruto - 1) as usize
                    } else if bruto < 0 {
                        (m.vertices.len() as i64 + bruto) as usize
                    } else {
                        return Err(format!("linha {}: índice 0 não existe em OBJ", n + 1));
                    };
                    if idx >= m.vertices.len() {
                        return Err(format!("linha {}: vértice {} não existe", n + 1, bruto));
                    }
                    face.push(idx);
                }
                if face.len() < 3 {
                    return Err(format!("linha {}: face com menos de 3 vértices", n + 1));
                }
                m.faces.push(face);
            }
            "o" if partes.len() > 1 && m.vertices.is_empty() => {
                m.nome = partes[1..].join(" ");
            }
            _ => {}
        }
    }
    if m.vertices.is_empty() || m.faces.is_empty() {
        return Err("OBJ sem vértices ou sem faces".into());
    }
    Ok(m)
}

// ------------------------------------------------- cena por descrição textual
/// Gramática: uma primitiva por linha.
/// `esfera em 0,1,0 raio 2` · `caixa em 0,0,0 largura 6 altura 1 profundidade 4`
/// `toro em -0.2,0.4,1.2 raio 0.9 tubo 0.3 gira x 70` · `cone ... escala 1.5`
pub fn cena_de_texto(texto: &str) -> Result<Vec<Malha>, String> {
    let mut cena = Vec::new();
    for (n, linha) in texto.lines().enumerate() {
        let linha = linha.split('#').next().unwrap_or("").trim();
        if linha.is_empty() { continue; }
        let tokens: Vec<&str> = linha.split_whitespace().collect();
        let nome = tokens[0].to_lowercase();
        let mut pos = [0.0; 3];
        let mut params: Vec<(String, f64)> = Vec::new();
        let mut rot: Vec<(char, f64)> = Vec::new();
        let mut escala = 1.0;
        let mut i = 1;
        let numero = |s: &str| -> Result<f64, String> {
            s.replace(',', ".").parse::<f64>()
                .map_err(|_| format!("linha {}: número inválido: {}", n + 1, s))
        };
        while i < tokens.len() {
            match tokens[i] {
                "em" => {
                    let bruto = tokens.get(i + 1)
                        .ok_or_else(|| format!("linha {}: 'em' pede x,y,z", n + 1))?;
                    let partes: Vec<&str> = bruto.split(',').collect();
                    if partes.len() != 3 {
                        return Err(format!("linha {}: posição precisa ser x,y,z", n + 1));
                    }
                    for k in 0..3 {
                        pos[k] = partes[k].parse()
                            .map_err(|_| format!("linha {}: posição inválida", n + 1))?;
                    }
                    i += 2;
                }
                "gira" => {
                    let eixo = tokens.get(i + 1).and_then(|s| s.chars().next())
                        .ok_or_else(|| format!("linha {}: 'gira' pede eixo e graus", n + 1))?;
                    let graus = numero(tokens.get(i + 2)
                        .ok_or_else(|| format!("linha {}: 'gira' pede graus", n + 1))?)?;
                    if !"xyz".contains(eixo) {
                        return Err(format!("linha {}: eixo precisa ser x, y ou z", n + 1));
                    }
                    rot.push((eixo, graus));
                    i += 3;
                }
                "escala" => {
                    escala = numero(tokens.get(i + 1)
                        .ok_or_else(|| format!("linha {}: 'escala' pede um número", n + 1))?)?;
                    i += 2;
                }
                chave => {
                    let valor = numero(tokens.get(i + 1)
                        .ok_or_else(|| format!("linha {}: '{}' pede um número", n + 1, chave))?)?;
                    params.push((chave.to_string(), valor));
                    i += 2;
                }
            }
        }
        let busca = |chave: &str, padrao: f64| {
            params.iter().find(|(k, _)| k == chave).map(|(_, v)| *v).unwrap_or(padrao)
        };
        let malha = primitiva(&nome, &busca)
            .map_err(|e| format!("linha {}: {}", n + 1, e))?;
        let mut m = Matriz::translacao(pos[0], pos[1], pos[2]);
        for (eixo, graus) in rot {
            let r = match eixo {
                'x' => Matriz::rotacao_x(graus),
                'y' => Matriz::rotacao_y(graus),
                _ => Matriz::rotacao_z(graus),
            };
            m = m.multiplicar(&r);
        }
        m = m.multiplicar(&Matriz::escala(escala, escala, escala));
        cena.push(malha.transformar(&m));
    }
    if cena.is_empty() {
        return Err("cena vazia: descreva ao menos uma primitiva".into());
    }
    Ok(cena)
}

pub const CENA_DEMO: &str = "\
caixa em 0,-1.1,0 largura 6.4 altura 0.8 profundidade 4.4
esfera em -1.7,0.5,0 raio 1.2
cilindro em 1.9,0.3,0 raio 0.7 altura 2
cone em 0.1,0.2,-0.9 raio 0.85 altura 1.8
toro em -0.1,0.6,1.3 raio 0.85 tubo 0.3 gira x 65
piramide em 2.7,-0.1,1.2 base 1.3 altura 1.5 gira y 25
";

pub fn cena_demo() -> Vec<Malha> {
    cena_de_texto(CENA_DEMO).expect("cena demo válida")
}

#[derive(Clone, Debug)]
pub struct Resumo {
    pub objetos: usize,
    pub vertices: usize,
    pub faces: usize,
    pub triangulos: usize,
    pub volume: f64,
    pub area: f64,
    pub min: [f64; 3],
    pub max: [f64; 3],
}

pub fn resumir(cena: &[Malha]) -> Resumo {
    let mut r = Resumo {
        objetos: cena.len(), vertices: 0, faces: 0, triangulos: 0,
        volume: 0.0, area: 0.0,
        min: [f64::INFINITY; 3], max: [f64::NEG_INFINITY; 3],
    };
    for m in cena {
        r.vertices += m.vertices.len();
        r.faces += m.faces.len();
        r.triangulos += m.triangulos().len();
        r.volume += m.volume();
        r.area += m.area_superficie();
        let (min, max) = m.caixa_envolvente();
        for i in 0..3 {
            r.min[i] = r.min[i].min(min[i]);
            r.max[i] = r.max[i].max(max[i]);
        }
    }
    r
}

// ------------------------------------------------- projeção wireframe (SVG)
/// Projeta a cena com câmera orbital (azimute/elevação em graus) e
/// perspectiva simples; faces de costas (normal apontando para longe da
/// câmera) são removidas — backface culling — e as restantes são
/// desenhadas da mais distante para a mais perto (painter).
pub fn wireframe_svg(cena: &[Malha], largura: u32, altura: u32,
                     azimute: f64, elevacao: f64, titulo: &str) -> String {
    let rot = Matriz::rotacao_x(elevacao).multiplicar(&Matriz::rotacao_y(azimute));
    let resumo = resumir(cena);
    let centro = [
        (resumo.min[0] + resumo.max[0]) / 2.0,
        (resumo.min[1] + resumo.max[1]) / 2.0,
        (resumo.min[2] + resumo.max[2]) / 2.0,
    ];
    let raio_cena = (0..3).map(|i| (resumo.max[i] - resumo.min[i]) / 2.0)
        .fold(0.5f64, f64::max);
    let distancia = raio_cena * 4.0;
    let escala = (largura.min(altura) as f64 * 0.42) / raio_cena;
    let projetar = |v: [f64; 3]| -> (f64, f64, f64) {
        let p = rot.aplicar(sub(v, centro));
        let f = distancia / (distancia - p[2]);
        (largura as f64 / 2.0 + p[0] * escala * f,
         altura as f64 / 2.0 - p[1] * escala * f, p[2])
    };
    struct FaceProj { pontos: Vec<(f64, f64)>, profundidade: f64, objeto: usize }
    let mut faces: Vec<FaceProj> = Vec::new();
    for (oi, m) in cena.iter().enumerate() {
        let girados: Vec<[f64; 3]> = m.vertices.iter()
            .map(|v| rot.aplicar(sub(*v, centro))).collect();
        for face in &m.faces {
            if face.len() < 3 { continue; }
            let (a, b, c) = (girados[face[0]], girados[face[1]], girados[face[2]]);
            let normal = cross(sub(b, a), sub(c, a));
            if normal[2] <= 0.0 { continue; } // de costas para a câmera
            let pontos: Vec<(f64, f64)> = face.iter()
                .map(|&i| { let (x, y, _) = projetar(m.vertices[i]); (x, y) })
                .collect();
            let profundidade = face.iter().map(|&i| girados[i][2]).sum::<f64>()
                / face.len() as f64;
            faces.push(FaceProj { pontos, profundidade, objeto: oi });
        }
    }
    faces.sort_by(|a, b| a.profundidade.partial_cmp(&b.profundidade).unwrap());
    let cores = ["#b08968", "#7f5539", "#a3b18a", "#588157",
                 "#e0a458", "#bc6c25", "#dda15e", "#606c38"];
    let mut s = format!(
        "<svg xmlns=\"http://www.w3.org/2000/svg\" width=\"{}\" height=\"{}\" \
         viewBox=\"0 0 {} {}\">\n<rect width=\"{}\" height=\"{}\" fill=\"#f3ead8\"/>\n",
        largura, altura, largura, altura, largura, altura);
    if !titulo.is_empty() {
        s.push_str(&format!(
            "<text x=\"{}\" y=\"30\" text-anchor=\"middle\" font-family=\"Georgia,serif\" \
             font-size=\"17\" fill=\"#43301d\">{}</text>\n", largura / 2, titulo));
    }
    for f in &faces {
        let pontos: Vec<String> = f.pontos.iter()
            .map(|(x, y)| format!("{:.1},{:.1}", x, y)).collect();
        s.push_str(&format!(
            "<polygon points=\"{}\" fill=\"{}33\" stroke=\"{}\" stroke-width=\"1\"/>\n",
            pontos.join(" "), cores[f.objeto % cores.len()], cores[f.objeto % cores.len()]));
    }
    s.push_str("</svg>\n");
    s
}

pub fn fmt(v: f64, casas: usize) -> String {
    format!("{:.*}", casas, v).replace('.', ",")
}
