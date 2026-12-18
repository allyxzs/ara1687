
pub fn compute(kind: &str, x: f64, y: f64, z: f64) -> (f64, [f64; 3]) {
    match kind {
        "carbon" => { let p=[x*12.0*0.42, y*12.0*0.19, z*250.0]; (p[0]+p[1]+p[2], p) }
        "aqi" => {
            let a = if x<=12.0 {x*50.0/12.0} else if x<=35.4 {50.0+(x-12.0)*50.0/23.4} else {100.0+(x-35.4)*2.0};
            let b = if y<=54.0 {y*50.0/54.0} else {50.0+(y-54.0)*0.5};
            let c = if z<=54.0 {z*50.0/54.0} else {50.0+(z-54.0)};
            (a.max(b).max(c), [a,b,c]) }
        "color" => { let cl=|v:f64| v.min(255.0).max(0.0);
            let p=[0.2126*cl(x),0.7152*cl(y),0.0722*cl(z)]; (p[0]+p[1]+p[2], p) }
        "laser" => { let ph=1240.0/x.max(1.0); let loss=0.2*z; let out=y*10f64.powf(-loss/10.0);
            (out,[ph,loss,out]) }
        "quantum" => { let fr=x*z/y.max(0.001); (fr,[fr,1240.0/x.max(1.0),x/1000.0]) }
        "relativity" => { let b=x.max(0.0).min(0.999); let g=1.0/(1.0-b*b).sqrt();
            (g,[g,y*g,z/g]) }
        "particle" => (x/1000.0,[x/1000.0,x*1.78266192e-30,1239.84/x.max(0.001)]),
        "decay" => { let f=0.5f64.powf(z/y.max(0.001)); (x*f,[x*f,x-x*f,f*100.0]) }
        "energy" => { let eff=y/100.0; let fi=x*8.2e13*eff/3.6e15; let fu=x*3.4e14*eff/3.6e15;
            (fu,[fi,fu,fu*1000.0/z.max(1.0)]) }
        _ => (x-y,[x-y,y/x.max(0.001)*100.0,y/(z-y).max(1.0)]),
    }
}
pub fn grafico_svg(name: &str, color: &str, kind: &str, defs: [f64;3]) -> String {
    let (_, p) = compute(kind, defs[0], defs[1], defs[2]);
    let mx = p.iter().fold(1e-9f64, |m,q| m.max(q.abs()));
    let mut s = format!("<svg xmlns=\"http://www.w3.org/2000/svg\" width=\"760\" height=\"280\" viewBox=\"0 0 760 280\"><rect width=\"760\" height=\"280\" rx=\"24\" fill=\"#070b16\"/><text x=\"20\" y=\"42\" font-size=\"26\" font-weight=\"700\" fill=\"#eef2ff\">{}</text>", name);
    for (i,q) in p.iter().enumerate() { let w=q.abs()/mx*420.0;
        s += &format!("<rect x=\"150\" y=\"{}\" width=\"{:.1}\" height=\"30\" rx=\"9\" fill=\"{}\"/><text x=\"20\" y=\"{}\" font-size=\"20\" fill=\"#eef2ff\">{}</text><text x=\"{:.1}\" y=\"{}\" font-size=\"18\" fill=\"#aeb9d4\">{:.4}</text>",
            70+i*56, w, color, 92+i*56, ["A","B","C"][i], 162.0+w, 92+i*56, q); }
    s + "</svg>\n"
}

