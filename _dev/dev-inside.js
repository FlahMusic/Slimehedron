// INSIDE A SOUND (learn, idea 4 of 2026-12-30): paint six whistles as bars, then squeeze a light until one is left. Heard at the output, not at the call.
//   1. what is heard matches the bars: each whistle within 2.5 dB of its painted height, an empty bar at least 35 dB down
//   2. a quick finger that skips bars still paints them        3. squeezed: one whistle at least 20 dB over the rest, for each of the six; open: all six
//   4. a fast sweep catches nothing, a held one is caught; three open the way out; part one leads into part two and the lesson ends
//   5. five sizes: every bar and button 44 px, on the screen, nothing over anything    6. it is quiet after the finger, and after leaving    7. keys work
// Sabotage: SAB=flat (1)  SAB=skip (2)  SAB=open (3)  SAB=quick (4)  SAB=thin (5)  SAB=hang (6)  SAB=nokeys (7)
// Needs a local server: node _dev/serve.js 8765
const {launch}=require('./browser.js');const SAB=process.env.SAB||'',U='http://127.0.0.1:8765/index.html';
let fail=0;const ok=(c,m)=>{console.log((c?'  PASS  ':'  FAIL  ')+m);if(!c)fail++;};
const CUT={flat:['learn2.js','x/p,AC.currentTime,.015','(x?1:0)/p,AC.currentTime,.015'],skip:['learn2.js','for(let k=n?1:0;k<=n;k++)put(','for(let k=n;k<=n;k++)put('],
  open:['learn2.js','4*Math.pow(.07,y)','4*Math.pow(.3,y)'],quick:['learn2.js','now-since.at<240||','false||'],thin:['index.html','.tnBar{position:relative;flex:1 1 0;min-width:44px','.tnBar{position:relative;flex:0 0 30px;min-width:0'],
  hang:['learn2.js',"off(){to(out.gain,0,","off(){to(out.gain,.1,"],nokeys:['learn2.js',"{ArrowUp:.1,ArrowRight:.1,","{"]}[SAB];
