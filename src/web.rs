//! A bancada de escultura: torno, ferramentas e o modelo em arame que
//! gira com o arrastar do mouse (canvas). Servidor só em 127.0.0.1.

use std::io::{Read, Write};
use std::net::TcpListener;

use crate::grafico::grafico_svg;
use crate::json;
use crate::nucleo::{cena_de_texto, cena_demo, exportar_obj, resumir, Malha, CENA_DEMO};

pub const PORTA_PADRAO: u16 = 8110;

pub fn cena_json(cena: &[Malha]) -> String {
    let r = resumir(cena);
    let objetos: Vec<String> = cena.iter().map(|m| {
        let vertices: Vec<String> = m.vertices.iter()
            .map(|v| format!("[{:.4},{:.4},{:.4}]", v[0], v[1], v[2])).collect();
        let faces: Vec<String> = m.faces.iter()
            .map(|f| format!("[{}]", f.iter().map(|i| i.to_string())
                             .collect::<Vec<_>>().join(","))).collect();
        format!("{{\"nome\":{},\"vertices\":[{}],\"faces\":[{}],\
                 \"volume\":{:.4},\"area\":{:.4}}}",
                json::texto(&m.nome), vertices.join(","), faces.join(","),
                m.volume(), m.area_superficie())
    }).collect();
    format!("{{\"objetos\":[{}],\"resumo\":{{\"objetos\":{},\"vertices\":{},\
             \"faces\":{},\"triangulos\":{},\"volume\":{:.4},\"area\":{:.4},\
             \"min\":[{:.3},{:.3},{:.3}],\"max\":[{:.3},{:.3},{:.3}]}}}}",
            objetos.join(","), r.objetos, r.vertices, r.faces, r.triangulos,
            r.volume, r.area, r.min[0], r.min[1], r.min[2],
            r.max[0], r.max[1], r.max[2])
}

pub fn demo_json() -> String {
    let cena = cena_demo();
    format!("{{\"agente\":\"ARA 811 Modelagem 3D\",\"descricao\":{},\"cena\":{}}}",
            json::texto(CENA_DEMO), cena_json(&cena))
}

