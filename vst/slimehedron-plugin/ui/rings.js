// KNOBS AND THEIR RINGS (spec 2026-12-30, idea 2). Four slimes can move a knob by themselves: drag one onto a knob (or tap it, then
// the knob). A ring grows round the knob from where it stands to how far it goes; drag the ring to change that, down to nothing to
// take it off. The white dot is where the sound is right now. The engine's side: slimehedron-core/src/studio/ring.rs.
'use strict';
const RING_SRC=[['wobble','blue','#3fa9dc','a slow wave, up and down in time with the song'],['slime','pear','#7cb82f','how full the tank is'],
  ['hits','pink','#f2709c','jumps with every note, then falls'],['dice','violet','#9466dd','a new place every beat']];
const KNOBS=new Set([21,22,23,24,25,28,29,30,50,51,52,89]),KB={};
let ARM=-1,ringHeld=null;
const TAU=Math.PI*2,A0=.75*Math.PI,SWEEP=1.5*Math.PI,kAng=v=>A0+SWEEP*v,kPt=(r,v)=>[55+r*Math.cos(kAng(v)),55+r*Math.sin(kAng(v))],cl01=v=>Math.max(0,Math.min(1,v));
const kArc=(r,a,b)=>{if(b<a)[a,b]=[b,a];const p=kPt(r,a),q=kPt(r,b);return `M${p[0].toFixed(2)} ${p[1].toFixed(2)}A${r} ${r} 0 ${(b-a)*SWEEP>Math.PI?1:0} 1 ${q[0].toFixed(2)} ${q[1].toFixed(2)}`;};
const kNorm=(p,v)=>(v-p.min)/(p.max-p.min||1);
const ringsOf=id=>(ST&&ST.rings||[]).filter(r=>r[0]===id);
function ringsRead(list){ST.rings=(list||[]).map(r=>r.slice());if(ringHeld){const r=ST.rings.find(q=>q[0]===ringHeld[0]&&q[1]===ringHeld[1]);if(r)r[2]=ringHeld[2];else if(ringHeld[2])ST.rings.push(ringHeld.slice());}
  const k=JSON.stringify(ST.rings);if(k!==ringsRead.k){ringsRead.k=k;for(const id in KB)KB[id].draw();trayPaint();}}
function ringSet(id,src,d,quiet){d=Math.max(-1,Math.min(1,d));if(Math.abs(d)<.02)d=0;const i=ST.rings.findIndex(r=>r[0]===id&&r[1]===src);
  if(i>=0){if(d||quiet)ST.rings[i][2]=d;else ST.rings.splice(i,1);}else if(d)ST.rings.push([id,src,d]);
  send(`ring ${id} ${src} ${d.toFixed(4)}`);paramsSoon=performance.now()+150;ringsRead.k='';KB[id].draw();trayPaint();}
