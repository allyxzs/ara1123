//! Trilingual page for ARA 1123 (EN default, PT, ES). Teal grounding kit:
//! interactive 5-4-3-2-1 circles are the hero component.
pub const PAGE: &str = r#"<!doctype html>
<html lang="en"><head><meta charset="utf-8"><meta name="viewport" content="width=device-width,initial-scale=1">
<title>ARA 1123 — Anxiety Support</title>
<style>
*{box-sizing:border-box}body{margin:0;font-family:system-ui,sans-serif;background:radial-gradient(900px 520px at 8% -10%,#0f766e,transparent),radial-gradient(820px 520px at 112% 112%,#134e4a,transparent),#03201c;color:#ecfdf9}
.wrap{max-width:1160px;margin:auto;padding:22px}header{display:flex;flex-wrap:wrap;gap:14px;align-items:center;justify-content:space-between}
.pill{display:inline-flex;flex-wrap:wrap;gap:6px;background:rgba(255,255,255,.08);border:1px solid rgba(255,255,255,.16);border-radius:999px;padding:6px;backdrop-filter:blur(12px)}
.pill button{border:0;border-radius:999px;padding:8px 16px;background:transparent;color:#ccfbf1;font-weight:700;cursor:pointer}
.pill button.on{background:linear-gradient(90deg,#2dd4bf,#14b8a6);color:#04211d}
h1{font-size:clamp(30px,5vw,54px);margin:18px 0 4px}.sub{color:#a7f3ea;max-width:760px;line-height:1.55}
.card{background:rgba(255,255,255,.07);border:1px solid rgba(255,255,255,.14);border-radius:28px;padding:24px;backdrop-filter:blur(14px);margin-top:18px}
.limits{border-color:rgba(45,212,191,.55);background:rgba(13,148,136,.14)}
.limits h2{margin:0 0 8px;font-size:20px;color:#5eead4}.limits p{margin:0;line-height:1.6;color:#e0fdf7}
.crisis{display:none;border:2px solid #f59e0b;background:rgba(245,158,11,.14);border-radius:24px;padding:20px;margin-top:16px}
.crisis.show{display:block}.crisis h3{margin:0 0 8px;color:#fcd34d;font-size:22px}.crisis p{margin:0;line-height:1.65}
.circles{display:flex;flex-wrap:wrap;gap:18px;align-items:flex-end;justify-content:center;padding:14px 0 4px}
.circle{border-radius:50%;border:2px solid rgba(94,234,212,.65);background:radial-gradient(circle at 35% 30%,rgba(94,234,212,.35),rgba(13,148,136,.12));display:flex;flex-direction:column;align-items:center;justify-content:center;cursor:pointer;color:#ecfdf9;transition:transform .15s,box-shadow .15s}
.circle:hover{transform:translateY(-3px)}.circle.done{border-color:#2dd4bf;box-shadow:0 0 26px rgba(45,212,191,.65)}
.circle b{font-size:44px;line-height:1}.dots{display:flex;gap:5px;margin-top:8px;flex-wrap:wrap;justify-content:center;max-width:80%}
.dot{width:13px;height:13px;border-radius:50%;border:2px solid #5eead4;background:transparent}
.dot.fill{background:#2dd4bf;box-shadow:0 0 10px #2dd4bf}
.sense{text-align:center;color:#99f6e4;font-weight:700;margin-top:8px}
.big{font-size:clamp(38px,6vw,62px);font-weight:800;line-height:1}
.grid{display:grid;grid-template-columns:repeat(auto-fit,minmax(220px,1fr));gap:14px}
.block{border-radius:22px;padding:18px;background:rgba(255,255,255,.06);border:1px solid rgba(94,234,212,.35)}
.block h3{margin:0 0 6px;color:#5eead4}.block .t{font-size:36px;font-weight:800}
.bar{height:14px;border-radius:99px;background:rgba(255,255,255,.14);overflow:hidden;margin-top:12px}
.bar i{display:block;height:100%;background:linear-gradient(90deg,#2dd4bf,#14b8a6);transition:width .25s}
label{display:block;font-weight:700;margin:14px 0 8px;color:#ccfbf1}
input[type=number]{width:120px;border-radius:14px;border:1px solid rgba(255,255,255,.25);background:#04211d;color:#ecfdf9;padding:12px;font-size:20px;font-weight:700}
input[type=range]{width:min(420px,100%);accent-color:#2dd4bf}
.btn{border:0;border-radius:999px;padding:13px 26px;font-weight:800;background:linear-gradient(90deg,#2dd4bf,#14b8a6);color:#04211d;cursor:pointer;margin-top:16px;font-size:16px}
.ghost{background:rgba(255,255,255,.1);color:#ccfbf1;border:1px solid rgba(255,255,255,.25)}
ul{line-height:1.7;padding-left:22px}.note{color:#99f6e4;font-size:14px;line-height:1.6;margin-top:16px}
.check{display:flex;flex-wrap:wrap;gap:10px;align-items:center;padding:12px 16px;border-radius:16px;background:rgba(255,255,255,.06);margin-top:10px;cursor:pointer}
.check input{width:20px;height:20px;accent-color:#14b8a6}
.row{display:flex;flex-wrap:wrap;gap:16px;align-items:center;justify-content:space-between}
</style></head><body><div class="wrap">
<header><div class="pill"><strong style="padding:8px 10px">ARA 1123</strong></div>
<nav class="pill"><button data-lang="en">EN</button><button data-lang="pt">PT</button><button data-lang="es">ES</button></nav></header>
<h1 data-i18n="title"></h1><p class="sub" data-i18n="subtitle"></p>
<section class="card limits"><h2 data-i18n="limits_title"></h2><p data-i18n="limits"></p></section>
<section class="card"><div class="row"><div><h2 data-i18n="hero_title" style="margin:0"></h2><p class="note" data-i18n="hero_hint" style="margin-top:6px"></p></div>
<div style="text-align:center"><div class="big"><span id="counted">0</span>/15</div><div class="note" data-i18n="counted" style="margin-top:2px"></div></div></div>
<div class="circles" id="circles"></div>
<div class="bar"><i id="groundbar" style="width:0%"></i></div>
<button class="btn ghost" id="reset" data-i18n="reset"></button></section>
<section class="card"><h2 data-i18n="form_title" style="margin-top:0"></h2>
<label data-i18n="minutes"></label><input type="number" id="minutes" min="2" max="30" value="6">
<label data-i18n="situation"></label><div class="pill" id="situations"></div>
<label><span data-i18n="intensity"></span> — <span id="intval" class="big" style="font-size:34px">8</span>/10 · <span id="band"></span></label>
<input type="range" id="intensity" min="1" max="10" value="8"><p class="note" data-i18n="intensity_hint"></p>
<br><button class="btn" id="build" data-i18n="build"></button><p id="msg" class="note"></p></section>
<section class="card"><div class="row"><h2 data-i18n="session_title" style="margin:0"></h2>
<div style="text-align:right"><div class="big" id="total">–</div><div class="note" data-i18n="total" style="margin-top:2px"></div></div></div>
<div class="crisis" id="crisis"><h3 data-i18n="crisis_title"></h3><p data-i18n="crisis"></p></div>
<div class="grid" id="blocks" style="margin-top:16px"></div>
<h3 data-i18n="card"></h3><ul id="card"></ul>
<h3 data-i18n="closing"></h3><p data-i18n="closing_text" style="line-height:1.65"></p>
<h3 data-i18n="checklist"></h3><div id="checks"></div>
<div class="bar"><i id="checkbar" style="width:0%"></i></div>
<p class="note"><span data-i18n="progress"></span>: <strong id="progress">0%</strong> <span id="donemsg"></span></p></section>
<p class="note" data-i18n="footer_note"></p></div>
<script>
const I18N={
en:{
  title:"Anxiety Support",
  subtitle:"A practical grounding kit for anxious moments: a 5-4-3-2-1 senses sequence, paced breathing, a card for your situation and a calm closing — sized to the minutes you have, private and offline.",
  limits_title:"Please read first — honest limits",
  limits:"Practical self-care support only. This is NOT therapy, does NOT diagnose anything and does NOT replace a mental-health professional. No effect is promised. If intensity feels high, or there is a crisis or any risk of hurting yourself or others, seek professional help, a trusted person and your local emergency service immediately (in Brazil, CVV 188 is free and available 24h).",
  crisis_title:"High intensity — support path first",
  crisis:"You declared a high intensity. Before or instead of this session, please reach out now: a mental-health professional, a trusted person, and your local emergency service if there is any risk of hurting yourself or others. In Brazil, CVV 188 is free, confidential and available 24h. You do not have to go through this alone.",
  hero_title:"Grounding 5-4-3-2-1",
  hero_hint:"Tap each circle once for every thing you notice: 5 you can see, 4 you can touch, 3 you can hear, 2 you can smell, 1 you can taste.",
  see:"see",
  touch:"touch",
  hear:"hear",
  smell:"smell",
  taste:"taste",
  reset:"Reset circles",
  counted:"noticed so far",
  form_title:"Build your session",
  minutes:"Minutes available (2–30)",
  situation:"Situation",
  intensity:"Self-declared intensity",
  intensity_hint:"Your own reading of this moment, 1 (mild) to 10 (very intense). It is not a diagnosis; at 7 or above the session shows the support path.",
  build:"Build session",
  sit_waiting:"Waiting",
  sit_crowd:"Crowd",
  sit_night:"Night",
  sit_work:"Work",
  sit_commute:"Commute",
  sit_home:"At home",
  band_low:"low",
  band_moderate:"moderate",
  band_high:"high",
  band_very_high:"very high",
  session_title:"Your session",
  total:"total duration",
  grounding:"Grounding 5-4-3-2-1",
  breathing:"Paced breathing",
  cycles:"cycles",
  inhale:"breathe in",
  exhale:"breathe out",
  pause:"quiet pause at the end",
  card:"Situation card",
  closing:"Closing",
  per_item:"per item",
  seconds:"seconds",
  checklist:"Progress checklist",
  progress:"Progress",
  done_msg:"Session complete. Be kind to yourself.",
  ok:"Session updated.",
  err:"Check the values: minutes 2–30, intensity 1–10.",
  wait_anchor:"Pick one fixed point to look at and describe it silently in detail.",
  wait_phone_down:"Put the phone face down until the session ends.",
  wait_timebox:"Decide the one small step you will take in the 10 minutes after the wait.",
  crowd_edge:"Move toward the edge of the crowd or a wall, where there is more space around you.",
  crowd_exit:"Locate the nearest exit or quieter corner so you know your way out.",
  crowd_one_focus:"Choose one neutral focus — a sign, a color, a sound — and return to it when attention scatters.",
  night_dim:"Dim the lights and keep the room cool and quiet during the session.",
  night_write_down:"Write the looping thought on paper and close the notebook; it can wait until morning.",
  night_screens:"Leave news and messages for tomorrow; keep the screen away during the session.",
  work_step_away:"Step away from the desk for the session — water, corridor or window.",
  work_one_task:"Write down the single next task, small enough to start in two minutes.",
  work_tell_someone:"If you can, tell a colleague you need a short pause; you do not owe details.",
  commute_seat:"Sit or stand where you can hold on comfortably and see the way out.",
  commute_count_stops:"Count the stops or landmarks left; name each one as it passes.",
  commute_plan_arrival:"Plan the first calm minute after arriving: water, fresh air, a message.",
  home_change_room:"Change rooms or step outside for fresh air during the session.",
  home_cold_water:"Hold something cold — a glass of water or a damp cloth — and notice the sensation.",
  home_message_friend:"Message a trusted person and say you are having a rough moment.",
  check_grounding:"Grounding 5-4-3-2-1 done",
  check_breathing:"Paced breathing done",
  check_card:"Situation card read",
  check_water:"Drank some water",
  check_next_step:"Chose one small next step",
  check_support_person:"Contacted a trusted person or professional help",
  closing_text:"Close by naming where you are, what time it is and one small next step. If intensity stays high, use the support path above instead of repeating sessions.",
  footer_note:"Local and private: everything runs on 127.0.0.1, offline, with no telemetry and no cloud. Nothing you type leaves this machine."
},
pt:{
  title:"Apoio de Ansiedade",
  subtitle:"Um kit prático de grounding para momentos de ansiedade: sequência dos sentidos 5-4-3-2-1, respiração ritmada, um cartão para a sua situação e um fechamento calmo — no tamanho dos minutos que você tem, privado e offline.",
  limits_title:"Leia antes — limites honestos",
  limits:"Apoio prático de autocuidado apenas. Isto NÃO é terapia, NÃO diagnostica nada e NÃO substitui um profissional de saúde mental. Nenhum efeito é prometido. Se a intensidade estiver alta, ou houver crise ou qualquer risco de se machucar ou machucar outros, procure ajuda profissional, uma pessoa de confiança e o serviço de emergência local imediatamente (no Brasil, o CVV 188 é gratuito e funciona 24h).",
  crisis_title:"Intensidade alta — caminho de ajuda primeiro",
  crisis:"Você declarou intensidade alta. Antes ou em vez desta sessão, procure ajuda agora: um profissional de saúde mental, uma pessoa de confiança e o serviço de emergência local se houver qualquer risco de se machucar ou machucar outros. No Brasil, o CVV 188 é gratuito, sigiloso e funciona 24h. Você não precisa passar por isso sozinho(a).",
  hero_title:"Grounding 5-4-3-2-1",
  hero_hint:"Toque cada círculo uma vez para cada coisa que notar: 5 que você vê, 4 que toca, 3 que ouve, 2 que cheira, 1 que saboreia.",
  see:"ver",
  touch:"tocar",
  hear:"ouvir",
  smell:"cheirar",
  taste:"saborear",
  reset:"Reiniciar círculos",
  counted:"notados até agora",
  form_title:"Monte sua sessão",
  minutes:"Minutos disponíveis (2–30)",
  situation:"Situação",
  intensity:"Intensidade autodeclarada",
  intensity_hint:"Sua própria leitura deste momento, de 1 (leve) a 10 (muito intensa). Não é um diagnóstico; a partir de 7 a sessão mostra o caminho de ajuda.",
  build:"Montar sessão",
  sit_waiting:"Espera",
  sit_crowd:"Multidão",
  sit_night:"Noite",
  sit_work:"Trabalho",
  sit_commute:"Deslocamento",
  sit_home:"Em casa",
  band_low:"baixa",
  band_moderate:"moderada",
  band_high:"alta",
  band_very_high:"muito alta",
  session_title:"Sua sessão",
  total:"duração total",
  grounding:"Grounding 5-4-3-2-1",
  breathing:"Respiração ritmada",
  cycles:"ciclos",
  inhale:"inspire",
  exhale:"expire",
  pause:"pausa silenciosa no fim",
  card:"Cartão da situação",
  closing:"Fechamento",
  per_item:"por item",
  seconds:"segundos",
  checklist:"Checklist de progresso",
  progress:"Progresso",
  done_msg:"Sessão concluída. Seja gentil com você.",
  ok:"Sessão atualizada.",
  err:"Confira os valores: minutos de 2 a 30, intensidade de 1 a 10.",
  wait_anchor:"Escolha um ponto fixo para olhar e descreva-o em silêncio, em detalhe.",
  wait_phone_down:"Deixe o celular virado para baixo até a sessão terminar.",
  wait_timebox:"Decida o único passo pequeno que dará nos 10 minutos depois da espera.",
  crowd_edge:"Mova-se para a borda da multidão ou perto de uma parede, onde há mais espaço ao redor.",
  crowd_exit:"Localize a saída mais próxima ou um canto mais tranquilo, para saber seu caminho.",
  crowd_one_focus:"Escolha um foco neutro — uma placa, uma cor, um som — e volte a ele quando a atenção dispersar.",
  night_dim:"Diminua as luzes e mantenha o quarto fresco e silencioso durante a sessão.",
  night_write_down:"Escreva o pensamento que gira no papel e feche o caderno; ele pode esperar até de manhã.",
  night_screens:"Deixe notícias e mensagens para amanhã; mantenha a tela longe durante a sessão.",
  work_step_away:"Afaste-se da mesa durante a sessão — água, corredor ou janela.",
  work_one_task:"Anote a única próxima tarefa, pequena o bastante para começar em dois minutos.",
  work_tell_someone:"Se puder, avise um colega que precisa de uma pausa curta; você não deve detalhes.",
  commute_seat:"Sente-se ou fique onde possa se segurar com conforto e ver a saída.",
  commute_count_stops:"Conte as paradas ou pontos de referência que faltam; nomeie cada um ao passar.",
  commute_plan_arrival:"Planeje o primeiro minuto calmo ao chegar: água, ar fresco, uma mensagem.",
  home_change_room:"Troque de cômodo ou saia para tomar ar fresco durante a sessão.",
  home_cold_water:"Segure algo gelado — um copo de água ou um pano úmido — e note a sensação.",
  home_message_friend:"Mande mensagem para uma pessoa de confiança e diga que está num momento difícil.",
  check_grounding:"Grounding 5-4-3-2-1 concluído",
  check_breathing:"Respiração ritmada concluída",
  check_card:"Cartão da situação lido",
  check_water:"Bebi um pouco de água",
  check_next_step:"Escolhi um próximo passo pequeno",
  check_support_person:"Falei com uma pessoa de confiança ou ajuda profissional",
  closing_text:"Feche nomeando onde você está, que horas são e um próximo passo pequeno. Se a intensidade continuar alta, use o caminho de ajuda acima em vez de repetir sessões.",
  footer_note:"Local e privado: tudo roda em 127.0.0.1, offline, sem telemetria e sem nuvem. Nada do que você digita sai desta máquina."
},
es:{
  title:"Apoyo para la Ansiedad",
  subtitle:"Un kit práctico de grounding para momentos de ansiedad: secuencia de los sentidos 5-4-3-2-1, respiración acompasada, una tarjeta para tu situación y un cierre tranquilo — del tamaño de los minutos que tienes, privado y sin conexión.",
  limits_title:"Lee antes — límites honestos",
  limits:"Apoyo práctico de autocuidado solamente. Esto NO es terapia, NO diagnostica nada y NO sustituye a un profesional de salud mental. No se promete ningún efecto. Si la intensidad es alta, o hay una crisis o cualquier riesgo de lastimarte o lastimar a otros, busca ayuda profesional, una persona de confianza y el servicio de emergencia local de inmediato (en Brasil, el CVV 188 es gratuito y funciona las 24 h).",
  crisis_title:"Intensidad alta — primero la ruta de ayuda",
  crisis:"Declaraste una intensidad alta. Antes de esta sesión, o en su lugar, busca ayuda ahora: un profesional de salud mental, una persona de confianza y el servicio de emergencia local si hay cualquier riesgo de lastimarte o lastimar a otros. En Brasil, el CVV 188 es gratuito, confidencial y funciona las 24 h. No tienes que pasar por esto en soledad.",
  hero_title:"Grounding 5-4-3-2-1",
  hero_hint:"Toca cada círculo una vez por cada cosa que notes: 5 que ves, 4 que tocas, 3 que oyes, 2 que hueles, 1 que saboreas.",
  see:"ver",
  touch:"tocar",
  hear:"oír",
  smell:"oler",
  taste:"saborear",
  reset:"Reiniciar círculos",
  counted:"notados hasta ahora",
  form_title:"Arma tu sesión",
  minutes:"Minutos disponibles (2–30)",
  situation:"Situación",
  intensity:"Intensidad autodeclarada",
  intensity_hint:"Tu propia lectura de este momento, de 1 (leve) a 10 (muy intensa). No es un diagnóstico; desde 7 la sesión muestra la ruta de ayuda.",
  build:"Armar sesión",
  sit_waiting:"Espera",
  sit_crowd:"Multitud",
  sit_night:"Noche",
  sit_work:"Trabajo",
  sit_commute:"Desplazamiento",
  sit_home:"En casa",
  band_low:"baja",
  band_moderate:"moderada",
  band_high:"alta",
  band_very_high:"muy alta",
  session_title:"Tu sesión",
  total:"duración total",
  grounding:"Grounding 5-4-3-2-1",
  breathing:"Respiración acompasada",
  cycles:"ciclos",
  inhale:"inhala",
  exhale:"exhala",
  pause:"pausa en silencio al final",
  card:"Tarjeta de la situación",
  closing:"Cierre",
  per_item:"por ítem",
  seconds:"segundos",
  checklist:"Lista de progreso",
  progress:"Progreso",
  done_msg:"Sesión completada. Sé amable contigo.",
  ok:"Sesión actualizada.",
  err:"Revisa los valores: minutos de 2 a 30, intensidad de 1 a 10.",
  wait_anchor:"Elige un punto fijo para mirar y descríbelo en silencio, con detalle.",
  wait_phone_down:"Deja el teléfono boca abajo hasta que termine la sesión.",
  wait_timebox:"Decide el único paso pequeño que darás en los 10 minutos después de la espera.",
  crowd_edge:"Muévete hacia el borde de la multitud o cerca de una pared, donde hay más espacio alrededor.",
  crowd_exit:"Localiza la salida más cercana o un rincón más tranquilo, para conocer tu camino.",
  crowd_one_focus:"Elige un foco neutro — un cartel, un color, un sonido — y vuelve a él cuando la atención se disperse.",
  night_dim:"Baja las luces y mantén la habitación fresca y en silencio durante la sesión.",
  night_write_down:"Escribe el pensamiento que gira en papel y cierra el cuaderno; puede esperar hasta la mañana.",
  night_screens:"Deja las noticias y los mensajes para mañana; mantén la pantalla lejos durante la sesión.",
  work_step_away:"Aléjate del escritorio durante la sesión: agua, pasillo o ventana.",
  work_one_task:"Anota la única tarea siguiente, lo bastante pequeña para empezar en dos minutos.",
  work_tell_someone:"Si puedes, avisa a un colega que necesitas una pausa corta; no debes detalles.",
  commute_seat:"Siéntate o quédate donde puedas sujetarte con comodidad y ver la salida.",
  commute_count_stops:"Cuenta las paradas o referencias que faltan; nombra cada una al pasar.",
  commute_plan_arrival:"Planifica el primer minuto tranquilo al llegar: agua, aire fresco, un mensaje.",
  home_change_room:"Cambia de habitación o sal a tomar aire fresco durante la sesión.",
  home_cold_water:"Sostén algo frío — un vaso de agua o un paño húmedo — y nota la sensación.",
  home_message_friend:"Escribe a una persona de confianza y dile que estás en un momento difícil.",
  check_grounding:"Grounding 5-4-3-2-1 completado",
  check_breathing:"Respiración acompasada completada",
  check_card:"Tarjeta de la situación leída",
  check_water:"Bebí un poco de agua",
  check_next_step:"Elegí un paso siguiente pequeño",
  check_support_person:"Contacté a una persona de confianza o ayuda profesional",
  closing_text:"Cierra nombrando dónde estás, qué hora es y un paso siguiente pequeño. Si la intensidad sigue alta, usa la ruta de ayuda de arriba en vez de repetir sesiones.",
  footer_note:"Local y privado: todo funciona en 127.0.0.1, sin conexión, sin telemetría y sin nube. Nada de lo que escribes sale de esta máquina."
}};
const SENSES=[["see",5,196],["touch",4,172],["hear",3,150],["smell",2,130],["taste",1,112]];
const SITS=["waiting","crowd","night","work","commute","home"];
let lang=localStorage.getItem("ara1123-lang")||"en"; if(!I18N[lang])lang="en";
let data=null, sit="crowd", counts=[0,0,0,0,0];
function mmss(s){return Math.floor(s/60)+":"+String(s%60).padStart(2,"0");}
function bandKey(v){return v>=9?"band_very_high":v>=7?"band_high":v>=4?"band_moderate":"band_low";}
function drawCircles(){const t=I18N[lang];
 document.getElementById("circles").innerHTML=SENSES.map((s,i)=>{
  const dots=Array.from({length:s[1]},(_,j)=>'<span class="dot'+(j<counts[i]?" fill":"")+'"></span>').join("");
  return '<div><button class="circle'+(counts[i]>=s[1]?" done":"")+'" data-circle="'+i+'" style="width:'+s[2]+'px;height:'+s[2]+'px" aria-label="'+t[s[0]]+'"><b>'+(s[1]-counts[i])+'</b><span class="dots">'+dots+'</span></button><div class="sense">'+s[1]+" · "+t[s[0]]+'</div></div>';}).join("");
 document.querySelectorAll("[data-circle]").forEach(b=>b.onclick=()=>{const i=+b.dataset.circle;
  if(counts[i]<SENSES[i][1])counts[i]++; drawCircles();});
 const total=counts.reduce((a,b)=>a+b,0);
 document.getElementById("counted").textContent=total;
 document.getElementById("groundbar").style.width=(total/15*100)+"%";}
function drawSits(){const t=I18N[lang];
 document.getElementById("situations").innerHTML=SITS.map(s=>'<button data-sit="'+s+'" class="'+(s===sit?"on":"")+'">'+t["sit_"+s]+"</button>").join("");
 document.querySelectorAll("[data-sit]").forEach(b=>b.onclick=()=>{sit=b.dataset.sit;drawSits();});}
function render(){if(!data)return;const t=I18N[lang];
 document.getElementById("total").textContent=mmss(data.total_secs);
 document.getElementById("crisis").classList.toggle("show",!!data.support_path);
 const steps=data.grounding.map(g=>g.count+" "+t[g.sense]+" ("+g.secs_per_item+"s "+t.per_item+")").join(" · ");
 const blocks=[[t.grounding,data.grounding_secs,steps],
  [t.breathing,data.breathing_secs,"<strong>"+data.breathing_cycles+" "+t.cycles+"</strong> · "+data.inhale_secs+"s "+t.inhale+" / "+data.exhale_secs+"s "+t.exhale+" · "+data.breathing_pause_secs+"s "+t.pause],
  [t.card,data.card_secs,t["sit_"+data.situation]],
  [t.closing,data.closing_secs,""]];
 document.getElementById("blocks").innerHTML=blocks.map(b=>'<div class="block"><h3>'+b[0]+'</h3><div class="t">'+mmss(b[1])+'</div><p class="note">'+b[2]+"</p></div>").join("");
 document.getElementById("card").innerHTML=data.card.map(k=>"<li>"+t[k]+"</li>").join("");
 document.getElementById("checks").innerHTML=data.checklist.map(k=>'<label class="check"><input type="checkbox" data-check> '+t[k]+"</label>").join("");
 document.querySelectorAll("[data-check]").forEach(c=>c.onchange=progress); progress();}
function progress(){const all=document.querySelectorAll("[data-check]");
 const done=[...all].filter(c=>c.checked).length;
 const pct=all.length?Math.round(done/all.length*100):0;
 document.getElementById("progress").textContent=pct+"%";
 document.getElementById("checkbar").style.width=pct+"%";
 document.getElementById("donemsg").textContent=pct===100?I18N[lang].done_msg:"";}
function apply(){document.documentElement.lang=lang==="pt"?"pt-BR":lang;
 document.querySelectorAll("[data-i18n]").forEach(e=>e.textContent=I18N[lang][e.dataset.i18n]);
 document.querySelectorAll("[data-lang]").forEach(b=>b.classList.toggle("on",b.dataset.lang===lang));
 document.getElementById("band").textContent=I18N[lang][bandKey(+document.getElementById("intensity").value)];
 drawCircles(); drawSits(); render();}
document.querySelectorAll("[data-lang]").forEach(b=>b.onclick=()=>{lang=b.dataset.lang;localStorage.setItem("ara1123-lang",lang);apply();});
document.getElementById("reset").onclick=()=>{counts=[0,0,0,0,0];drawCircles();};
document.getElementById("intensity").oninput=e=>{document.getElementById("intval").textContent=e.target.value;
 document.getElementById("band").textContent=I18N[lang][bandKey(+e.target.value)];};
document.getElementById("build").onclick=async()=>{try{
  const body={minutes:+document.getElementById("minutes").value,situation:sit,intensity:+document.getElementById("intensity").value};
  const r=await fetch("/api/support",{method:"POST",headers:{"Content-Type":"application/json"},body:JSON.stringify(body)});
  if(!r.ok)throw 0; data=await r.json(); render();
  document.getElementById("msg").textContent=I18N[lang].ok;}
 catch(e){document.getElementById("msg").textContent=I18N[lang].err;}};
fetch("/api/demo").then(r=>r.json()).then(d=>{data=d;sit=d.situation;apply();});
apply();
</script></body></html>
"#;
