// ============================================================================================
//  DRAW ANYTHING AND IT RINGS, in the plugin (ADR 0021, 0023). The sums are the site's own file (doodle.js): the outline of
//  what was drawn and how that shape shakes. The engine gets the answer as one line (`draw poly/ratios/modes/scale/ink`,
//  read by tank/drawn.rs), keeps it with the song, and plays it with no window open. Here: the paper, and the drum.
//  Nothing in this window makes a sound: all of it comes out of the DAW.
// ============================================================================================
const INK=['#5b46a8','#ff6f9c','#ff9d3d','#ffcf33','#5cc46a','#3fa9e8'];
const drawnOn=()=>!!FR&&FR.imp===5&&!!DR.poly;
const DR={gen:0,ink:'',poly:null,lines:[],D:null,q:new Float64Array(16),v:new Float64Array(16),H:null,shake:false,last:0,turn:0,w:0,sway:0,fl:[],calm:matchMedia('(prefers-reduced-motion:reduce)')};
const DP={ca:1,sa:0,ct:1,st:0,d3:false};
// ---- the sums, off the page's own thread; one at a time, and only the newest waits ----
const SUM={w:null,busy:null,next:null};
function sums(poly,cb){SUM.next={poly,cb};sumRun();}
function sumRun(){if(SUM.busy||!SUM.next)return;const j=SUM.busy=SUM.next;SUM.next=null;const done=D=>{SUM.busy=null;j.cb(D);sumRun();},own=()=>setTimeout(()=>done(DOODLE.solve(j.poly)),0);
  if(SUM.w===false){own();return;}
  try{if(!SUM.w)SUM.w=new Worker('/doodle.js');SUM.w.onmessage=e=>done(e.data.D);SUM.w.onerror=()=>{SUM.w=false;if(SUM.busy===j)own();};SUM.w.postMessage({poly:j.poly});}catch(e){SUM.w=false;own();}}
// ---- a drawing as text: whole numbers -1000..1000, at most 24 lines and 700 points (the site's doodPack) ----
function inkOf(st){let left=700;const all=st.flatMap(s=>s.p);if(!all.length)return '';let a=1e9,b=1e9,c=-1e9,d=-1e9;for(const p of all){a=Math.min(a,p[0]);b=Math.min(b,p[1]);c=Math.max(c,p[0]);d=Math.max(d,p[1]);}const k=2000/(Math.max(c-a,d-b)||1);
  return st.slice(0,24).map(s=>{let p=DOODLE.thin(s.p.map(q=>[Math.round((q[0]-(a+c)/2)*k),Math.round((q[1]-(b+d)/2)*k)]),5);const room=Math.min(left,160);if(p.length>room){const m=p.length;p=room<2?[]:Array.from({length:room},(_,i)=>p[Math.round(i*(m-1)/(room-1))]);}
    left-=p.length;return p.length?[s.c].concat(p.flat()).join(','):'';}).filter(Boolean).join(';');}
const linesOf=ink=>ink?ink.split(';').map(s=>{const v=s.split(',').map(Number);return {c:v[0],p:Array.from({length:(v.length-1)/2},(_,i)=>[v[1+2*i],v[2+2*i]])};}):[];
const lineFor=(G,D,ink)=>[G.poly.map(p=>p[0].toFixed(5)+','+p[1].toFixed(5)).join(','),D.ratio.map(r=>r.toFixed(5)).join(','),
  DOODLE.spots(G.poly).map(p=>DOODLE.mix(D,p[0],p[1]).map(a=>a.toFixed(4)).join(',')).join(';'),DOODLE.scale(D).join(','),ink].join('/');
// ---- what the engine holds (a project opened, or a drawing just played) ----
async function drawRead(gen){if(gen===DR.gen)return;DR.gen=gen;let t='';try{t=await (await fetch('/draw',{cache:'no-store'})).text();}catch(e){DR.gen=0;return;}
  const ink=t.split('/')[4]||'';if(ink===DR.ink)return;DR.ink=ink;DR.D=null;DR.H=null;DR.q.fill(0);DR.v.fill(0);
  const L=linesOf(ink),G=L.length?DOODLE.outline(L.map(s=>s.p)):null;DR.poly=G&&G.poly;DR.lines=G?L.map(s=>({c:s.c,p:s.p.map(G.map)})):[];if(G)sums(G.poly,D=>{if(DR.ink===ink)DR.D=D;});}