// a new ring reaches a third of the way, toward the side with room
function ringAdd(id,src){const v=kNorm(BYID[id],ST.p[id]);if(!ST.rings.some(r=>r[0]===id&&r[1]===src))ringSet(id,src,v>.6?-.35:.35);}
function knob(p){
  const c=document.createElement('div');c.className='kb';c.dataset.id=p.id;
  c.innerHTML='<svg viewBox="0 0 110 110" role="slider" tabindex="0" aria-valuemin="0" aria-valuemax="100"><path class="track"/><path class="val"/><circle class="face" cx="55" cy="55" r="24"/><line class="hand"/><g class="rgs"></g><circle class="now" r="4.5" visibility="hidden"/></svg><b></b><span></span>';
  const svg=c.firstChild,[track,val]=svg.querySelectorAll('path'),hand=svg.querySelector('.hand'),rgs=svg.querySelector('.rgs'),now=svg.querySelector('.now');
  c.children[1].textContent=p.name;svg.setAttribute('aria-label',p.name);c.title=p.name+': drag up or down. double click: back to normal';track.setAttribute('d',kArc(31,0,1));
  const v01=()=>cl01(kNorm(p,ST.p[p.id])),put=x=>{const v=p.min+cl01(x)*(p.max-p.min);held[p.id]={v};setP(p.id,v);};
  const let_go=()=>setTimeout(()=>{held[p.id]=null;},300);
  const rad=i=>39+i*5.2;
  let ends=[];
  function draw(){if(!ST||!ST.p)return;const v=v01(),R=ringsOf(p.id);
    val.setAttribute('d',v>.004?kArc(31,0,v):'');const a=kPt(9,v),b=kPt(20,v);hand.setAttribute('x1',a[0]);hand.setAttribute('y1',a[1]);hand.setAttribute('x2',b[0]);hand.setAttribute('y2',b[1]);
    c.children[2].textContent=fmt(p,ST.p[p.id]);svg.setAttribute('aria-valuenow',Math.round(v*100));svg.setAttribute('aria-valuetext',c.children[2].textContent);
    ends=R.map((r,i)=>[r[1],...kPt(rad(i),cl01(v+r[2]))]);
    if(rgs.childElementCount!==R.length*2){rgs.innerHTML=R.map(()=>'<path class="rg"/><circle class="tip" r="5.5" role="slider" tabindex="0" aria-valuemin="-100" aria-valuemax="100"/>').join('');}
    R.forEach((r,i)=>{const [n,,col]=RING_SRC[r[1]],path=rgs.children[2*i],tip=rgs.children[2*i+1];path.setAttribute('d',kArc(rad(i),v,cl01(v+r[2])));path.style.stroke=col;tip.style.fill=col;
      tip.setAttribute('cx',ends[i][1]);tip.setAttribute('cy',ends[i][2]);tip.dataset.src=r[1];tip.setAttribute('aria-label',n+' on '+p.name);tip.setAttribute('aria-valuenow',Math.round(r[2]*100));});
    now.setAttribute('visibility',R.length?'visible':'hidden');dot();}
  function dot(){const R=ringsOf(p.id);if(!R.length||!FR||!FR.src)return;const q=kPt(31,cl01(v01()+R.reduce((s,r)=>s+r[2]*FR.src[r[1]],0)));now.setAttribute('cx',q[0].toFixed(1));now.setAttribute('cy',q[1].toFixed(1));}
  // where a press landed: outside the face, on a knob with rings, it takes the ring whose end is nearest
  const at=e=>{const r=svg.getBoundingClientRect(),k=110/r.width;return [(e.clientX-r.left)*k,(e.clientY-r.top)*k];};
  const ringAt=e=>{if(!ends.length)return -1;const [x,y]=at(e);if(Math.hypot(x-55,y-55)<35)return -1;let b=ends[0];for(const q of ends)if(Math.hypot(x-q[1],y-q[2])<Math.hypot(x-b[1],y-b[2]))b=q;return b[0];};
  let G=null;
  const depth=src=>{const r=ringsOf(p.id).find(q=>q[1]===src);return r?r[2]:0;};
  svg.addEventListener('pointerdown',e=>{if(e.button||!ST)return;let src=ringAt(e);if(ARM>=0){src=ARM;ringAdd(p.id,src);arm(-1);}
    try{svg.setPointerCapture(e.pointerId);}catch(x){}G={y:e.clientY,src,v:src>=0?depth(src):v01()};if(src>=0)ringHeld=[p.id,src,G.v];});
  svg.addEventListener('pointermove',e=>{if(!G)return;const d=(G.y-e.clientY)/(e.shiftKey?700:150);if(!d&&!G.on)return;G.on=true;
    if(G.src>=0){ringHeld=[p.id,G.src,Math.max(-1,Math.min(1,G.v+d))];ringSet(p.id,G.src,G.v+d,true);}else put(G.v+d);});
  const up=()=>{if(!G)return;const g=G;G=null;if(g.src>=0){ringHeld=null;if(g.on)ringSet(p.id,g.src,depth(g.src));}else let_go();};
  svg.addEventListener('pointerup',up);svg.addEventListener('lostpointercapture',up);
  svg.addEventListener('dblclick',e=>{const s=ringAt(e);if(s>=0)ringSet(p.id,s,0);else{setP(p.id,p.def);let_go();}});
  svg.addEventListener('keydown',e=>{const tip=e.target.closest('.tip'),d={ArrowUp:.05,ArrowRight:.05,ArrowDown:-.05,ArrowLeft:-.05}[e.key];
    if(ARM>=0&&(e.key==='Enter'||e.key===' ')){e.preventDefault();ringAdd(p.id,ARM);arm(-1);return;}
    if(tip&&(e.key==='Delete'||e.key==='Backspace')){e.preventDefault();ringSet(p.id,+tip.dataset.src,0);svg.focus();return;}
    if(!d)return;e.preventDefault();if(tip)ringSet(p.id,+tip.dataset.src,depth(+tip.dataset.src)+d);else{put(v01()+d);let_go();}});
  painters[p.id]=draw;KB[p.id]={draw,dot,el:c};return c;}
