use std::io::{Read, Write};
use std::net::TcpStream;

use ara811::grafico::grafico_svg;
use ara811::json;
use ara811::nucleo::*;
use ara811::web::demo_json;

fn perto(a: f64, b: f64, tol: f64) -> bool {
    (a - b).abs() < tol
}

#[test]
fn caixa_volume_area_exatos() {
    let m = caixa(2.0, 3.0, 4.0).unwrap();
    assert_eq!(m.vertices.len(), 8);
    assert_eq!(m.faces.len(), 6);
    assert!(perto(m.volume(), 24.0, 1e-9));
    assert!(perto(m.area_superficie(), 52.0, 1e-9));
    let (min, max) = m.caixa_envolvente();
    assert_eq!(min, [-1.0, -1.5, -2.0]);
    assert_eq!(max, [1.0, 1.5, 2.0]);
}

#[test]
fn esfera_aproxima_o_analitico() {
    let m = esfera(1.0, 24, 36).unwrap();
    assert!(perto(m.volume(), 4.18879, 0.05), "volume {}", m.volume());
    assert!(perto(m.area_superficie(), 12.56637, 0.15));
}

#[test]
fn cilindro_cone_toro_piramide() {
    let c = cilindro(1.0, 2.0, 48).unwrap();
    assert!(perto(c.volume(), std::f64::consts::PI * 2.0, 0.05));
    let cone_m = cone(1.0, 3.0, 48).unwrap();
    assert!(perto(cone_m.volume(), std::f64::consts::PI, 0.05));
    let t = toro(2.0, 0.5, 48, 24).unwrap();
    let esperado = 2.0 * std::f64::consts::PI.powi(2) * 2.0 * 0.25;
    assert!(perto(t.volume(), esperado, 0.15), "{} vs {}", t.volume(), esperado);
    let p = piramide(2.0, 3.0).unwrap();
    assert!(perto(p.volume(), 4.0, 1e-9));
}

#[test]
fn primitivas_invalidas() {
    assert!(caixa(0.0, 1.0, 1.0).is_err());
    assert!(esfera(-1.0, 8, 8).is_err());
    assert!(primitiva("dragao", &|_, p| p).is_err());
}

#[test]
fn transformacoes() {
    let m = caixa(2.0, 2.0, 2.0).unwrap()
        .transformar(&Matriz::translacao(10.0, 0.0, 0.0));
    let (min, max) = m.caixa_envolvente();
    assert_eq!((min[0], max[0]), (9.0, 11.0));
    // girar 90° em Y troca largura e profundidade
    let g = caixa(4.0, 2.0, 2.0).unwrap()
        .transformar(&Matriz::rotacao_y(90.0));
    let (min, max) = g.caixa_envolvente();
    assert!(perto(max[0] - min[0], 2.0, 1e-9));
    assert!(perto(max[2] - min[2], 4.0, 1e-9));
    // escala dobra o volume 8x; composição: translação ∘ escala
    let e = caixa(1.0, 1.0, 1.0).unwrap().transformar(
        &Matriz::translacao(5.0, 0.0, 0.0)
            .multiplicar(&Matriz::escala(2.0, 2.0, 2.0)));
    assert!(perto(e.volume(), 8.0, 1e-9));
    assert!(perto(e.caixa_envolvente().0[0], 4.0, 1e-9));
}

#[test]
fn obj_roundtrip() {
    let cena = cena_demo();
    let texto = exportar_obj(&cena);
    assert!(texto.contains("o caixa"));
    let importada = importar_obj(&texto).unwrap();
    let r = resumir(&cena);
    assert_eq!(importada.vertices.len(), r.vertices);
    assert_eq!(importada.faces.len(), r.faces);
    assert!(perto(importada.volume(), r.volume, 0.01));
    // índices negativos e f a/b/c
    let m = importar_obj("v 0 0 0\nv 1 0 0\nv 0 1 0\nf -3/1 -2/2 -1/3\n").unwrap();
    assert_eq!(m.faces, vec![vec![0, 1, 2]]);
    assert!(importar_obj("v 0 0\n").is_err());
    assert!(importar_obj("nada aqui\n").is_err());
}