// ---- the drum: the skin shakes in the same modes you hear, slow enough to see ----
function drumHit(x,y,f){const D=DR.D;if(!D||DR.calm.matches)return;for(let m=0;m<D.ratio.length;m++)DR.v[m]+=DOODLE.at(D,m,(x-360)/TR,(y-360)/TR)*(0.25+f)*0.55/Math.sqrt(D.ratio[m]);}
function drumShake(dt){const D=DR.D;DR.shake=false;if(!D)return;if(!DR.H)DR.H=new Float32Array(D.g*D.g);let any=0;
  for(let m=0;m<D.ratio.length;m++){const w=2*Math.PI*1.5*D.ratio[m],k=Math.exp(-dt*(1.3+0.5*D.ratio[m])),c=Math.cos(w*dt),s=Math.sin(w*dt),q=DR.q[m],v=DR.v[m],lim=x=>Math.max(-1.6,Math.min(1.6,x));DR.q[m]=lim(k*(q*c+v*s));DR.v[m]=lim(k*(v*c-q*s));any=Math.max(any,Math.abs(DR.q[m]));}
  DR.H.fill(0);if(any<0.004)return;DR.shake=true;for(let m=0;m<D.ratio.length;m++){const a=DR.q[m];if(Math.abs(a)<0.003)continue;const f=D.phi[m];for(let i=0;i<DR.H.length;i++)DR.H[i]+=a*f[i];}}
function drumH(x,y){const D=DR.D,H=DR.H;if(!DR.shake)return 0;const lim=v=>Math.max(0,Math.min(D.n-1e-6,v)),u=lim((x-360)/(TR*D.h)+D.n/2),v=lim((y-360)/(TR*D.h)+D.n/2),i=u|0,j=v|0,a=u-i,b=v-j,g=D.g;
  return 30*((H[j*g+i]*(1-a)+H[j*g+i+1]*a)*(1-b)+(H[(j+1)*g+i]*(1-a)+H[(j+1)*g+i+1]*a)*b);}