function ringDots(){if(!ST||!ST.rings||!ST.rings.length)return;for(const id of new Set(ST.rings.map(r=>r[0])))if(KB[id]&&KB[id].el.offsetWidth)KB[id].dot();}
// THE TRAY: the four slimes, on the pages that have knobs (one tray, moved)
function arm(i){ARM=ARM===i?-1:i;document.body.classList.toggle('arming',ARM>=0);document.querySelectorAll('#tray .srcs button').forEach((b,k)=>{b.classList.toggle('on',k===ARM);b.setAttribute('aria-pressed',String(k===ARM));});trayPaint();}
let trayPaint=()=>{};
function trayWidget(){const t=document.createElement('div');t.id='tray';t.innerHTML='<svg width="0" height="0" style="position:absolute" aria-hidden="true"><defs><linearGradient id="kbGlass" x1="0" y1="0" x2="0" y2="1"><stop offset="0" stop-color="#fff"/><stop offset=".47" stop-color="#eef7fe"/><stop offset=".5" stop-color="#d6eafa"/><stop offset="1" stop-color="#f4fcff"/></linearGradient></defs></svg><div class="srcs" role="group" aria-label="slimes that move a knob"></div><p class="muted"></p>';
  const g=t.querySelector('.srcs'),say=t.querySelector('p'),speed=control(BYID[87]);t.appendChild(speed);
  RING_SRC.forEach(([n,im,col,tip],i)=>{const b=document.createElement('button');b.type='button';b.dataset.src=n;b.title=tip;b.style.setProperty('--sc',col);b.setAttribute('aria-pressed','false');b.innerHTML=`<img src="/mini-${im}.png" alt="" draggable="false"><span>${n}</span>`;
    let at=null,ghost=null,over=null;
    const drop=()=>{if(ghost)ghost.remove();if(over)over.classList.remove('want');document.body.classList.remove('arming');at=ghost=over=null;};
    b.addEventListener('pointerdown',e=>{if(e.button)return;at=[e.clientX,e.clientY];delete b.dataset.dragged;try{b.setPointerCapture(e.pointerId);}catch(x){}});
    b.addEventListener('pointermove',e=>{if(!at||(!ghost&&Math.hypot(e.clientX-at[0],e.clientY-at[1])<7))return;
      if(!ghost){if(ARM>=0)arm(-1);b.dataset.dragged=1;ghost=document.createElement('img');ghost.id='ghost';ghost.src=`/mini-${im}.png`;ghost.alt='';document.body.appendChild(ghost);document.body.classList.add('arming');}
      ghost.style.left=e.clientX+'px';ghost.style.top=e.clientY+'px';const el=document.elementFromPoint(e.clientX,e.clientY),k=el&&el.closest&&el.closest('.kb');
      if(k!==over){if(over)over.classList.remove('want');over=k;if(k)k.classList.add('want');}});
    b.addEventListener('pointerup',()=>{const k=over;if(ghost)drop();else at=null;if(k&&ST)ringAdd(+k.dataset.id,i);});b.addEventListener('pointercancel',drop);
    b.addEventListener('click',()=>{if(b.dataset.dragged){delete b.dataset.dragged;return;}arm(i);});
    g.appendChild(b);});
  trayPaint=()=>{const R=ST&&ST.rings||[];say.textContent=ARM>=0?'now tap a knob for '+RING_SRC[ARM][0]:R.length?'drag a ring up or down for how far it goes. all the way back takes it off.':'drag a slime onto a knob and it moves the knob for you.';
    speed.style.display=R.some(r=>r[1]===0)?'':'none';};
  trayPaint();document.addEventListener('keydown',e=>{if(e.key==='Escape'&&ARM>=0)arm(-1);});return t;}
