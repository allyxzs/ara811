//! CLI do ARA 811 · Modelagem 3D: demo, grafico, serve, gerar, cena.

use std::process::ExitCode;

use ara811::grafico::grafico_svg;
use ara811::nucleo::{
    cena_de_texto, cena_demo, exportar_obj, fmt, importar_obj, primitiva, resumir,
    wireframe_svg, Malha, CENA_DEMO, VERSAO,
};
use ara811::web::{servir, PORTA_PADRAO};

const AJUDA: &str = "\
ARA 811 · Modelagem 3D — objetos e cenas 3D a partir de texto, na bancada local
Primitivas e malhas determinísticas (caixa, esfera, cilindro, cone, toro,
piramide), transformações, OBJ, volume/área e wireframe com backface
culling. Sem IA de nuvem: a descrição é uma gramática simples, uma
primitiva por linha. Nada sai da sua máquina.

Uso:
  ara811 demo                        cena demo fixa (6 objetos) e suas medidas
  ara811 gerar <primitiva> [k v...]  OBJ da primitiva (ex.: gerar esfera raio 2)
  ara811 cena [arquivo]              medidas da cena descrita no arquivo
  ara811 cena --texto \"esfera em 0,1,0 raio 2\"
  ara811 cena arquivo --obj s.obj --svg s.svg
  ara811 grafico [caminho]           wireframe SVG da demo (padrão: assets/grafico.svg)
  ara811 serve [porta]               bancada em http://127.0.0.1:8110
  ara811 --version | help

Gramática da cena (uma primitiva por linha):
  esfera em 0,1,0 raio 2
  caixa em 0,-1,0 largura 6 altura 1 profundidade 4
  toro em -0.2,0.4,1.2 raio 0.9 tubo 0.3 gira x 65
  cone raio 0.8 altura 1.8 escala 1.5";

fn relatorio(cena: &[Malha]) -> String {
    let r = resumir(cena);
    let mut s = String::new();
    for m in cena {
        s.push_str(&format!(
            "  {:<9} {:>4} vértices · {:>4} faces · volume {} · área {}\n",
            m.nome, m.vertices.len(), m.faces.len(),
            fmt(m.volume(), 3), fmt(m.area_superficie(), 3)));
    }
    s.push_str(&format!(
        "{} objetos · {} vértices · {} faces ({} triângulos)\n\
         volume total {} · área total {}\n\
         caixa envolvente: ({}, {}, {}) → ({}, {}, {})\n",
        r.objetos, r.vertices, r.faces, r.triangulos,
        fmt(r.volume, 3), fmt(r.area, 3),
        fmt(r.min[0], 2), fmt(r.min[1], 2), fmt(r.min[2], 2),
        fmt(r.max[0], 2), fmt(r.max[1], 2), fmt(r.max[2], 2)));
    s
}

fn main() -> ExitCode {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let comando = args.first().map(|s| s.as_str()).unwrap_or("help");
    match comando {
        "demo" => {
            println!("ARA 811 · Modelagem 3D — cena demo (offline)");
            print!("{}", relatorio(&cena_demo()));
            ExitCode::SUCCESS
        }
        "--version" | "versao" => {
            println!("ara811 {}", VERSAO);
            ExitCode::SUCCESS
        }
        "grafico" => {
            let caminho = args.get(1).cloned()
                .unwrap_or_else(|| "assets/grafico.svg".to_string());
            match std::fs::write(&caminho, grafico_svg()) {
                Ok(()) => { println!("gráfico gravado em {}", caminho); ExitCode::SUCCESS }
                Err(e) => {
                    eprintln!("não consegui gravar {}: {}", caminho, e);
                    ExitCode::from(2)
                }
            }
        }
        "gerar" => gerar(&args[1..]),
        "cena" => cena(&args[1..]),
        "importar" => match args.get(1) {
            Some(caminho) => match std::fs::read_to_string(caminho)
                .map_err(|e| e.to_string())
                .and_then(|t| importar_obj(&t)) {
                Ok(m) => {
                    println!("OBJ importado de {}", caminho);
                    print!("{}", relatorio(&[m]));
                    ExitCode::SUCCESS
                }
                Err(e) => { eprintln!("erro: {}", e); ExitCode::from(2) }
            },
            None => { eprintln!("uso: ara811 importar arquivo.obj"); ExitCode::from(2) }
        },
        "serve" => {
            let porta = match args.get(1) {
                None => PORTA_PADRAO,
                Some(p) => match p.parse::<u16>() {
                    Ok(p) => p,
                    Err(_) => {
                        eprintln!("porta inválida: {} (padrão {})", p, PORTA_PADRAO);
                        return ExitCode::from(2);
                    }
                },
            };
            match servir(porta) {
                Ok(()) => ExitCode::SUCCESS,
                Err(e) => {
                    eprintln!("não consegui abrir a bancada em 127.0.0.1:{}: {}", porta, e);
                    ExitCode::from(2)
                }
            }
        }
        "help" | "--help" | "-h" => { println!("{}", AJUDA); ExitCode::SUCCESS }
        outro => {
            eprintln!("comando desconhecido: {}\n\n{}", outro, AJUDA);
            ExitCode::from(2)
        }
    }
}