// a place on the skin, h px over it -> tank px on the screen, and back (a tap)
function drumAt(x,y,h){const X=x-360,Y=y-360,x1=X*DP.ca-Y*DP.sa,y1=X*DP.sa+Y*DP.ca,z=-y1*DP.st-(h||0)*DP.ct,f=CAM/(CAM+z);return [360+x1*f,360+(y1*DP.ct-(h||0)*DP.st+(DP.d3?-14:0))*f,f];}
function drumPick(sx,sy){const s=sy-360,y1=(s+(DP.d3?14:0))*CAM/(DP.ct*CAM+s*DP.st),f=CAM/(CAM-y1*DP.st),x1=(sx-360)/f;return [360+x1*DP.ca+y1*DP.sa,360-x1*DP.sa+y1*DP.ca];}
const drumPx=(x,y,h)=>{const p=drumAt(x,y,h);return [VIEW.ox+p[0]*VIEW.s,VIEW.oy+p[1]*VIEW.s];};
function drumFlick(w){DR.w=Math.max(-5,Math.min(5,w*60));}
// a drag strums when it starts at the drawing's edge or outside it
function drumRim(x,y){const p=[(x-360)/TR,(y-360)/TR],P=DR.poly;let d=1e9;P.forEach((a,i)=>{d=Math.min(d,DOODLE.segD(p[0],p[1],a,P[(i+1)%P.length]));});return !DOODLE.inside(p[0],p[1],P)||d<0.09;}
function drawDrum(d3){const now=performance.now(),dt=Math.min(0.1,(now-(DR.last||now))/1000),s=VIEW.s,W=FR.walls,hue=chordHue(FR.pc);DR.last=now;
  W.forEach((w,i)=>{if(w[4]>(DR.fl[i]||0)+0.3){const l=Math.hypot(w[2]-w[0],w[3]-w[1])||1;drumHit((w[0]+w[2])/2-(w[3]-w[1])/l*18,(w[1]+w[3])/2+(w[2]-w[0])/l*18,0.6);}DR.fl[i]=w[4];});
  drumShake(dt);
  // a flick whirls it; left alone it comes back upright, so a cat is a cat again
  DR.turn+=DR.w*dt;DR.w*=Math.pow(0.3,dt);if(Math.abs(DR.w)<0.4){DR.w=0;DR.turn=Math.atan2(Math.sin(DR.turn),Math.cos(DR.turn))*Math.pow(0.02,dt);}
  if(FR.playing&&!DR.calm.matches)DR.sway+=dt*0.55;
  const A=d3?DR.turn+0.13*Math.sin(DR.sway):0,T=d3?0.66:0;Object.assign(DP,{d3,ca:Math.cos(A),sa:Math.sin(A),ct:Math.cos(T),st:Math.sin(T)});
  const path=h=>{cx.beginPath();W.forEach((w,i)=>{const q=drumPx(w[0],w[1],h);i?cx.lineTo(q[0],q[1]):cx.moveTo(q[0],q[1]);});cx.closePath();},n=W.length,open=W[0][5];
  cx.save();cx.lineJoin=cx.lineCap='round';cx.globalAlpha=1-0.8*open;
  if(d3){path(-26);cx.fillStyle='rgba(70,50,130,.16)';cx.fill();   // the drum's body
    W.forEach((w,i)=>{const l=Math.hypot(w[2]-w[0],w[3]-w[1])||1,k=((w[3]-w[1])*DP.sa-(w[2]-w[0])*DP.ca)/l;if(k<=0)return;const p=[drumPx(w[0],w[1],0),drumPx(w[2],w[3],0),drumPx(w[2],w[3],-26),drumPx(w[0],w[1],-26)];
      cx.beginPath();p.forEach((q,j)=>j?cx.lineTo(q[0],q[1]):cx.moveTo(q[0],q[1]));cx.closePath();cx.fillStyle=`hsla(${aur(i/n)},70%,${70-16*k+20*Math.min(1,w[4])}%,.85)`;cx.fill();});}
  cx.save();path(0);cx.clip();cx.fillStyle='rgba(255,255,255,.72)';cx.fillRect(0,0,cv.width,cv.height);
  if(DR.shake){const D=DR.D,g=D.g,H=DR.H;let k=DR.cv;if(!k||k.width!==g){k=DR.cv=document.createElement('canvas');k.width=k.height=g;DR.im=k.getContext('2d').createImageData(g,g);}
    // up is pink, down is blue; the still lines between are where the skin does not move (Chladni's figures)
    const px=DR.im.data;for(let i=0;i<g*g;i++){const h=H[i],sl=i>=g?Math.max(-55,Math.min(70,(h-H[i-g])*300)):0,u=h>0;px[4*i]=(u?255:70)+sl;px[4*i+1]=(u?96:170)+sl;px[4*i+2]=(u?170:255)+sl;px[4*i+3]=225*Math.min(1,Math.min(1,Math.abs(h)*1.5)+Math.min(0.35,Math.abs(sl)/200));}
    k.getContext('2d').putImageData(DR.im,0,0);const o=drumPx(360,360),a=drumPx(460,360),b=drumPx(360,460),q=TR*D.h;cx.save();cx.transform((a[0]-o[0])/100,(a[1]-o[1])/100,(b[0]-o[0])/100,(b[1]-o[1])/100,o[0],o[1]);cx.imageSmoothingEnabled=true;cx.imageSmoothingQuality='high';cx.drawImage(k,-TR-q/2,-TR-q/2,q*g,q*g);cx.restore();}
  if(FR.burst<=0){FLAT=(x,y)=>drumPx(x,y,0);gooSkin(FR.drops,hue);FLAT=null;}
  for(const l of DR.lines){cx.beginPath();l.p.forEach((q,i)=>{const x=360+q[0]*TR,y=360+q[1]*TR,r=drumPx(x,y,d3?drumH(x,y):0);i?cx.lineTo(r[0],r[1]):cx.moveTo(r[0],r[1]);if(l.p.length<2)cx.lineTo(r[0]+0.1,r[1]);});
    cx.strokeStyle=INK[l.c]||INK[0];cx.globalAlpha=0.32;cx.lineWidth=13*s;cx.stroke();cx.globalAlpha=0.75;cx.lineWidth=7*s;cx.stroke();}
  cx.restore();
  if(FR.burst>0)gooSkin(FR.drops,hue);
  W.forEach((w,i)=>{const f=Math.min(1,w[4]*1.4),a=drumPx(w[0],w[1],0),b=drumPx(w[2],w[3],0),h=aur(i/n);cx.strokeStyle=`hsla(${h},${70+20*f}%,${70-8*f}%,.95)`;cx.lineWidth=(6+f*7)*s;if(f>0.02){cx.shadowBlur=18*f*s;cx.shadowColor=`hsl(${h},90%,70%)`;}cx.beginPath();cx.moveTo(a[0],a[1]);cx.lineTo(b[0],b[1]);cx.stroke();cx.shadowBlur=0;});
  const ball=sprite('ball',hue);
  for(const b of FR.balls){const h=d3?drumH(b[0],b[1]):0,g=drumPx(b[0],b[1],h),t=drumPx(b[0],b[1],h+(d3?11:0)),r=11*1.25*s;
    if(d3){cx.fillStyle='rgba(60,40,110,.2)';cx.beginPath();cx.ellipse(g[0],g[1],r,r*0.55,0,0,7);cx.fill();}cx.drawImage(ball,t[0]-r,t[1]-r,2*r,2*r);}
  cx.restore();FLAT=(x,y)=>drumPx(x,y,0);drawSeeds();FLAT=null;}