const PAGINA: &str = r#"<!DOCTYPE html>
<html lang="pt-BR"><head><meta charset="utf-8">
<meta name="viewport" content="width=device-width, initial-scale=1">
<title>ARA 811 · Modelagem 3D — bancada de escultura</title>
<style>
*{box-sizing:border-box} body{margin:0;padding:20px;color:#43301d;
 font-family:Georgia,'Times New Roman',serif;
 background:repeating-linear-gradient(90deg,#e7dcc3 0 46px,#e0d2b2 46px 48px)}
.bancada{max-width:1040px;margin:auto;background:linear-gradient(180deg,#a97c50,#8a6238);
 border:4px solid #5d3f22;border-radius:10px;padding:16px 20px 20px;
 box-shadow:0 16px 44px #0006,inset 0 2px 0 #c99a68}
h1{margin:0;text-align:center;color:#fdf6e3;letter-spacing:.22em;font-size:21px;
 text-shadow:0 2px 0 #5d3f22}
.sub{text-align:center;color:#f0dfbc;font-style:italic;margin:4px 0 12px}
.palco{display:flex;gap:16px;align-items:stretch}
@media(max-width:780px){.palco{flex-direction:column}.ferramentas{display:none}}
.torno{flex:1;background:#f3ead8;border:3px solid #5d3f22;border-radius:50%/12px;
 padding:10px;text-align:center;box-shadow:inset 0 0 34px #b0896855}
canvas{width:100%;max-width:620px;height:auto;cursor:grab;touch-action:none}
canvas:active{cursor:grabbing}
.base{height:16px;margin:2px 60px 0;background:linear-gradient(180deg,#6b4f2e,#43301d);
 border-radius:50%}
.ferramentas{width:92px;flex:none;background:#7a5636;border:3px solid #5d3f22;
 border-radius:8px;color:#f0dfbc;text-align:center;padding:10px 4px;font-size:12px}
.ferramentas div{font-size:30px;line-height:1.5}
.papel{margin-top:14px;background:#fdf6e3;border:1px solid #b08968;padding:12px 14px;
 box-shadow:0 3px 9px #0004;transform:rotate(-.3deg)}
.papel h2{margin:0 0 6px;font-size:14px;letter-spacing:.18em;text-transform:uppercase;
 color:#7f5539}
textarea{width:100%;height:118px;background:#fffdf4;border:1px dashed #b08968;
 font-family:ui-monospace,Menlo,monospace;font-size:13px;padding:8px;color:#43301d}
button{background:#7f5539;color:#fdf6e3;border:0;border-radius:4px;padding:8px 14px;
 font-family:inherit;cursor:pointer;box-shadow:0 2px 0 #43301d}
button:active{transform:translateY(2px);box-shadow:none}
#placar{font-style:italic;color:#6b4f2e;margin-left:10px}
</style></head><body>
<div class="bancada">
 <h1>BANCADA DE ESCULTURA · ARA 811</h1>
 <p class="sub">Modelagem 3D — objetos e cenas a partir de texto, em arame e argila</p>
 <div class="palco">
  <div class="torno">
   <canvas id="modelo" width="620" height="400" aria-label="modelo 3D em arame; arraste para girar"></canvas>
   <div class="base"></div>
   <p style="margin:8px 0 2px;font-style:italic;color:#7f5539">arraste para girar o torno</p>
  </div>
  <aside class="ferramentas">
   <div>🗜️</div>torno<div>✂️</div>arame<div>🪵</div>modelador
   <div>📐</div>esquadro<div>🧱</div>argila
  </aside>
 </div>
 <section class="papel">
  <h2>Descrição da cena (uma primitiva por linha)</h2>
  <textarea id="descricao"></textarea>
  <p><button id="btn-modelar">Modelar</button>
     <button id="btn-obj">Baixar OBJ</button>
     <span id="placar">carregando a argila…</span></p>
  <p style="margin:0;color:#7f5539;font-size:13px">Ex.: <code>esfera em 0,1,0 raio 2</code> ·
   <code>caixa largura 6 altura 1 profundidade 4</code> ·
   <code>toro raio 0.9 tubo 0.3 gira x 65</code> · primitivas: caixa, esfera,
   cilindro, cone, toro, piramide</p>
 </section>
</div>
<script>
const $=id=>document.getElementById(id);
const cv=$('modelo'),ctx=cv.getContext('2d');
let cena=null,az=-32*Math.PI/180,el=18*Math.PI/180,arrastando=null;
const cores=['#b08968','#7f5539','#588157','#a3b18a','#bc6c25','#dda15e'];
function desenhar(){
 if(!cena)return;
 const r=cena.resumo,c=[0,1,2].map(i=>(r.min[i]+r.max[i])/2);
 const raio=Math.max(...[0,1,2].map(i=>(r.max[i]-r.min[i])/2),0.5);
 const dist=raio*4,esc=Math.min(cv.width,cv.height)*0.42/raio;
 const girar=v=>{let[x,y,z]=[v[0]-c[0],v[1]-c[1],v[2]-c[2]];
  let x1=x*Math.cos(az)+z*Math.sin(az),z1=-x*Math.sin(az)+z*Math.cos(az);
  let y2=y*Math.cos(el)-z1*Math.sin(el),z2=y*Math.sin(el)+z1*Math.cos(el);
  return[x1,y2,z2]};
 ctx.clearRect(0,0,cv.width,cv.height);
 const faces=[];
 cena.objetos.forEach((o,oi)=>{
  const g=o.vertices.map(girar);
  o.faces.forEach(f=>{
   const[a,b,cc]=[g[f[0]],g[f[1]],g[f[2]]];
   const u=[b[0]-a[0],b[1]-a[1],b[2]-a[2]],w=[cc[0]-a[0],cc[1]-a[1],cc[2]-a[2]];
   if(u[0]*w[1]-u[1]*w[0]<=0)return; // backface culling
   faces.push({f,g,oi,prof:f.reduce((s,i)=>s+g[i][2],0)/f.length});});});
 faces.sort((a,b)=>a.prof-b.prof);
 for(const{f,g,oi}of faces){
  ctx.beginPath();
  f.forEach((i,k)=>{const p=g[i],s=dist/(dist-p[2]);
   const x=cv.width/2+p[0]*esc*s,y=cv.height/2-p[1]*esc*s;
   k?ctx.lineTo(x,y):ctx.moveTo(x,y)});
  ctx.closePath();
  ctx.fillStyle=cores[oi%cores.length]+'33';
  ctx.strokeStyle=cores[oi%cores.length];
  ctx.fill();ctx.stroke();}
}
cv.addEventListener('pointerdown',e=>{arrastando=[e.clientX,e.clientY];
 cv.setPointerCapture(e.pointerId)});
cv.addEventListener('pointermove',e=>{if(!arrastando)return;
 az+=(e.clientX-arrastando[0])*0.01;
 el=Math.max(-1.4,Math.min(1.4,el+(e.clientY-arrastando[1])*0.01));
 arrastando=[e.clientX,e.clientY];desenhar()});
cv.addEventListener('pointerup',()=>arrastando=null);
function placar(){const r=cena.resumo;
 $('placar').textContent=r.objetos+' objetos · '+r.vertices+' vértices · '+
  r.faces+' faces · volume '+r.volume.toFixed(2).replace('.',',')+
  ' · área '+r.area.toFixed(2).replace('.',',');}
async function modelar(){
 const resp=await fetch('/api/cena',{method:'POST',
  headers:{'Content-Type':'application/json'},
  body:JSON.stringify({descricao:$('descricao').value})});
 const d=await resp.json();
 if(!resp.ok){$('placar').textContent='Erro: '+d.erro;return}
 cena=d.cena;placar();desenhar();}
$('btn-modelar').onclick=modelar;
$('btn-obj').onclick=async()=>{
 const resp=await fetch('/api/obj',{method:'POST',
  headers:{'Content-Type':'application/json'},
  body:JSON.stringify({descricao:$('descricao').value})});
 const d=await resp.json();
 if(!resp.ok){$('placar').textContent='Erro: '+d.erro;return}
 const a=document.createElement('a');
 a.href=URL.createObjectURL(new Blob([d.obj],{type:'text/plain'}));
 a.download='cena-ara811.obj';a.click();URL.revokeObjectURL(a.href);};
(async()=>{const d=await(await fetch('/api/demo')).json();
 $('descricao').value=d.descricao;cena=d.cena;placar();desenhar();})();
</script></body></html>
"#;

fn responder(stream: &mut std::net::TcpStream, codigo: u16, tipo: &str, corpo: &str) {
    let razao = match codigo {
        200 => "OK", 400 => "Bad Request", 404 => "Not Found",
        405 => "Method Not Allowed", _ => "Erro",
    };
    let resposta = format!(
        "HTTP/1.1 {} {}\r\nContent-Type: {}\r\nContent-Length: {}\r\n\
         Connection: close\r\n\r\n{}",
        codigo, razao, tipo, corpo.len(), corpo);
    let _ = stream.write_all(resposta.as_bytes());
}

fn erro(stream: &mut std::net::TcpStream, codigo: u16, msg: &str) {
    responder(stream, codigo, "application/json; charset=utf-8",
              &format!("{{\"erro\":{}}}", json::texto(msg)));
}

fn atender(mut stream: std::net::TcpStream) {
    let mut buf = vec![0u8; 65536];
    let mut lido = 0usize;
    loop {
        match stream.read(&mut buf[lido..]) {
            Ok(0) => break,
            Ok(n) => {
                lido += n;
                let texto = String::from_utf8_lossy(&buf[..lido]).to_string();
                if let Some(fim) = texto.find("\r\n\r\n") {
                    let tamanho: usize = texto[..fim].lines()
                        .find_map(|l| l.to_lowercase().strip_prefix("content-length:")
                                  .and_then(|v| v.trim().parse().ok()))
                        .unwrap_or(0);
                    if lido >= fim + 4 + tamanho { break; }
                }
                if lido == buf.len() { break; }
            }
            Err(_) => return,
        }
    }
    let texto = String::from_utf8_lossy(&buf[..lido]).to_string();
    let mut partes = texto.splitn(2, "\r\n\r\n");
    let cabecalho = partes.next().unwrap_or("");
    let corpo = partes.next().unwrap_or("");
    let mut linha = cabecalho.lines().next().unwrap_or("").split_whitespace();
    let metodo = linha.next().unwrap_or("");
    let caminho = linha.next().unwrap_or("/").split('?').next().unwrap_or("/");
    match (metodo, caminho) {
        ("GET", "/") => responder(&mut stream, 200, "text/html; charset=utf-8", PAGINA),
        ("GET", "/api/health") => responder(
            &mut stream, 200, "application/json; charset=utf-8",
            &format!("{{\"ok\":true,\"agente\":\"ARA 811 Modelagem 3D\",\"versao\":\"{}\"}}",
                     crate::nucleo::VERSAO)),
        ("GET", "/api/demo") => responder(
            &mut stream, 200, "application/json; charset=utf-8", &demo_json()),
        ("GET", "/api/grafico.svg") => responder(
            &mut stream, 200, "image/svg+xml; charset=utf-8", &grafico_svg()),
        ("POST", "/api/cena") | ("POST", "/api/obj") => {
            match json::campo_texto(corpo, "descricao") {
                Some(descricao) => match cena_de_texto(&descricao) {
                    Ok(cena) => {
                        if caminho == "/api/obj" {
                            responder(&mut stream, 200,
                                      "application/json; charset=utf-8",
                                      &format!("{{\"obj\":{}}}",
                                               json::texto(&exportar_obj(&cena))));
                        } else {
                            responder(&mut stream, 200,
                                      "application/json; charset=utf-8",
                                      &format!("{{\"cena\":{}}}", cena_json(&cena)));
                        }
                    }
                    Err(e) => erro(&mut stream, 400, &e),
                },
                None => erro(&mut stream, 400, "informe {\"descricao\": \"...\"}"),
            }
        }
        ("GET", _) | ("POST", _) => erro(&mut stream, 404, "rota não encontrada"),
        _ => erro(&mut stream, 405, "método não permitido"),
    }
}

pub fn servir(porta: u16) -> std::io::Result<()> {
    let listener = TcpListener::bind(("127.0.0.1", porta))?;
    println!("ARA 811 Modelagem 3D (bancada de escultura) em \
              http://127.0.0.1:{} (Ctrl+C para parar)", porta);
    for stream in listener.incoming() {
        if let Ok(stream) = stream {
            std::thread::spawn(move || atender(stream));
        }
    }
    Ok(())
}
