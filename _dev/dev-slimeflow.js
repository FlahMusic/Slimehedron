// ============================================================================================
//  THE SLIME AND THE SOUND ARE ONE THING (Flah 2026-12-22: "the notes to be accurate with the visual representation, the slow
//  fill ... causing a notable change over time based on the visual filling (if the slime spills out from a wall breaking, the
//  ADSR and reverb fx etc should adjust accordingly and do so smoothly)").
//    1. A WALL OPENS on a filling tank (flat hexagon, 3D box, solid, curved): slime pours out, a share of it and not all;
//       the level drops, the sound's level follows it down with no step; then the tank fills back up
//    2. THE BURST: the sound opens while the slime pours out, before the next shape forms (it stood still until then)
//    3. CURVED SPACE KEEPS TIME: most notes of a curved shape land on the grid (they were never steered)
//    4. THE NOTE IS THE BOUNCE: a ball is drawn touching its wall, and its note is booked for that same moment, to a few ms
//    5. THE STRANGE SHAPES ARE LIGHT: a full Klein bottle's slime costs under 5 ms a tick (it was 11 on the laptop)
//  1 and 2 run the physics by hand on a pinned clock. PART=1,3 picks parts. SAB=nospill/frozen/nosteer/rawtime turns 1/2/3/4 red.
//  Needs a local server: node _dev/serve.js. Run from the project root: node _dev/dev-slimeflow.js
// ============================================================================================
const {launch}=require('./browser');
const FAIL=[];const ok=(c,m)=>{console.log((c?'  PASS  ':'  FAIL  ')+m);if(!c)FAIL.push(m);};
const PART=(process.env.PART||'1,2,3,4,5').split(','),SAB=process.env.SAB||'',URL=process.env.URL_||'http://127.0.0.1:8765/index.html';
(async()=>{const b=await launch();
 const open=async(q)=>{const p=await (await b.newContext({viewport:{width:1100,height:900}})).newPage();p._e=[];p.on('pageerror',e=>{if(!/ServiceWorker/.test(e.message))p._e.push(e.message);});
  await p.addInitScript(()=>{try{for(const k of ['coach','coach-studio','tapped'])localStorage.setItem('slimehedron-'+k,'1');}catch(e){}});
  await p.goto(URL+'?m=studio&'+q);await p.waitForTimeout(1200);
  await p.evaluate(SAB=>{window.pick=(sh,sp)=>{TSPACE.pick=sp;TSPACE.cur=sp;const s=document.getElementById('shape');s.value=sh;s.dispatchEvent(new Event('change'));rebuild();};
   window.fillTo=k=>{const c=Math.floor(partCap()*k);for(let i=0;i<c;i++){const a=Math.random()*6.28,r=R*0.35*Math.sqrt(Math.random());particles.push(mkDrop(CX+Math.cos(a)*r,CY+Math.sin(a)*r,0.4+Math.random()*0.2,0,0,0,0.5,goo3D()?PR3:PR,99,true,0,0));}songBeats=fillBeats=k*FILL_BARS*(goo3D()?1.13:1)*beatsPerBar();};
   if(SAB==='nospill')spillTick=()=>{};if(SAB==='nosteer')hypHitTicks=()=>Infinity;if(SAB==='rawtime')ballAt=()=>undefined;
   if(SAB==='frozen'){const f=slimeEarTick;slimeEarTick=()=>{if(fillState==='fill')f();};}},SAB);return p;};
 const jobs=[];
 if(PART.includes('1'))for(const [v,sh,sp] of [['2d','6','normal'],['3d','6','normal'],['3d','cube','normal'],['3d','5','curved']])jobs.push(async()=>{const L=`1 [${v} ${sh}${sp==='curved'?' curved':''}] `,p=await open('view='+v);
  const r=await p.evaluate(([sh,sp])=>{loop=()=>{};window.requestAnimationFrame=()=>0;S.slimeMode=false;S.autoNotes=false;startBreak=()=>{};pick(sh,sp);setPlaying(true);fillTo(0.6);let t=performance.now();
   const T=n=>{const o=[];for(let i=0;i<n;i++){t+=FIXED;_tickT=t;simTick(t);if(!goo3D()&&i%5===0)measureFill();o.push([fillFrac(),modLevel(),SPILL.outs.length]);}return o;};
   T(goo3D()?240:900);   /* (the flat pile starts squeezed in the middle: let it lie down first) */const f0=fillFrac(),n0=particles.filter(p=>p.pooled).length,e=edges.reduce((a,q)=>q.ay+q.by>a.ay+a.by?q:a);e.broken=true;e.reform=0;
   const A=T(420),n1=particles.filter(p=>p.pooled).length;let step=0;for(let i=1;i<A.length;i++)step=Math.max(step,Math.abs(A[i][1]-A[i-1][1]));
   const out=Math.max(...A.map(q=>q[2])),stray=particles.filter(p=>!Number.isFinite(p.x+p.y+p.z)).length,ear=[A[0][1],A[A.length-1][1]];
   const e2=edges.find(q=>q.broken);if(e2){e2.reform=0.001;}S.bpm=200;if(!goo3D())for(let i=0;i<6;i++)spawn(CX,CY);   /* (the flat tank fills from the notes' splashes alone) */T(60*60);const n2=particles.filter(p=>p.pooled).length;
   return {f0,f1:A[A.length-1][0],n0,n1,n2,out,stray,step,ear,healed:!edges.some(q=>q.broken),alive:particles.length};},[sh,sp]);
  ok(r.n1<=r.n0*0.8&&r.n1>=r.n0*0.4&&r.out>=3,L+`slime pours out of an open wall, a share of it (${r.n0} drops -> ${r.n1}, up to ${r.out} falling at once)`);
  ok(r.ear[1]<r.ear[0]-(v==='2d'?0.03:0.08)&&Math.abs(r.ear[1]-Math.min(1,r.f1/0.9))<0.03&&r.step<0.02,L+`the sound opens with it, no step (${r.ear[0].toFixed(2)} -> ${r.ear[1].toFixed(2)}, at most ${r.step.toFixed(4)} a tick)`);
  ok(r.healed&&r.n2>r.n1&&r.stray===0,L+`the wall heals and the tank fills back up (${r.n1} -> ${r.n2})`);
  ok(!p._e.length,L+'no page errors '+(p._e[0]||''));await p.context().close();});
 if(PART.includes('2'))for(const [v,sh] of [['3d','6'],['2d','6']])jobs.push(async()=>{const L=`2 [${v}] `,p=await open('view='+v);
  const r=await p.evaluate(sh=>{loop=()=>{};window.requestAnimationFrame=()=>0;S.slimeMode=false;S.autoNotes=false;S.randomShape=false;pick(sh,'normal');setPlaying(true);fillTo(0.74);let t=performance.now();const real=performance.now.bind(performance);performance.now=()=>t;
   const o=[];const T=n=>{for(let i=0;i<n;i++){t+=FIXED;_tickT=t;simTick(t);if(!goo3D()&&fillState==='fill'&&i%5===0)measureFill();o.push([fillState,modLevel()]);}};
   T(200);const a=modLevel();startBreak(t);o.length=0;T(60*12);performance.now=real;const br=o.filter(q=>q[0]!=='fill');let step=0;for(let i=1;i<o.length;i++)step=Math.max(step,Math.abs(o[i][1]-o[i-1][1]));
   return {a,half:br[Math.min(br.length-1,180)][1],end:br[br.length-1][1],step,re:o[o.length-1][0]};},sh);
  ok(r.end<r.a*0.5&&r.half<=r.a,L+`the sound opens while the slime pours out (${r.a.toFixed(2)} at the burst, ${r.half.toFixed(2)} after 3 s, ${r.end.toFixed(2)} as the next shape forms)`);
  ok(r.step<0.04&&r.re==='fill',L+`with no jump (at most ${r.step.toFixed(4)} a tick)`);await p.context().close();});
 if(PART.includes('3'))for(const [v,sh] of [['2d','5'],['3d','5'],['3d','dodeca']])jobs.push(async()=>{const L=`3 [${v} ${sh} curved] `,p=await open('view='+v);
  const r=await p.evaluate(async sh=>{loop=()=>{};window.requestAnimationFrame=()=>0;S.slimeMode=false;S.rain=false;S.quantize=true;startBreak=()=>{};spillTick=()=>{};pick(sh,'curved');setPlaying(true);splash=()=>{};
   const rec=[];let cur=null;for(const n of ['hypSub','hypSolidSub']){const f=window[n];window[n]=function(b){cur=b;return f.apply(this,arguments);};}   // (whose bounce it is)
   trigger=function(c,imp,goo,now,pane){if(!now&&!goo){const t=(_tickT||performance.now())+(window.ballAt?FIXED:0),i=tickInterval(),far=!(cur&&cur.__t&&t-cur.__t<450);if(cur)cur.__t=t;rec.push([Math.min(Math.abs(t-lastTick),Math.abs(lastTick+i-t)),far]);}};   // (on a pinned clock: a busy machine drops ticks and the steering with them, which read as misses)
   let T=performance.now();const real=performance.now.bind(performance);performance.now=()=>T;LITE=false;
   for(let i=0;i<60*90;i++){T+=FIXED;while(balls.length<6)spawn(CX+(Math.random()-.5)*120,CY+(Math.random()-.5)*120);update(T);if(i%600===599)await new Promise(r=>setTimeout(r,0));}
   performance.now=real;const L=rec.filter(x=>x[1]);
   return {n:rec.length,on:rec.filter(x=>x[0]<=20).length,ln:L.length,lon:L.filter(x=>x[0]<=20).length,step:tickInterval()};},sh);
  // a flight under 450 ms cannot be steered onto a 173 ms grid by a fifth of its speed (0.2 x 450 = half a step), and curved walls make many
  ok(r.ln>=20&&r.lon>=r.ln*0.7,L+`${r.lon} of ${r.ln} bounces after a flight long enough to steer are within 20 ms of the grid (by chance: ${Math.round(4000/r.step)}%)`);
  ok(r.on>=r.n*0.5,L+`${r.on} of all ${r.n}`);ok(!p._e.length,L+'no page errors '+(p._e[0]||''));await p.context().close();});
 if(PART.includes('4'))jobs.push(async()=>{const L='4 ',p=await open('view=2d');
  const r=await p.evaluate(async()=>{S.slimeMode=false;S.rain=false;S.quantize=false;S.chaos=0;S.spin=0;S.bpm=160;startBreak=()=>{};pick('6','normal');setPlaying(true);splash=()=>{};initAudio();await AC.resume();
   // seen: from the drawn position every frame, when a ball turned round and how near the wall it got; heard: the time its note was booked for
   const heard=[],ps=playSynth;playSynth=function(f,v,i,h,firm,at){heard.push(((at===undefined?AC.currentTime:at)-off())*1000);return ps.apply(this,arguments);};
   let best=null;const off=()=>{const o=AC.currentTime-performance.now()/1000;if(best==null||o>best)best=o;return best;};
   balls.length=0;spawn(CX,CY);const B=balls[0];B.z=0;B.vz=0;let gap=[],seen=[],last=null,min=1e9;const g=S.bpm;
   const hits=[];const _m=_mark;_mark=function(b,t){const had=b.ct;_m(b,t);if(!had&&b.ct)hits.push({see:_tickT-FIXED+b.ct*FIXED+FIXED,b});};
   const t1=performance.now()+9000;while(performance.now()<t1){await new Promise(requestAnimationFrame);off();if(!balls.length){spawn(CX,CY);}for(const b of balls){const x=lerpX(b),y=lerpY(b);let d=1e9;for(const e of edges)d=Math.min(d,(x-e.ax)*e.nx+(y-e.ay)*e.ny);gap.push(d-BR);}}
   const err=hits.map(h=>heard.length?Math.min(...heard.map(t=>Math.abs(t-h.see))):99).sort((a,b)=>a-b);
   return {n:hits.length,med:err[err.length>>1],p90:err[Math.floor(err.length*0.9)],touch:Math.min(...gap)};});
  ok(r.n>=8&&r.p90<=17,L+`${r.n} bounces: the note is booked ${r.med.toFixed(1)} ms from the touch you see (90% within ${r.p90.toFixed(1)})`);await p.context().close();});
 if(PART.includes('5'))jobs.push(async()=>{const p=await open('view=3d');const r=await p.evaluate(()=>{loop=()=>{};window.requestAnimationFrame=()=>0;startBreak=()=>{};pick('klein','normal');setPlaying(true);fillTo(0.85);let t=performance.now();const o=[];for(let i=0;i<150;i++){t+=FIXED;_tickT=t;const a=performance.now();simTick(t);o.push(performance.now()-a);}o.sort((a,b)=>a-b);return {n:particles.length,med:o[75]};});
  ok(r.med<5,`5 a full Klein bottle (${r.n} drops) costs ${r.med.toFixed(1)} ms a tick`);await p.context().close();});
 // the pinned-clock parts and the timing part apart, so nothing starves the real-clock ones
 const heavy=jobs.splice(0);for(let i=0;i<heavy.length;i+=3)await Promise.all(heavy.slice(i,i+3).map(f=>f()));
 await b.close();console.log(FAIL.length?'\n'+FAIL.length+' FAILED':'\nALL PASS');process.exit(FAIL.length?1:0);})();