pub const AGENTE: &str = "ara1687";
pub const PORTA: u16 = 16870;
pub const KIND: &str = "energy";
pub const COR: &str = "#f472b6";
pub const NOME: &str = "Fusion and Fission Lab";
pub const PADRAO: [f64; 3] = [1.0, 35.0, 10.0];
pub const PAGINA_HTML: &str = r##"<!doctype html>
<html lang="en"><head><meta charset="utf-8"><meta name="viewport" content="width=device-width,initial-scale=1">
<title>ARA 1687 · Fusion and Fission Lab</title><style>
*{box-sizing:border-box}body{margin:0;font-family:system-ui,Segoe UI,Roboto,sans-serif;background:radial-gradient(900px 500px at 85% -10%,#f472b633,transparent),#070b16;color:#eef2ff}
.wrap{max-width:1080px;margin:auto;padding:22px}header{display:flex;flex-wrap:wrap;gap:14px;align-items:center;justify-content:space-between}
.pill{display:inline-block;padding:6px 14px;border:1px solid #f472b688;border-radius:999px;color:#f472b6;font-weight:700;letter-spacing:.08em}
.langs button{background:#ffffff14;color:#eef2ff;border:1px solid #ffffff2a;border-radius:999px;padding:8px 16px;cursor:pointer;font-weight:700}
.langs button.on{background:#f472b6;color:#0b1020;border-color:#f472b6}
h1{font-size:clamp(30px,5vw,52px);margin:14px 0 6px;line-height:1.05}.sub{color:#aeb9d4;max-width:720px;font-size:17px}
.grid{display:grid;grid-template-columns:repeat(auto-fit,minmax(290px,1fr));gap:18px;margin-top:22px}
.card{background:linear-gradient(160deg,#ffffff14,#ffffff07);border:1px solid #ffffff1f;border-radius:24px;padding:22px;backdrop-filter:blur(8px);box-shadow:0 18px 40px #0008}
.hero svg{width:100%;height:auto;display:block}.big{font-size:clamp(38px,6vw,62px);font-weight:800;color:#f472b6;word-break:break-word}
.field{display:block;margin:14px 0}.field span{display:block;color:#c6d0ea;margin-bottom:6px;font-weight:600}
input{width:100%;padding:13px 15px;border-radius:14px;border:1px solid #ffffff2a;background:#0b1226;color:#fff;font-size:17px}
.btn{background:#f472b6;color:#0b1020;border:0;border-radius:999px;padding:13px 24px;font-weight:800;cursor:pointer;font-size:16px;margin:8px 8px 0 0}
.btn.ghost{background:#ffffff14;color:#eef2ff;border:1px solid #ffffff2a}
.bar-row{display:grid;grid-template-columns:minmax(90px,1fr) 2fr auto;gap:10px;align-items:center;margin:12px 0;font-size:14px}
.bar{height:14px;background:#ffffff14;border-radius:999px;overflow:hidden}.bar i{display:block;height:100%;width:0;background:linear-gradient(90deg,#f472b6,#ffffffcc);border-radius:999px;transition:width .4s}
.note{color:#aeb9d4;line-height:1.55}footer{color:#7f8cab;padding:22px 4px;font-size:14px}
@media(max-width:560px){.bar-row{grid-template-columns:1fr auto}.bar{grid-column:1/-1;order:3}}
</style></head><body><div class="wrap">
<header><span class="pill">ARA 1687 · Rust</span><nav class="langs">
<button data-lang="en">EN</button><button data-lang="pt">PT</button><button data-lang="es">ES</button></nav></header>
<h1 data-i18n="title"></h1><p class="sub" data-i18n="subtitle"></p>
<div class="grid">
<section class="card hero"><svg viewBox="0 0 300 190" role="img"><ellipse cx="150" cy="95" rx="115" ry="62" fill="none" stroke="#f472b6" stroke-width="26" opacity="0.9"/><ellipse cx="150" cy="95" rx="115" ry="62" fill="none" stroke="#fff" stroke-width="3" stroke-dasharray="12 18"/><ellipse cx="150" cy="95" rx="58" ry="26" fill="none" stroke="#ffffff55" stroke-width="8"/></svg>
<p class="note" data-i18n="note"></p><p class="note" data-i18n="disclaimer"></p></section>
<section class="card"><label class="field"><span data-i18n="in0"></span><input id="in0" type="number" step="any" value="1"></label><label class="field"><span data-i18n="in1"></span><input id="in1" type="number" step="any" value="35"></label><label class="field"><span data-i18n="in2"></span><input id="in2" type="number" step="any" value="10"></label>
<button class="btn" id="calc" data-i18n="calculate"></button><button class="btn ghost" id="demoBtn" data-i18n="demo"></button>
<p class="note" data-i18n="resultLabel"></p><div class="big" id="result">–</div>
<h3 data-i18n="breakdown"></h3><div class="bar-row"><span data-i18n="part0"></span><div class="bar"><i id="bar0"></i></div><b id="val0">–</b></div><div class="bar-row"><span data-i18n="part1"></span><div class="bar"><i id="bar1"></i></div><b id="val1">–</b></div><div class="bar-row"><span data-i18n="part2"></span><div class="bar"><i id="bar2"></i></div><b id="val2">–</b></div></section>
</div><footer><span data-i18n="privacy"></span> · ara1687 · 127.0.0.1:16870</footer></div>
<script>
const I18N={"en": {"title": "Fusion and Fission Lab", "subtitle": "Compares the electric energy in a kilogram of fission fuel versus D–T fusion fuel at a chosen conversion efficiency.", "note": "Fission ≈ 8.2×10¹³ J/kg (U-235); D–T fusion ≈ 3.4×10¹⁴ J/kg of fuel.", "disclaimer": "Educational notebook only — it does not replace radiation-protection professionals or official regulators.", "resultLabel": "Fusion energy (electric) (TWh)", "calculate": "Calculate", "result": "Result", "breakdown": "Breakdown", "demo": "Load demo", "privacy": "Local only · 127.0.0.1 · no account · no telemetry", "how": "How it works", "share": "Share of total", "in0": "Fuel mass (kg)", "in1": "Conversion efficiency (%)", "in2": "Households powered (reference) (thousand)", "part0": "Fission (TWh)", "part1": "Fusion (TWh)", "part2": "Fusion/1k homes (GWh)"}, "pt": {"title": "Laboratório de Fusão e Fissão", "subtitle": "Compara a energia elétrica em um quilo de combustível de fissão versus fusão D–T numa eficiência de conversão escolhida.", "note": "Fissão ≈ 8,2×10¹³ J/kg (U-235); fusão D–T ≈ 3,4×10¹⁴ J/kg de combustível.", "disclaimer": "Caderno educacional — não substitui profissionais de radioproteção nem órgãos oficiais.", "resultLabel": "Energia de fusão (elétrica) (TWh)", "calculate": "Calcular", "result": "Resultado", "breakdown": "Detalhamento", "demo": "Carregar demo", "privacy": "Somente local · 127.0.0.1 · sem conta · sem telemetria", "how": "Como funciona", "share": "Parte do total", "in0": "Massa de combustível (kg)", "in1": "Eficiência de conversão (%)", "in2": "Casas atendidas (referência) (thousand)", "part0": "Fissão (TWh)", "part1": "Fusão (TWh)", "part2": "Fusão/1 mil casas (GWh)"}, "es": {"title": "Laboratorio de Fusión y Fisión", "subtitle": "Compara la energía eléctrica en un kilo de combustible de fisión frente a fusión D–T con una eficiencia de conversión elegida.", "note": "Fisión ≈ 8,2×10¹³ J/kg (U-235); fusión D–T ≈ 3,4×10¹⁴ J/kg de combustible.", "disclaimer": "Cuaderno educativo — no sustituye a profesionales de radioprotección ni a reguladores oficiales.", "resultLabel": "Energía de fusión (eléctrica) (TWh)", "calculate": "Calcular", "result": "Resultado", "breakdown": "Desglose", "demo": "Cargar demo", "privacy": "Solo local · 127.0.0.1 · sin cuenta · sin telemetría", "how": "Cómo funciona", "share": "Parte del total", "in0": "Masa de combustible (kg)", "in1": "Eficiencia de conversión (%)", "in2": "Hogares alimentados (referencia) (thousand)", "part0": "Fisión (TWh)", "part1": "Fusión (TWh)", "part2": "Fusión/1 mil hogares (GWh)"}};let lang=localStorage.getItem("ara1687-lang")||"en";if(!I18N[lang])lang="en";
function fmt(v){return Math.abs(v)>=1000||(Math.abs(v)<0.01&&v!==0)?v.toExponential(3):v.toFixed(2)}
function apply(){document.documentElement.lang=lang==="pt"?"pt-BR":lang;
document.querySelectorAll("[data-i18n]").forEach(e=>e.textContent=I18N[lang][e.dataset.i18n]);
document.querySelectorAll(".langs button").forEach(b=>b.classList.toggle("on",b.dataset.lang===lang));}
document.querySelectorAll(".langs button").forEach(b=>b.onclick=()=>{lang=b.dataset.lang;localStorage.setItem("ara1687-lang",lang);apply();});
async function calc(){const body={x:+document.getElementById("in0").value,y:+document.getElementById("in1").value,z:+document.getElementById("in2").value};
const r=await fetch("/api/calc",{method:"POST",headers:{"Content-Type":"application/json"},body:JSON.stringify(body)});const d=await r.json();
document.getElementById("result").textContent=fmt(d.value);
const mx=Math.max(...d.parts.map(Math.abs),1e-9);
d.parts.forEach((p,i)=>{document.getElementById("bar"+i).style.width=(Math.abs(p)/mx*100)+"%";document.getElementById("val"+i).textContent=fmt(p);});}
document.getElementById("calc").onclick=calc;
document.getElementById("demoBtn").onclick=async()=>{const d=await (await fetch("/api/demo")).json();
["x","y","z"].forEach((k,i)=>document.getElementById("in"+i).value=d.inputs[k]);calc();};
apply();calc();
</script></body></html>"##;
pub fn resultado_json(x: f64, y: f64, z: f64) -> String {
    let (v, p) = compute(KIND, x, y, z);
    format!("{{\"agente\":\"{}\",\"kind\":\"{}\",\"value\":{},\"parts\":[{},{},{}],\"inputs\":{{\"x\":{},\"y\":{},\"z\":{}}},\"date\":\"2026-12-18\"}}",
        AGENTE, KIND, v, p[0], p[1], p[2], x, y, z)
}