fn pares(args: &[String]) -> Result<Vec<(String, String)>, String> {
    let mut saida = Vec::new();
    let mut i = 0;
    while i < args.len() {
        let valor = args.get(i + 1)
            .ok_or_else(|| format!("'{}' pede um valor", args[i]))?;
        saida.push((args[i].clone(), valor.clone()));
        i += 2;
    }
    Ok(saida)
}

fn gerar(args: &[String]) -> ExitCode {
    let nome = match args.first() {
        Some(n) => n.to_lowercase(),
        None => {
            eprintln!("uso: ara811 gerar <caixa|esfera|cilindro|cone|toro|piramide> [chave valor...]");
            return ExitCode::from(2);
        }
    };
    let params = match pares(&args[1..]) {
        Ok(p) => p,
        Err(e) => { eprintln!("erro: {}", e); return ExitCode::from(2); }
    };
    let busca = |chave: &str, padrao: f64| {
        params.iter().find(|(k, _)| k == chave)
            .and_then(|(_, v)| v.replace(',', ".").parse().ok())
            .unwrap_or(padrao)
    };
    match primitiva(&nome, &busca) {
        Ok(m) => { print!("{}", exportar_obj(&[m])); ExitCode::SUCCESS }
        Err(e) => { eprintln!("erro: {}", e); ExitCode::from(2) }
    }
}

fn cena(args: &[String]) -> ExitCode {
    let mut texto: Option<String> = None;
    let mut arquivo: Option<String> = None;
    let mut obj: Option<String> = None;
    let mut svg: Option<String> = None;
    let mut i = 0;
    while i < args.len() {
        match args[i].as_str() {
            "--texto" => { texto = args.get(i + 1).cloned(); i += 2; }
            "--obj" => { obj = args.get(i + 1).cloned(); i += 2; }
            "--svg" => { svg = args.get(i + 1).cloned(); i += 2; }
            outro => { arquivo = Some(outro.to_string()); i += 1; }
        }
    }
    let descricao = if let Some(t) = texto {
        t
    } else if let Some(a) = arquivo {
        match std::fs::read_to_string(&a) {
            Ok(t) => t,
            Err(e) => {
                eprintln!("não consegui ler {}: {}", a, e);
                return ExitCode::from(2);
            }
        }
    } else {
        CENA_DEMO.to_string()
    };
    match cena_de_texto(&descricao) {
        Ok(cena) => {
            print!("{}", relatorio(&cena));
            if let Some(caminho) = obj {
                if let Err(e) = std::fs::write(&caminho, exportar_obj(&cena)) {
                    eprintln!("não consegui gravar {}: {}", caminho, e);
                    return ExitCode::from(2);
                }
                println!("OBJ gravado em {}", caminho);
            }
            if let Some(caminho) = svg {
                let desenho = wireframe_svg(&cena, 820, 460, -32.0, 18.0,
                                            "ARA 811 · cena em arame");
                if let Err(e) = std::fs::write(&caminho, desenho) {
                    eprintln!("não consegui gravar {}: {}", caminho, e);
                    return ExitCode::from(2);
                }
                println!("SVG gravado em {}", caminho);
            }
            ExitCode::SUCCESS
        }
        Err(e) => { eprintln!("cena recusada: {}", e); ExitCode::from(2) }
    }
}
