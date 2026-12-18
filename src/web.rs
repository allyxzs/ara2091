//! Trilingual canvas-robot-arm page for ARA 2091 (EN default, PT, ES).
//! The hero is the studio canvas: an articulated arm painting lime arcs
//! on an easel canvas, paint pots below — authorship made visible.

pub const PAGE: &str = r###"<!doctype html>
<html lang="en"><head><meta charset="utf-8"><meta name="viewport" content="width=device-width,initial-scale=1">
<title>ARA 2091 — Autonomous Art Studio Lab</title>
<style>
*{box-sizing:border-box}body{margin:0;font-family:system-ui,sans-serif;background:radial-gradient(900px 520px at 12% -10%,#1a2e05,transparent),radial-gradient(820px 520px at 112% 112%,#14240a,transparent),#0b1203;color:#ecfccb}
.wrap{max-width:1180px;margin:auto;padding:22px}header{display:flex;flex-wrap:wrap;gap:14px;align-items:center;justify-content:space-between}
.pill{display:inline-flex;flex-wrap:wrap;gap:6px;background:rgba(255,255,255,.07);border:1px solid rgba(163,230,53,.35);border-radius:999px;padding:6px;backdrop-filter:blur(12px)}
.pill button{border:0;border-radius:999px;padding:8px 16px;background:transparent;color:#d9f99d;font-weight:700;cursor:pointer}
.pill button.on{background:linear-gradient(90deg,#a3e635,#bef264);color:#1a2e05}
h1{font-size:clamp(28px,5vw,50px);margin:18px 0 4px;line-height:1.08}.sub{color:#b9d493;max-width:760px;line-height:1.55}
.grid{display:grid;grid-template-columns:1.05fr 1fr;gap:18px;margin-top:22px}@media(max-width:880px){.grid{grid-template-columns:1fr}}
.card{background:rgba(247,254,231,.06);border:1px solid rgba(163,230,53,.28);border-radius:28px;padding:22px;backdrop-filter:blur(14px)}
.kpis{display:grid;grid-template-columns:repeat(auto-fit,minmax(128px,1fr));gap:14px}
.kpi{background:rgba(255,255,255,.05);border:1px solid rgba(163,230,53,.25);border-radius:20px;padding:16px}
.kpi b{font-size:30px;display:block;color:#bef264}.kpi span{color:#b9d493;font-size:12px;text-transform:uppercase;letter-spacing:.08em}
.ficha{display:flex;flex-wrap:wrap;gap:8px;align-items:center;justify-content:space-between;padding:13px 16px;border-radius:18px;background:rgba(255,255,255,.05);margin-top:10px;cursor:pointer;border:1px solid transparent}
.ficha.sel{border-color:#a3e635;background:rgba(163,230,53,.12)}
.ficha .big{font-size:26px;font-weight:800;color:#bef264}
.tag{border:1px solid rgba(163,230,53,.5);border-radius:999px;padding:3px 10px;font-size:12px;color:#d9f99d}
.bar{height:9px;border-radius:99px;background:rgba(255,255,255,.1);overflow:hidden;margin:5px 0 12px}
.bar i{display:block;height:100%;border-radius:99px}
textarea{width:100%;min-height:130px;border-radius:16px;border:1px solid rgba(163,230,53,.35);background:#16240a;color:#ecfccb;padding:14px;font-family:monospace}
.btn{border:0;border-radius:999px;padding:12px 24px;font-weight:800;background:linear-gradient(90deg,#a3e635,#bef264);color:#1a2e05;cursor:pointer;margin-top:12px}
.note{color:#a9c48a;font-size:14px;line-height:1.55;margin-top:16px}
ul{margin:6px 0 0;padding-left:20px;line-height:1.6}
</style></head><body><div class="wrap">
<header><div class="pill"><strong style="padding:8px 10px">ARA 2091 · #a3e635</strong></div>
<nav class="pill"><button data-lang="en">EN</button><button data-lang="pt">PT</button><button data-lang="es">ES</button></nav></header>
<h1 data-i18n="title"></h1><p class="sub" data-i18n="subtitle"></p>
<div class="grid">
<section class="card"><h2 data-i18n="canvas"></h2>
<svg viewBox="0 0 640 470" style="width:100%;height:auto" role="img" aria-label="canvas robot arm">
<rect x="30" y="24" width="580" height="420" rx="26" fill="#16240a"/>
<path d="M120 420 L190 350 M360 420 L300 350 M240 420 L240 360" stroke="#3f6212" stroke-width="12" stroke-linecap="round"/>
<rect x="96" y="70" width="300" height="292" rx="14" fill="#f7fee7"/>
<rect x="96" y="70" width="300" height="292" rx="14" fill="none" stroke="#a3e635" stroke-width="6"/>
<path d="M126 320 Q190 180 250 250 T372 140" fill="none" stroke="#65a30d" stroke-width="13" stroke-linecap="round"/>
<path d="M126 270 Q220 320 290 220 T372 250" fill="none" stroke="#a3e635" stroke-width="10" stroke-linecap="round"/>
<circle cx="180" cy="150" r="34" fill="none" stroke="#84cc16" stroke-width="9"/>
<circle cx="316" cy="310" r="22" fill="#a3e635" opacity=".8"/>
<circle cx="140" cy="110" r="9" fill="#365314"/><circle cx="356" cy="104" r="7" fill="#65a30d"/>
<rect x="486" y="372" width="104" height="48" rx="16" fill="#263d0d"/>
<rect x="500" y="336" width="76" height="44" rx="14" fill="#3f6212"/>
<path d="M538 336 L470 220" stroke="#d9f99d" stroke-width="30" stroke-linecap="round"/>
<circle cx="538" cy="336" r="26" fill="#a3e635"/><circle cx="538" cy="336" r="11" fill="#1a2e05"/>
<circle cx="470" cy="220" r="24" fill="#a3e635"/><circle cx="470" cy="220" r="10" fill="#1a2e05"/>
<path d="M470 220 L386 168" stroke="#ecfccb" stroke-width="22" stroke-linecap="round"/>
<circle cx="386" cy="168" r="17" fill="#bef264"/><circle cx="386" cy="168" r="7" fill="#1a2e05"/>
<path d="M386 168 L356 146" stroke="#365314" stroke-width="10" stroke-linecap="round"/>
<path d="M356 146 L340 140" stroke="#a3e635" stroke-width="13" stroke-linecap="round"/>
<path d="M538 380 Q580 300 520 250" fill="none" stroke="#65a30d" stroke-width="6" stroke-dasharray="10 9"/>
<g><rect x="96" y="396" width="44" height="34" rx="8" fill="#263d0d"/><ellipse cx="118" cy="398" rx="20" ry="7" fill="#a3e635"/>
<rect x="152" y="396" width="44" height="34" rx="8" fill="#263d0d"/><ellipse cx="174" cy="398" rx="20" ry="7" fill="#65a30d"/>
<rect x="208" y="396" width="44" height="34" rx="8" fill="#263d0d"/><ellipse cx="230" cy="398" rx="20" ry="7" fill="#ecfccb"/></g>
</svg>
<p class="note" data-i18n="canvashint"></p></section>
<section class="card"><h2 data-i18n="indicators"></h2><div class="kpis">
<div class="kpi"><span data-i18n="works"></span><b id="k-count">–</b></div>
<div class="kpi"><span data-i18n="mean"></span><b id="k-mean">–</b></div>
<div class="kpi"><span data-i18n="ready"></span><b id="k-ready">–</b></div>
<div class="kpi"><span data-i18n="rework"></span><b id="k-rework">–</b></div></div>
<h2 data-i18n="cards"></h2><div id="cards"></div></section>
</div>
<section class="card" style="margin-top:18px"><h2 data-i18n="detail"></h2><div id="detail"></div></section>
<section class="card" style="margin-top:18px"><h2 data-i18n="try"></h2><p class="note" data-i18n="tryhint"></p>
<textarea id="input"></textarea><br><button class="btn" id="run" data-i18n="curate"></button><p id="msg" class="note"></p></section>
<p class="note" data-i18n="limits"></p></div>
<script id="i18n-data" type="application/json">{"en":{"title":"Autonomous Art Studio Lab","subtitle":"A canvas and a robot arm for generative art systems — score human authorship, curation and provenance risk, and pick the honest label for the wall. Local, private, offline.","canvas":"The studio canvas","canvashint":"Click a work card to inspect its authorship, curation, flags and label.","indicators":"Studio indicators","works":"Works","mean":"Mean overall","ready":"Exhibit-ready","rework":"Rework","cards":"Work cards","authorship":"Human authorship","curation":"Curation","artistic":"Artistic score","provenance":"Provenance risk","overall":"Overall","detail":"Selected work","flags":"Flags","label":"Recommended label","noflags":"No flags raised.","try":"Curate your works","tryhint":"Paste JSON like the example ({\"works\":[...]}) and curate locally. Nothing leaves this machine.","curate":"Curate","limits":"Honest limits: a studio notebook over numbers you provide. It generates no art and settles no legal question of authorship, copyright or licensing — for exhibitions and sales, get proper legal and curatorial advice and disclose the process.","ok":"Works updated.","err":"Invalid JSON or work fields.","verdict_exhibit-ready":"exhibit-ready","verdict_exhibit-with-disclosure":"exhibit with disclosure","verdict_rework":"rework first","label_human-led":"human-led, system-assisted","label_co-created":"co-created human + system","label_system-led-curated":"system-led, human-curated","label_system-led":"system-led","system_plotter":"plotter","system_arm":"robot arm","system_generative":"generative","system_hybrid":"hybrid","flag_dataset-consent-weak":"dataset consent is weak","flag_disclosure-weak":"disclosure is weak","flag_sole-authorship-claim":"sole-authorship claim","flag_autonomy-uncurated":"high autonomy, little curation","flag_few-iterations":"few iterations reviewed","flag_human-input-minimal":"minimal human input"},"pt":{"title":"Laboratório de Estúdio de Arte Autônoma","subtitle":"Uma tela e um braço robô para sistemas de arte generativa — avalie autoria humana, curadoria e risco de procedência, e escolha o rótulo honesto para a parede. Local, privado, offline.","canvas":"A tela do estúdio","canvashint":"Clique num cartão de obra para ver autoria, curadoria, alertas e rótulo.","indicators":"Indicadores do estúdio","works":"Obras","mean":"Média geral","ready":"Prontas p/ expor","rework":"Retrabalhar","cards":"Cartões de obras","authorship":"Autoria humana","curation":"Curadoria","artistic":"Nota artística","provenance":"Risco de procedência","overall":"Geral","detail":"Obra selecionada","flags":"Alertas","label":"Rótulo recomendado","noflags":"Nenhum alerta levantado.","try":"Faça a curadoria das suas obras","tryhint":"Cole JSON como o exemplo ({\"works\":[...]}) e faça a curadoria localmente. Nada sai desta máquina.","curate":"Curadoria","limits":"Limites honestos: um caderno de estúdio sobre números que você fornece. Não gera arte nem resolve questão jurídica de autoria, direitos autorais ou licenciamento — para exposições e vendas, busque orientação jurídica e curatorial adequada e divulgue o processo.","ok":"Obras atualizadas.","err":"JSON ou campos de obra inválidos.","verdict_exhibit-ready":"pronta para expor","verdict_exhibit-with-disclosure":"expor com divulgação","verdict_rework":"retrabalhar antes","label_human-led":"liderada por humano, assistida por sistema","label_co-created":"cocriada humano + sistema","label_system-led-curated":"liderada por sistema, curadoria humana","label_system-led":"liderada por sistema","system_plotter":"plotter","system_arm":"braço robô","system_generative":"generativo","system_hybrid":"híbrido","flag_dataset-consent-weak":"consentimento dos dados é fraco","flag_disclosure-weak":"divulgação é fraca","flag_sole-authorship-claim":"alegação de autoria exclusiva","flag_autonomy-uncurated":"autonomia alta, pouca curadoria","flag_few-iterations":"poucas iterações revisadas","flag_human-input-minimal":"entrada humana mínima"},"es":{"title":"Laboratorio de Estudio de Arte Autónomo","subtitle":"Un lienzo y un brazo robot para sistemas de arte generativo — evalúa autoría humana, curaduría y riesgo de procedencia, y elige la etiqueta honesta para la pared. Local, privado, sin conexión.","canvas":"El lienzo del estudio","canvashint":"Haz clic en una tarjeta de obra para ver autoría, curaduría, alertas y etiqueta.","indicators":"Indicadores del estudio","works":"Obras","mean":"Media general","ready":"Listas p/ exponer","rework":"Retrabajar","cards":"Tarjetas de obras","authorship":"Autoría humana","curation":"Curaduría","artistic":"Nota artística","provenance":"Riesgo de procedencia","overall":"General","detail":"Obra seleccionada","flags":"Alertas","label":"Etiqueta recomendada","noflags":"Sin alertas.","try":"Haz la curaduría de tus obras","tryhint":"Pega JSON como el ejemplo ({\"works\":[...]}) y haz la curaduría localmente. Nada sale de esta máquina.","curate":"Curaduría","limits":"Límites honestos: un cuaderno de estudio sobre números que aportas. No genera arte ni resuelve ninguna cuestión legal de autoría, derechos de autor o licencias: para exposiciones y ventas, busca asesoramiento legal y curatorial adecuado y divulga el proceso.","ok":"Obras actualizadas.","err":"JSON o campos de obra no válidos.","verdict_exhibit-ready":"lista para exponer","verdict_exhibit-with-disclosure":"exponer con divulgación","verdict_rework":"retrabajar antes","label_human-led":"liderada por humano, asistida por sistema","label_co-created":"cocreada humano + sistema","label_system-led-curated":"liderada por sistema, curaduría humana","label_system-led":"liderada por sistema","system_plotter":"plotter","system_arm":"brazo robot","system_generative":"generativo","system_hybrid":"híbrido","flag_dataset-consent-weak":"el consentimiento de datos es débil","flag_disclosure-weak":"la divulgación es débil","flag_sole-authorship-claim":"alegación de autoría exclusiva","flag_autonomy-uncurated":"autonomía alta, poca curaduría","flag_few-iterations":"pocas iteraciones revisadas","flag_human-input-minimal":"entrada humana mínima"}}</script>
<script>
const I18N=JSON.parse(document.getElementById("i18n-data").textContent);
let lang=localStorage.getItem("ara2091-lang") || "en"; if(!I18N[lang])lang="en";
let data=null,sel=0;
function bar(label,v,color){return '<div>'+label+' · <strong>'+v+'</strong></div><div class="bar"><i style="width:'+v+'%;background:'+color+'"></i></div>';}
function apply(){document.documentElement.lang=lang==="pt"?"pt-BR":lang;
 document.querySelectorAll("[data-i18n]").forEach(e=>e.textContent=I18N[lang][e.dataset.i18n]);
 document.querySelectorAll("[data-lang]").forEach(b=>b.classList.toggle("on",b.dataset.lang===lang));
 if(data)render();}
function render(){const d=data,t=I18N[lang];
 document.getElementById("k-count").textContent=d.count;
 document.getElementById("k-mean").textContent=d.meanOverall;
 document.getElementById("k-ready").textContent=d.exhibitReady;
 document.getElementById("k-rework").textContent=d.rework;
 document.getElementById("cards").innerHTML=d.works.map((s,i)=>
  '<div class="ficha'+(i===sel?" sel":"")+'" data-i="'+i+'"><span><strong>'+s.title+'</strong><br><span class="tag">'+t["system_"+s.systemType]+'</span> <span class="tag">'+t["label_"+s.label]+'</span> <span class="tag">'+t["verdict_"+s.verdict]+'</span></span><span class="big">'+s.overall+'</span></div>').join("");
 const s=d.works[sel];
 document.getElementById("detail").innerHTML='<h3>'+s.title+' · '+t.overall+' '+s.overall+' · '+t["verdict_"+s.verdict]+'</h3>'
  +bar(t.authorship,s.authorshipHuman,"#a3e635")+bar(t.curation,s.curationScore,"#84cc16")+bar(t.artistic,s.artisticScore,"#bef264")+bar(t.provenance,s.provenanceRisk,"#f87171")
  +'<p><strong>'+t.label+':</strong> '+t["label_"+s.label]+'</p>'
  +'<strong>'+t.flags+'</strong>'+(s.flags.length?'<ul>'+s.flags.map(f=>'<li>'+t["flag_"+f]+'</li>').join("")+'</ul>':'<p class="note">'+t.noflags+'</p>');
 document.querySelectorAll("[data-i]").forEach(e=>e.onclick=()=>{sel=+e.dataset.i;render();});}
document.querySelectorAll("[data-lang]").forEach(b=>b.onclick=()=>{lang=b.dataset.lang;localStorage.setItem("ara2091-lang",lang);apply();});
document.getElementById("run").onclick=async()=>{try{const r=await fetch("/api/curate",{method:"POST",headers:{"Content-Type":"application/json"},body:document.getElementById("input").value});
 if(!r.ok)throw 0; data=await r.json(); sel=0; render(); document.getElementById("msg").textContent=I18N[lang].ok;}
 catch(e){document.getElementById("msg").textContent=I18N[lang].err;}};
fetch("/api/demo").then(r=>r.json()).then(d=>{data=d;apply();});
document.getElementById("input").value=JSON.stringify({works:[{id:"X1",title:"Night Arm Etude",systemType:"arm",humanInputPct:50,autonomyPct:50,curation:7,iterations:40,datasetConsent:9,disclosure:8,novelty:7,craft:8,claimsSoleAuthorship:false}]},null,2);
apply();
</script></body></html>
"###;