#[test]
fn cena_por_texto() {
    let cena = cena_de_texto("esfera em 0,1,0 raio 2\ncaixa largura 6 altura 1 profundidade 4\n")
        .unwrap();
    assert_eq!(cena.len(), 2);
    assert_eq!(cena[0].nome, "esfera");
    let (min, max) = cena[0].caixa_envolvente();
    assert!(perto(min[1], -1.0, 1e-9) && perto(max[1], 3.0, 1e-9));
    assert!(cena_de_texto("dragao raio 2").is_err());
    assert!(cena_de_texto("esfera em 0,1 raio 2").is_err());
    assert!(cena_de_texto("").is_err());
    assert!(cena_de_texto("toro gira w 30").is_err());
}

#[test]
fn demo_valores_fixos() {
    let r = resumir(&cena_demo());
    assert_eq!(r.objetos, 6);
    assert_eq!(r.vertices, 715);
    assert_eq!(r.faces, 739);
    assert_eq!(r.triangulos, 1378);
    assert!(perto(r.volume, 36.182, 0.01), "volume {}", r.volume);
    assert!(perto(r.area, 126.581, 0.01), "área {}", r.area);
    // determinística
    assert_eq!(resumir(&cena_demo()).volume, r.volume);
    let d = demo_json();
    assert!(d.contains("\"vertices\":715"));
    assert_eq!(json::campo_texto("{\"descricao\":\"esfera\\ncaixa\"}", "descricao")
               .unwrap(), "esfera\ncaixa");
}

#[test]
fn wireframe_e_grafico() {
    let svg = wireframe_svg(&cena_demo(), 820, 460, -32.0, 18.0, "teste");
    assert!(svg.starts_with("<svg"));
    assert!(svg.contains("<polygon"));
    // backface culling: menos polígonos que faces
    let desenhadas = svg.matches("<polygon").count();
    assert!(desenhadas < 739, "desenhou {}", desenhadas);
    assert!(desenhadas > 100);
    let g = grafico_svg();
    assert_eq!(g, grafico_svg());
    let asset = std::fs::read_to_string(
        concat!(env!("CARGO_MANIFEST_DIR"), "/assets/grafico.svg")).unwrap();
    assert_eq!(g, asset);
}

#[test]
fn servidor_health_demo_e_cena() {
    // sobe o servidor real numa porta livre, via binário compilado pelo cargo test
    let porta = 18110u16;
    let mut filho = std::process::Command::new(env!("CARGO_BIN_EXE_ara811"))
        .args(["serve", &porta.to_string()])
        .stdout(std::process::Stdio::null())
        .spawn()
        .expect("subir servidor");
    let pedir = |requisicao: &str| -> String {
        for _ in 0..50 {
            if let Ok(mut s) = TcpStream::connect(("127.0.0.1", porta)) {
                s.write_all(requisicao.as_bytes()).unwrap();
                let mut resposta = String::new();
                s.read_to_string(&mut resposta).unwrap();
                return resposta;
            }
            std::thread::sleep(std::time::Duration::from_millis(100));
        }
        panic!("servidor não respondeu");
    };
    let health = pedir("GET /api/health HTTP/1.1\r\nHost: x\r\n\r\n");
    assert!(health.contains("200") && health.contains("\"ok\":true"), "{}", health);
    let pagina = pedir("GET / HTTP/1.1\r\nHost: x\r\n\r\n");
    assert!(pagina.contains("BANCADA DE ESCULTURA"));
    let corpo = "{\"descricao\":\"esfera em 0,1,0 raio 2\"}";
    let cena = pedir(&format!(
        "POST /api/cena HTTP/1.1\r\nHost: x\r\nContent-Length: {}\r\n\r\n{}",
        corpo.len(), corpo));
    assert!(cena.contains("200") && cena.contains("\"objetos\":1"), "{}", &cena[..200]);
    let erro = pedir("GET /nada HTTP/1.1\r\nHost: x\r\n\r\n");
    assert!(erro.contains("404"));
    filho.kill().unwrap();
    let _ = filho.wait();
}
