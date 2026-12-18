//! Trilingual page for ARA 1599 (EN default, PT, ES) — courthouse-columns catalog, amber on slate.
pub const PAGE: &str = r##"<!doctype html>
<html lang="en"><head><meta charset="utf-8"><meta name="viewport" content="width=device-width,initial-scale=1">
<title>ARA 1599 — Central Justice Hub</title>
<style>
*{box-sizing:border-box}body{margin:0;font-family:system-ui,'Segoe UI',sans-serif;background:radial-gradient(900px 460px at 50% -12%,#f59e0b2e,transparent),radial-gradient(700px 500px at 100% 110%,#1e3a5f33,transparent),#0b0f16;color:#e8e2d4}
.wrap{max-width:1240px;margin:auto;padding:22px}header{display:flex;flex-wrap:wrap;gap:14px;align-items:center;justify-content:space-between}
.pill{display:inline-flex;flex-wrap:wrap;gap:6px;background:rgba(245,158,11,.07);border:1px solid #f59e0b55;border-radius:999px;padding:6px;backdrop-filter:blur(12px)}
.pill button{border:0;border-radius:999px;padding:8px 16px;background:transparent;color:#e8dcc0;font-weight:700;cursor:pointer}
.pill button.on{background:linear-gradient(90deg,#b45309,#f59e0b,#fbbf24);color:#1c1204}
.pediment{margin:30px auto 0;max-width:920px;text-align:center}
.roof{height:0;border-left:min(46vw,460px) solid transparent;border-right:min(46vw,460px) solid transparent;border-bottom:64px solid rgba(245,158,11,.16);margin:auto;position:relative}
.roof::after{content:"⚖";position:absolute;left:50%;top:18px;transform:translateX(-50%);font-size:30px;color:#fbbf24}
.architrave{border:1px solid #f59e0b66;border-bottom:0;background:linear-gradient(180deg,rgba(245,158,11,.14),rgba(245,158,11,.05));padding:20px 26px 8px}
h1{font-family:Georgia,'Times New Roman',serif;font-size:clamp(30px,5vw,54px);margin:2px 0 6px;letter-spacing:.05em;text-transform:uppercase;background:linear-gradient(90deg,#fde68a,#f59e0b,#fbbf24,#d97706);-webkit-background-clip:text;background-clip:text;color:transparent}
.sub{color:#cfc6ae;max-width:820px;line-height:1.6;margin:0 auto}
.columns{height:120px;border:1px solid #f59e0b66;border-top:0;background:repeating-linear-gradient(90deg,transparent 0 26px,rgba(245,158,11,.20) 26px 46px,rgba(255,255,255,.06) 46px 50px,transparent 50px 78px),linear-gradient(180deg,rgba(245,158,11,.05),transparent)}
.steps{height:10px;background:rgba(245,158,11,.28);margin:0 -14px}.steps.s2{height:10px;background:rgba(245,158,11,.16);margin:6px -30px 0}
.stats{display:flex;flex-wrap:wrap;gap:14px;margin:26px 0}
.stat{flex:1 1 130px;background:rgba(245,158,11,.06);border:1px solid #f59e0b44;border-radius:18px;padding:16px 18px;backdrop-filter:blur(14px);text-align:center}
.stat b{font-size:44px;display:block;line-height:1;color:#fbbf24;font-family:Georgia,serif}.stat span{color:#c9bfa4;font-size:14px}
.card{background:rgba(255,248,225,.04);border:1px solid #f59e0b3d;border-radius:20px;padding:22px;backdrop-filter:blur(14px);margin-top:18px}
input[type=search]{width:100%;padding:15px 18px;border-radius:999px;border:1px solid #f59e0b66;background:#10151f;color:#fff8e1;font-size:17px}
.filters{display:flex;flex-wrap:wrap;gap:8px;margin-top:12px}
.filters button{border:1px solid #f59e0b66;background:rgba(245,158,11,.05);color:#f3ead2;border-radius:999px;padding:8px 14px;cursor:pointer;font-weight:650}
.filters button.on{background:linear-gradient(90deg,#b45309,#f59e0b,#fbbf24);color:#1c1204;font-weight:850}
.flabel{font-size:12px;letter-spacing:.14em;text-transform:uppercase;color:#f59e0b;font-weight:800;margin-top:18px}
.grid{display:grid;grid-template-columns:repeat(auto-fill,minmax(252px,1fr));gap:16px;margin-top:18px}
.agent{border:1px solid #f59e0b44;border-left:6px solid #f59e0b;border-radius:14px;padding:16px;background:linear-gradient(180deg,rgba(245,158,11,.07),rgba(255,255,255,.02));box-shadow:0 10px 28px rgba(0,0,0,.45)}
.agent .num{font-size:34px;font-weight:900;color:#fbbf24;line-height:1;font-family:Georgia,serif}
.agent h3{margin:8px 0 4px;font-size:18px}
.agent p{color:#cfc6ae;line-height:1.5;margin:4px 0 12px;font-size:15px}
.agent .tag{font-size:11px;letter-spacing:.12em;text-transform:uppercase;color:#f59e0b;font-weight:800}
.agent a{color:#fbbf24;font-weight:800;text-decoration:none;border-bottom:2px solid #f59e0b;font-size:14px}
textarea{width:100%;min-height:92px;border-radius:14px;border:1px solid #f59e0b55;background:#10151f;color:#fff8e1;padding:14px;font-family:monospace}
.btn{border:0;border-radius:999px;padding:12px 26px;font-weight:850;background:linear-gradient(90deg,#b45309,#f59e0b,#fbbf24);color:#1c1204;cursor:pointer;margin-top:12px}
.note{color:#c9bfa4;font-size:14px;line-height:1.6;margin-top:14px}
.disclaimer{border:1px solid #f8717166;background:rgba(248,113,113,.07);border-radius:14px;padding:14px 18px;color:#f3d9d9;font-size:14px;line-height:1.6;margin-top:18px}
</style></head><body><div class="wrap">
<header><div class="pill"><strong style="padding:8px 10px">ARA 1599 · 15xx</strong></div>
<nav class="pill"><button data-lang="en">EN</button><button data-lang="pt">PT</button><button data-lang="es">ES</button></nav></header>
<div class="pediment"><div class="roof"></div><div class="architrave"><h1 data-i18n="title"></h1><p class="sub" data-i18n="subtitle"></p></div><div class="columns"></div><div class="steps"></div><div class="steps s2"></div></div>
<div class="stats"><div class="stat"><b id="st-total">99</b><span data-i18n="agents"></span></div>
<div class="stat"><b id="st-themes">–</b><span data-i18n="themes"></span></div>
<div class="stat"><b id="st-go">–</b><span>Go</span></div>
<div class="stat"><b id="st-ts">–</b><span>TypeScript</span></div>
<div class="stat"><b id="st-py">–</b><span>Python</span></div>
<div class="stat"><b id="st-rs">–</b><span>Rust</span></div>
<div class="stat"><b id="st-showing">99</b><span id="st-showing-lab"></span></div></div>
<section class="card"><label for="q"><strong data-i18n="search"></strong></label>
<input type="search" id="q" style="margin-top:10px">
<div class="flabel" data-i18n="languages"></div><div class="filters" id="langs"></div>
<div class="flabel" data-i18n="themes"></div><div class="filters" id="themes"></div>
<p class="note" data-i18n="catalog_note"></p><div class="grid" id="grid"></div></section>
<section class="card"><h2 data-i18n="try_title"></h2><p class="note" data-i18n="tryhint"></p>
<textarea id="input"></textarea><br><button class="btn" id="run" data-i18n="run"></button><p id="msg" class="note"></p></section>
<p class="disclaimer" data-i18n="disclaimer"></p>
<p class="note" data-i18n="limits"></p></div>
<script>
const I18N={"en": {"title": "Central Justice Hub", "subtitle": "The courthouse catalog of the ARA 15xx family — justice, rights & society. Browse the 99 agents ara1500–ara1598 by language and theme, or search by name or number; links only, no network calls from this page's server.", "search": "Search the catalog", "placeholder": "Try: consumer, mediation, consumidor, 1598…", "all": "All themes", "all_langs": "All languages", "agents": "agents", "themes": "themes", "languages": "languages", "showing": "Showing", "of": "of", "open": "Open on GitHub", "catalog_note": "Agent names and functions are shown exactly as defined in the family plan; theme labels are translated for display only.", "try_title": "Search via JSON", "tryhint": "POST a JSON like {\"query\":\"\",\"lang\":\"Rust\",\"theme\":\"process\"} to the local API, or use the filters above.", "run": "Search", "ok": "Search updated.", "err": "Invalid JSON.", "disclaimer": "Legal disclaimer: this hub and the agents it catalogs provide general information and organization tools only. They are not legal advice and do not replace a lawyer, public defender, court or official body. Laws and deadlines vary by place and change over time — confirm your case with a qualified professional.", "limits": "Honest limits: this hub is an embedded, offline catalog snapshot of ara1500–ara1598. It does not check whether a repository is online or up to date; the GitHub links open only when you click them."}, "pt": {"title": "Central de Justiça", "subtitle": "O catálogo-fórum da família ARA 15xx — justiça, direitos e sociedade. Navegue pelos 99 agentes ara1500–ara1598 por linguagem e tema, ou busque por nome ou número; só links, sem chamadas de rede do servidor desta página.", "search": "Buscar no catálogo", "placeholder": "Tente: consumer, mediation, consumidor, 1598…", "all": "Todos os temas", "all_langs": "Todas as linguagens", "agents": "agentes", "themes": "temas", "languages": "linguagens", "showing": "Mostrando", "of": "de", "open": "Abrir no GitHub", "catalog_note": "Nomes e funções dos agentes aparecem exatamente como definidos no plano da família; os rótulos de tema são traduzidos só para exibição.", "try_title": "Buscar via JSON", "tryhint": "Envie um JSON como {\"query\":\"\",\"lang\":\"Rust\",\"theme\":\"process\"} para a API local, ou use os filtros acima.", "run": "Buscar", "ok": "Busca atualizada.", "err": "JSON inválido.", "disclaimer": "Ressalva jurídica: este hub e os agentes que ele cataloga oferecem apenas informação geral e ferramentas de organização. Não são aconselhamento jurídico e não substituem advogado, defensoria pública, tribunal ou órgão oficial. Leis e prazos variam por lugar e mudam com o tempo — confirme seu caso com um profissional qualificado.", "limits": "Limites honestos: este hub é um catálogo embutido e offline de ara1500–ara1598. Ele não confere se um repositório está online ou atualizado; os links do GitHub só abrem quando você clica."}, "es": {"title": "Central de Justicia", "subtitle": "El catálogo-palacio de justicia de la familia ARA 15xx — justicia, derechos y sociedad. Recorre los 99 agentes ara1500–ara1598 por lenguaje y tema, o busca por nombre o número; solo enlaces, sin llamadas de red del servidor de esta página.", "search": "Buscar en el catálogo", "placeholder": "Prueba: consumer, mediation, consumidor, 1598…", "all": "Todos los temas", "all_langs": "Todos los lenguajes", "agents": "agentes", "themes": "temas", "languages": "lenguajes", "showing": "Mostrando", "of": "de", "open": "Abrir en GitHub", "catalog_note": "Los nombres y funciones de los agentes se muestran tal como se definieron en el plan de la familia; las etiquetas de tema se traducen solo para mostrarlas.", "try_title": "Buscar vía JSON", "tryhint": "Envía un JSON como {\"query\":\"\",\"lang\":\"Rust\",\"theme\":\"process\"} a la API local, o usa los filtros de arriba.", "run": "Buscar", "ok": "Búsqueda actualizada.", "err": "JSON no válido.", "disclaimer": "Aviso legal: este centro y los agentes que cataloga ofrecen solo información general y herramientas de organización. No son asesoramiento jurídico y no reemplazan a un abogado, defensor público, tribunal u organismo oficial. Las leyes y plazos varían según el lugar y cambian con el tiempo: confirma tu caso con un profesional cualificado.", "limits": "Límites honestos: este centro es un catálogo integrado y sin conexión de ara1500–ara1598. No comprueba si un repositorio está en línea o actualizado; los enlaces de GitHub solo se abren cuando haces clic."}};
const THEME_I18N={"en":{"consumer":"Consumer & Contracts","process":"Courts & Process","housing":"Housing & Neighbors","work":"Work & Labor","digital":"Privacy & Digital","civic":"Civic & Public Life","family":"Family & Inheritance","property":"Property & Registry","mobility":"Traffic & Mobility","health":"Health Rights","inclusion":"Inclusion & Protection","education":"Education Rights","business":"Business & NGOs","creators":"Creators & IP","environment":"Animals & Environment"},"pt":{"consumer":"Consumidor & Contratos","process":"Tribunais & Processo","housing":"Moradia & Vizinhança","work":"Trabalho","digital":"Privacidade & Digital","civic":"Vida Cívica & Pública","family":"Família & Herança","property":"Imóveis & Registro","mobility":"Trânsito & Mobilidade","health":"Direitos em Saúde","inclusion":"Inclusão & Proteção","education":"Direitos na Educação","business":"Negócios & ONGs","creators":"Criadores & PI","environment":"Animais & Ambiente"},"es":{"consumer":"Consumo & Contratos","process":"Tribunales & Proceso","housing":"Vivienda & Vecindario","work":"Trabajo","digital":"Privacidad & Digital","civic":"Vida Cívica & Pública","family":"Familia & Herencia","property":"Inmuebles & Registro","mobility":"Tráfico & Movilidad","health":"Derechos en Salud","inclusion":"Inclusión & Protección","education":"Derechos en Educación","business":"Negocios & ONG","creators":"Creadores & PI","environment":"Animales & Ambiente"}};
let lang=localStorage.getItem("ara1599-lang")||"en"; if(!I18N[lang])lang="en";
let data=null,theme="",flang="";
function esc(s){return s.replace(/&/g,"&amp;").replace(/</g,"&lt;");}
function themeName(t){return (THEME_I18N[lang]&&THEME_I18N[lang][t])||t;}
function apply(){document.documentElement.lang=lang==="pt"?"pt-BR":lang;
 document.querySelectorAll("[data-i18n]").forEach(e=>e.textContent=I18N[lang][e.dataset.i18n]);
 document.querySelectorAll("[data-lang]").forEach(b=>b.classList.toggle("on",b.dataset.lang===lang));
 document.getElementById("q").placeholder=I18N[lang].placeholder; if(data)render();}
function render(){const t=I18N[lang];
 document.getElementById("st-total").textContent=data.total;
 document.getElementById("st-themes").textContent=data.themes.length;
 const byLang={}; data.languages.forEach(x=>byLang[x.lang]=x.count);
 document.getElementById("st-go").textContent=byLang["Go"]||0;
 document.getElementById("st-ts").textContent=byLang["TypeScript"]||0;
 document.getElementById("st-py").textContent=byLang["Python"]||0;
 document.getElementById("st-rs").textContent=byLang["Rust"]||0;
 document.getElementById("st-showing").textContent=data.count;
 document.getElementById("st-showing-lab").textContent=t.showing+" "+data.count+" "+t.of+" "+data.total;
 const la=document.getElementById("langs");
 la.innerHTML='<button data-flang="" class="'+(flang===""?"on":"")+'">'+t.all_langs+" · "+data.total+"</button>"+
  data.languages.map(x=>'<button data-flang="'+esc(x.lang)+'" class="'+(flang===x.lang?"on":"")+'">'+esc(x.lang)+" · "+x.count+"</button>").join("");
 la.querySelectorAll("[data-flang]").forEach(b=>b.onclick=()=>{flang=b.dataset.flang;load();});
 const th=document.getElementById("themes");
 th.innerHTML='<button data-theme="" class="'+(theme===""?"on":"")+'">'+t.all+" · "+data.total+"</button>"+
  data.themes.map(x=>'<button data-theme="'+esc(x.theme)+'" class="'+(theme===x.theme?"on":"")+'">'+esc(themeName(x.theme))+" · "+x.count+"</button>").join("");
 th.querySelectorAll("[data-theme]").forEach(b=>b.onclick=()=>{theme=b.dataset.theme;load();});
 document.getElementById("grid").innerHTML=data.agents.map(a=>'<article class="agent"><div class="num">'+a.n+'</div><div class="tag">'+esc(themeName(a.theme))+" · "+esc(a.lang)+'</div><h3>'+esc(a.name)+'</h3><p>'+esc(a.desc)+'</p><a href="'+a.url+'" target="_blank" rel="noopener">'+t.open+" ↗</a></article>").join("");}
async function load(){const q=document.getElementById("q").value;
 const r=await fetch("/api/catalog?q="+encodeURIComponent(q)+"&lang="+encodeURIComponent(flang)+"&theme="+encodeURIComponent(theme));
 data=await r.json(); render();}
document.querySelectorAll("[data-lang]").forEach(b=>b.onclick=()=>{lang=b.dataset.lang;localStorage.setItem("ara1599-lang",lang);apply();});
document.getElementById("q").addEventListener("input",load);
document.getElementById("run").onclick=async()=>{try{const r=await fetch("/api/search",{method:"POST",headers:{"Content-Type":"application/json"},body:document.getElementById("input").value});
 if(!r.ok)throw 0; data=await r.json(); theme=data.theme||""; flang=data.lang||""; render(); document.getElementById("msg").textContent=I18N[lang].ok;}
 catch(e){document.getElementById("msg").textContent=I18N[lang].err;}};
document.getElementById("input").value=JSON.stringify({query:"",lang:"Rust",theme:"process"},null,2);
fetch("/api/demo").then(r=>r.json()).then(d=>{data=d;apply();}); apply();
</script></body></html>
"##;