// ---- the paper ----
function paperWidget(){
  const btn=document.createElement('button');btn.type='button';btn.id='drawBtn';btn.title='draw your own shape and play it';
  btn.innerHTML='<svg viewBox="0 0 24 24" width="22" height="22" aria-hidden="true"><path d="M4 20l1.2-4.6L15.8 4.8a1.6 1.6 0 0 1 2.3 0l1.1 1.1a1.6 1.6 0 0 1 0 2.3L8.6 18.8z" fill="#ffcf33" stroke="#5a4f78" stroke-width="1.8" stroke-linejoin="round"/><path d="M4 20l1.2-4.6 3.4 3.4z" fill="#ff6f9c" stroke="#5a4f78" stroke-width="1.8" stroke-linejoin="round"/></svg><span>draw</span>';
  const sh=document.createElement('div');sh.id='paper';sh.hidden=true;sh.setAttribute('role','dialog');sh.setAttribute('aria-modal','true');sh.setAttribute('aria-label','draw a shape to play');
  sh.innerHTML='<div class="pSide"><b>draw anything</b><div class="pPens" role="group" aria-label="crayons">'+['purple','pink','orange','yellow','green','blue'].map((n,i)=>`<button type="button" data-c="${i}" aria-label="${n}" aria-pressed="${i===0}" style="--c:${INK[i]}"></button>`).join('')+
    '</div><div class="pRow"><button type="button" class="pUndo">undo</button><button type="button" class="pNew">clear</button></div><label><input type="checkbox" id="pOwn"> <span>use its own notes</span></label><button type="button" class="pPlay" disabled>play it</button><button type="button" class="pX">close</button></div><div class="pSheet"><canvas width="900" height="900" role="img" aria-label="paper: draw with the mouse"></canvas><p>draw a cat, a star, your name, a mess</p></div>';
  document.body.appendChild(sh);
  const $=q=>sh.querySelector(q),c=$('canvas'),g=c.getContext('2d'),go=$('.pPlay'),own=$('#pOwn');let st=[],cur=null,pen=0,poly=null,G=null,ink='';
  const on=()=>!!ST&&ST.p[84]>=0.5&&!!DR.ink;
  function paint(){g.clearRect(0,0,900,900);if(poly){g.beginPath();poly.forEach((p,i)=>i?g.lineTo(p[0],p[1]):g.moveTo(p[0],p[1]));g.closePath();g.fillStyle='rgba(120,200,255,.2)';g.fill();}
    g.lineJoin=g.lineCap='round';for(const s of st){g.beginPath();s.p.forEach((p,i)=>i?g.lineTo(p[0],p[1]):g.moveTo(p[0],p[1]));if(s.p.length<2)g.lineTo(s.p[0][0]+0.1,s.p[0][1]);g.strokeStyle=INK[s.c];g.globalAlpha=0.35;g.lineWidth=30;g.stroke();g.globalAlpha=0.85;g.lineWidth=17;g.stroke();g.globalAlpha=1;}}
  // the blue under the lines is the tank it makes
  function shape(){$('.pSheet p').hidden=st.length>0;poly=null;ink=inkOf(st);const L=linesOf(ink);G=L.flatMap(q=>q.p).length>2?DOODLE.outline(L.map(q=>q.p)):null;
    if(G){let a=1e9,b=1e9,d=-1e9,e=-1e9;for(const p of st.flatMap(q=>q.p)){a=Math.min(a,p[0]);b=Math.min(b,p[1]);d=Math.max(d,p[0]);e=Math.max(e,p[1]);}const o=G.map([0,0]),u=G.map([1000,0])[0]-o[0],k=Math.max(d-a,e-b)/2000*1000/u;poly=G.poly.map(p=>[(p[0]-o[0])*k+(a+d)/2,(p[1]-o[1])*k+(b+e)/2]);}
    const off=!st.length&&on();go.disabled=!G&&!off;go.textContent=off?'back to shapes':'play it';paint();}
  const at=e=>{const r=c.getBoundingClientRect(),l=v=>Math.max(12,Math.min(888,v));return [l((e.clientX-r.left)*900/r.width),l((e.clientY-r.top)*900/r.height)];};
  c.addEventListener('pointerdown',e=>{if(cur||st.length>=24)return;e.preventDefault();cur={id:e.pointerId,s:{c:pen,p:[at(e)]}};st.push(cur.s);try{c.setPointerCapture(e.pointerId);}catch(x){}$('.pSheet p').hidden=true;paint();});
  c.addEventListener('pointermove',e=>{if(!cur||e.pointerId!==cur.id)return;const ev=e.getCoalescedEvents?e.getCoalescedEvents():[];for(const v of ev.length?ev:[e]){const p=at(v),q=cur.s.p[cur.s.p.length-1];if(Math.hypot(p[0]-q[0],p[1]-q[1])>4)cur.s.p.push(p);}paint();});
  const up=e=>{if(cur&&e.pointerId===cur.id){cur=null;shape();}};c.addEventListener('pointerup',up);c.addEventListener('pointercancel',up);c.addEventListener('lostpointercapture',up);
  const app=document.getElementById('app');
  const open=()=>{st=linesOf(DR.ink).map(s=>({c:s.c,p:s.p.map(p=>[450+p[0]*0.38,450+p[1]*0.38])}));own.checked=!!ST&&ST.p[85]>=0.5;cur=null;sh.hidden=false;app.inert=true;shape();$('.pX').focus();};
  const close=()=>{sh.hidden=true;app.inert=false;btn.focus();};
  const play=()=>{if(!st.length){setP(84,0);close();return;}const g0=G,i0=ink;go.disabled=true;
    sums(g0.poly,D=>{if(!D){go.disabled=false;return;}send('draw '+lineFor(g0,D,i0));setP(85,own.checked?1:0);setP(84,1);close();
      setTimeout(()=>send('strum 40 360 680 360'),250);});};   // it introduces itself
  btn.onclick=open;$('.pX').onclick=close;go.onclick=play;$('.pUndo').onclick=()=>{st.pop();shape();};$('.pNew').onclick=()=>{st=[];shape();};
  $('.pPens').onclick=e=>{const b=e.target.closest('[data-c]');if(!b)return;pen=+b.dataset.c;sh.querySelectorAll('[data-c]').forEach(q=>q.setAttribute('aria-pressed',String(q===b)));};
  sh.addEventListener('keydown',e=>{if(e.key==='Escape')close();else if((e.ctrlKey||e.metaKey)&&e.key.toLowerCase()==='z'){e.preventDefault();st.pop();shape();}});
  extraPainters.push(()=>btn.classList.toggle('on',on()));
  return btn;}