if(SAB&&!CUT)throw new Error('no such sabotage: '+SAB);
(async()=>{const b=await launch();
 const page=async(w,h,l)=>{const c=await b.newContext({viewport:{width:w,height:h}});
  if(CUT)await c.route(u=>u.pathname.endsWith(CUT[0]),async r=>{if(!/document|script/.test(r.request().resourceType()))return r.continue();
   const q=await r.fetch(),s=await q.text();if(!s.includes(CUT[1]))throw new Error('sabotage no longer matches');await r.fulfill({response:q,body:s.split(CUT[1]).join(CUT[2])});});
  await c.addInitScript(()=>{for(const k of ['slimehedron-tapped','slimehedron-coach','slimehedron-coach-studio'])localStorage.setItem(k,'1');});
  const p=await c.newPage();p._e=[];p.on('pageerror',e=>p._e.push(e.message));await p.goto(U+'?m=learn&l='+l);await p.waitForSelector('#tnPad',{timeout:20000});await p.waitForTimeout(500);
  await p.evaluate(()=>{const n=AC.createAnalyser();n.fftSize=32768;n.smoothingTimeConstant=0;n.minDecibels=-160;outClip.connect(n);
   window.__heard=()=>{const d=new Float32Array(n.frequencyBinCount);n.getFloatFrequencyData(d);const f0=_lab_tones().f0,w=AC.sampleRate/n.fftSize;
     return [1,2,3,4,5,6].map(k=>{const m=Math.round(f0*k/w);return Math.max(...d.slice(m-5,m+6));});};
   window.__loud=()=>{const d=new Float32Array(n.fftSize);n.getFloatTimeDomainData(d);const q=d.slice(-9600);return 10*Math.log10(q.reduce((s,x)=>s+x*x,0)/q.length+1e-12);};});
  p.pad=()=>p.evaluate(()=>{const r=document.getElementById('tnPad').getBoundingClientRect();return {x:r.x,y:r.y,w:r.width,h:r.height};});
  p.to=async(i,v,steps=1)=>{const r=await p.pad();await p.mouse.move(r.x+r.w*(i+.5)/6,r.y+r.h*Math.min(.999,Math.max(.001,v)),{steps});};return p;};
 let p=await page(820,1180,'inside');
 const want=[1,.5,.25,0,.8,.1];
 await p.to(0,0);await p.mouse.down();for(let i=1;i<6;i++)await p.to(i,1-want[i]);await p.waitForTimeout(1500);
 const r=await p.evaluate(()=>({h:__heard(),a:_lab_tones().a,loud:__loud()}));await p.mouse.up();
 const err=r.a.map((x,i)=>x?r.h[i]-r.h[0]-20*Math.log10(x/r.a[0]):null),empty=r.h[3]-r.h[0];
 ok(err.every(e=>e===null||Math.abs(e)<2.5),'1. heard as painted ('+r.a.map(x=>x.toFixed(2)).join(' ')+'): off by '+err.map(e=>e===null?'-':e.toFixed(1)).join(' ')+' dB');
 ok(empty<-35,'1. the empty bar is silent ('+empty.toFixed(0)+' dB)');ok(r.loud>-32&&r.loud<-12,'1. a sensible loudness ('+r.loud.toFixed(1)+' dB)');
 await p.waitForTimeout(3200);const after=await p.evaluate(()=>__loud());ok(after<-60,'6. quiet after the finger and its tune ('+after.toFixed(0)+' dB)');
 await p.to(0,.9);await p.mouse.down();await p.to(5,.1);await p.mouse.up();const a=await p.evaluate(()=>_lab_tones().a);
 ok(a.every((x,i)=>i===0||x>a[i-1]+.05),'2. one jump from the first bar to the last paints a ramp ('+a.map(x=>x.toFixed(2)).join(' ')+')');
 await p.focus('.tnBar[data-i="0"]');const k0=await p.evaluate(()=>_lab_tones().a[0]);await p.keyboard.press('ArrowUp');await p.keyboard.press('ArrowUp');const k1=await p.evaluate(()=>_lab_tones().a[0]);ok(k1>k0+.15,'7. the arrow keys paint ('+k0.toFixed(2)+' to '+k1.toFixed(2)+')');
 ok(await p.evaluate(()=>document.querySelector('.tnDone').checkVisibility({visibilityProperty:true})),'4. the way out is there after two strokes');
 await p.click('.tnDone');await p.waitForTimeout(700);ok(await p.evaluate(()=>!!document.querySelector('.tnLight')),'4. part one leads into part two');
 /* a fast sweep, squeezed */
 await p.evaluate(()=>{const r=document.getElementById('tnPad').getBoundingClientRect(),y=r.bottom-1,ev=(t,k)=>document.getElementById('tnPad').dispatchEvent(new PointerEvent(t,{bubbles:true,cancelable:true,pointerId:7,clientX:r.x+r.width*(k+.5)/24,clientY:y}));
  ev('pointerdown',0);for(let k=1;k<24;k++)ev('pointermove',k);ev('pointerup',23);});await p.waitForTimeout(400);const fast=await p.evaluate(()=>_lab_tones().got);ok(fast===0,'4. a fast sweep catches nothing ('+fast+')');
 await p.to(2.5,0);await p.mouse.down();await p.waitForTimeout(1300);const open=await p.evaluate(()=>__heard());ok(Math.max(...open)-Math.min(...open)<6,'3. open: all six are heard, '+(Math.max(...open)-Math.min(...open)).toFixed(1)+' dB apart');
 const gap=[];for(let i=0;i<6;i++){await p.to(i,1);await p.waitForTimeout(1300);const h=await p.evaluate(()=>__heard());gap.push(h[i]-Math.max(...h.filter((_,k)=>k!==i)));}
 ok(gap.every(g=>g>20),'3. squeezed: each whistle over the rest by '+gap.map(g=>g.toFixed(0)).join(' ')+' dB');
 await p.mouse.up();ok(await p.evaluate(()=>_lab_tones().got)===6,'4. all six caught');await p.waitForTimeout(1500);const q2=await p.evaluate(()=>__loud());ok(q2<-60,'6. quiet after the finger ('+q2.toFixed(0)+' dB)');
 await p.focus('#tnPad');await p.keyboard.press('ArrowUp');ok(await p.evaluate(()=>_lab_tones().a.filter(x=>x>.05).length)>=1,'7. the arrow keys move the light');
 await p.to(2,.5);await p.mouse.down();await p.click('.tnDone',{force:true}).catch(()=>{});await p.mouse.up();
 await p.evaluate(()=>{const e=document.querySelector('.tnDone');if(e)e.dispatchEvent(new PointerEvent('pointerdown',{bubbles:true,cancelable:true}));});await p.waitForTimeout(900);
 ok(await p.evaluate(()=>!!document.querySelector('.lgDone')&&!!JSON.parse(localStorage.getItem('slimehedron-learn2')).inside),'4. the lesson ends, and is remembered');
 ok(!p._e.length,'no page errors '+(p._e[0]||''));await p.context().close();
 /* leaving with a finger still down */
 p=await page(820,1180,'whistle');await p.to(2,.5);await p.mouse.down();await p.waitForTimeout(300);await p.evaluate(()=>LEARN2.home());await p.waitForTimeout(1800);const gone=await p.evaluate(()=>__loud());ok(gone<-60,'6. quiet after leaving mid-touch ('+gone.toFixed(0)+' dB)');await p.context().close();
 for(const [w,h] of [[320,568],[390,844],[844,390],[820,1180],[1280,800]])for(const l of ['inside','whistle']){p=await page(w,h,l);
  for(let k=0;k<3;k++){await p.to(k,.95);await p.mouse.down();await p.waitForTimeout(420);await p.mouse.up();}
  const s=await p.evaluate(()=>{const R=e=>e.getBoundingClientRect(),bars=[...document.querySelectorAll('.tnBar')].map(R),d=R(document.querySelector('.tnDone')),pad=R(document.getElementById('tnPad')),say=R(document.querySelector('.lgHost')),top=R(document.querySelector('.lgTop'));
    return {bar:Math.min(...bars.map(r=>Math.min(r.width,r.height))),done:Math.min(d.width,d.height),vis:document.querySelector('.tnDone').checkVisibility({visibilityProperty:true}),
      on:pad.left>=0&&pad.right<=innerWidth&&d.bottom<=innerHeight&&d.top>=pad.bottom-1&&pad.top>=say.bottom-6&&say.top>=top.bottom-6,cut:[...document.querySelectorAll('.lgSay,.tnDone,h3')].filter(e=>e.scrollWidth>e.clientWidth+1).length};});
  ok(s.bar>=44&&s.done>=44&&s.vis&&s.on&&!s.cut&&!p._e.length,'5. '+w+'x'+h+' '+l+': bars '+s.bar.toFixed(0)+' px, the button '+s.done.toFixed(0)+' px'+(s.vis?'':', NOT SHOWN')+(s.on?'':', OVERLAP OR OFF SCREEN')+(s.cut?', TEXT CUT':'')+(p._e[0]||''));
  if(process.env.SHOT)await p.screenshot({path:process.env.SHOT+'/inside-'+w+'-'+l+'.png'});await p.context().close();}
 await b.close();console.log(fail?'\n'+fail+' FAILED':'\nALL PASS');process.exit(fail?1:0);})().catch(e=>{console.log('  FAIL  '+String(e.stack||e).slice(0,400));process.exit(1);});
