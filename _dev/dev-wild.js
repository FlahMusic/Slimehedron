// ============================================================================================
//  THE WILD VERSION (ADR 0025): ?wild and wild.html, next to the normal site.
//    1. without ?wild nothing of it is there: no wild.js, no band slimes, the same title
//    2. wild.html opens it, it says so on the front page, and one tap goes back to normal
//    3. the band slimes: a tap really silences that part (measured on its own bus) and another tap brings it back
//    4. dragging one out saves a WAV with sound in it and a MIDI file of the same part
//    5. a held key sings on and stops when let go; the pedal holds it; the pitch wheel bends it
//    6. a bounce makes sparks, a ring and a shaking wall; reduced motion stops all of them
//    7. the slime on the graphics card draws with no shader error
//    8. it fits: every band slime whole on the screen, 44 px, not over another control, on 6 screens
//  Needs the server on :8765. Run: node _dev/dev-wild.js   (~40 s; its parts run side by side)
//  WILD_JS=<file>: a changed wild.js to test instead (how it was sabotaged).
// ============================================================================================
process.env.SLIME_UI='vibes';process.env.SLIME_GL='1';
const {launch}=require('./browser'),fs=require('fs');const U='http://127.0.0.1:8765/',FAIL=[];
const ok=(c,m)=>{console.log((c?'  PASS  ':'  FAIL  ')+m);if(!c)FAIL.push(m);};
(async()=>{const b=await launch();
const open=async(url,o)=>{o=o||{};const c=await b.newContext({viewport:{width:o.w||1280,height:o.h||860},hasTouch:!!o.t,isMobile:!!o.t,reducedMotion:o.calm?'reduce':'no-preference',acceptDownloads:true});const p=await c.newPage();p.errs=[];(o.own||(o.own=[])).push(c);if(o.fit)await p.addInitScript(()=>{const g=HTMLCanvasElement.prototype.getContext;HTMLCanvasElement.prototype.getContext=function(t){return /webgl/.test(t)?null:g.apply(this,arguments);};});
  p.on('pageerror',e=>p.errs.push(e.message));p.on('console',m=>{if(/wild life|shader|THREE\.WebGLProgram|track for each part/i.test(m.text()))p.errs.push(m.text().slice(0,300));});
  if(process.env.WILD_JS)await p.route('**/wild.js',r=>r.fulfill({contentType:'text/javascript',body:fs.readFileSync(process.env.WILD_JS,'utf8')}));
  await p.addInitScript(()=>{for(const k of ['slimehedron-coach','slimehedron-coach-studio','slimehedron-tapped','slimehedron-wild-pal'])localStorage.setItem(k,'1');});await p.goto(U+url);await p.waitForTimeout(2600);return p;};
const run=async f=>{const own=[];try{await f((u,o)=>open(u,Object.assign({own},o)));}finally{for(const c of own)await c.close().catch(()=>{});}};
const start=p=>p.evaluate(()=>{if(!S.playing)setPlaying(true);if(!bandOn)$('bandBtn').click();if(!drumOn)$('drumBtn').click();S.autoNotes=true;for(let i=0;i<6;i++)shootBall(i*200);});
const parts={
 async normal(open){const p=await open('?m=play');const r=await p.evaluate(()=>({w:!!window.WILD,p:!!document.getElementById('pals'),s:!!document.querySelector('script[src="wild.js"]'),t:document.title}));ok(!r.w&&!r.p&&!r.s&&!/WILD/.test(r.t),'1. the normal site has none of it ('+r.t+')');},
 async door(open){const p=await open('wild.html');const r=await p.evaluate(()=>({t:document.title,u:location.href,a:(document.querySelector('.wildTag')||{}).textContent}));ok(/wild/.test(r.u)&&/WILD/.test(r.t)&&/WILD/.test(r.a||''),'2. wild.html opens it and it says so');
  await p.click('.wildTag');await p.waitForTimeout(1500);ok(await p.evaluate(()=>!window.WILD&&!/WILD/.test(document.title)),'2. one tap goes back to normal');},
 async hush(open){const p=await open('?wild&m=play',{fit:1});   /* (no 3D here: drawn in software it starves the sound this measures) */
  await start(p);await p.waitForTimeout(4000);
  const lv=()=>p.evaluate(async()=>{const T={melody:melBus,drums:drumBus,bass:bandMix,chords:padBus},A={},o={};for(const k in T){A[k]=AC.createAnalyser();A[k].fftSize=2048;T[k].connect(A[k]);o[k]=0;}const f=new Float32Array(2048),t=performance.now();while(performance.now()-t<3500){for(const k in A){A[k].getFloatTimeDomainData(f);for(const x of f)o[k]=Math.max(o[k],Math.abs(x));}await new Promise(r=>setTimeout(r,25));}for(const k in T)T[k].disconnect(A[k]);return o;});
  const a=await lv();for(const n of ['melody','drums','bass','chords'])await p.click(`.pal[data-part=${n}]`);await p.waitForTimeout(1500);const q=await lv();for(const n of ['melody','drums','bass','chords'])await p.click(`.pal[data-part=${n}]`);await p.waitForTimeout(1200);const z=await lv();
  for(const n of ['melody','drums','bass','chords'])ok(a[n]>.005&&q[n]<a[n]*.03&&z[n]>a[n]*.2,`3. ${n}: a tap silences it, another brings it back (${a[n].toFixed(3)} ${q[n].toFixed(4)} ${z[n].toFixed(3)})`);ok(!p.errs.length,'3. no errors '+p.errs.join());},
 async drag(open){const p=await open('?wild&m=play');await start(p);await p.waitForTimeout(9000);
  for(const n of ['drums','bass']){const got=[];const h=d=>got.push(d);p.on('download',h);const r=await p.locator(`.pal[data-part=${n}]`).boundingBox();await p.mouse.move(r.x+30,r.y+30);await p.mouse.down();await p.mouse.move(r.x+230,r.y+90,{steps:6});const g=await p.evaluate(()=>!!document.getElementById('palGhost'));await p.mouse.up();await p.waitForTimeout(2500);p.off('download',h);
   const names=got.map(d=>d.suggestedFilename()).join();let peak=0,sec=0,ons=0;for(const d of got){const f=fs.readFileSync(await d.path());if(/wav$/.test(d.suggestedFilename())){for(let i=44;i+1<f.length;i+=2)peak=Math.max(peak,Math.abs(f.readInt16LE(i)));sec=(f.length-44)/4/f.readUInt32LE(24);}else for(let i=22;i<f.length;i++)if((f[i]&0xF0)===0x90)ons++;}
   ok(g&&got.length===2&&peak>300&&sec>5&&sec<31&&ons>3,`4. ${n} dragged out: ${names} (${sec.toFixed(1)} s, peak ${peak}, ${ons} notes)`);}
  ok(await p.evaluate(()=>!Object.values(WILD.hush).some(Boolean)),'4. a drag does not hush it');
  ok(await p.evaluate(()=>{const was=S.mode;WILD.hush.mel=true;const a=trackGain('mel');S.mode='learn';const l=trackGain('mel');S.mode=was;WILD.hush.mel=false;return a===0&&l===1;}),'4. a hushed part still sounds in a lesson');},
 async keys(open){const p=await open('?wild&m=studio');await p.evaluate(()=>{setPlaying(true);if(bandOn)$('bandBtn').click();if(drumOn)$('drumBtn').click();S.autoNotes=false;if(!kbOn)$('kbBtn').click();});await p.waitForTimeout(500);
  const n=()=>p.evaluate(()=>WILD.held.on.size);const lvl=()=>p.evaluate(async()=>{const a=AC.createAnalyser();a.fftSize=2048;const h=[...WILD.held.on.values()][0];if(!h)return -1;h.g.connect(a);const f=new Float32Array(2048);await new Promise(r=>setTimeout(r,120));a.getFloatTimeDomainData(f);return Math.max(...f);});
  await p.keyboard.down('KeyG');await p.waitForTimeout(2500);const l=await lvl(),on=await n();await p.keyboard.up('KeyG');await p.waitForTimeout(50);const off=await n();ok(on===1&&l>.01&&off===0,`5. a held key still sounds after 2.5 s (${l.toFixed(3)}) and stops when let go`);
  const r=await p.evaluate(()=>{const o=[];midiMsg([0x90,64,100]);o.push(WILD.held.on.size);midiMsg([0xB0,64,127]);midiMsg([0x80,64,0]);o.push(WILD.held.on.size);midiMsg([0xE0,127,127]);o.push(Math.round(WILD.held.bend*200));midiMsg([0xE0,0,64]);midiMsg([0xB0,64,0]);o.push(WILD.held.on.size);midiMsg([0x90,64,90]);midiMsg([0x90,64,0]);o.push(WILD.held.on.size);return o;});ok(r.join()==='1,1,200,0,0','5. MIDI: note off, the pedal and the wheel ('+r+')');
  await p.keyboard.down('KeyG');await p.evaluate(()=>window.dispatchEvent(new Event('blur')));ok(await n()===0,'5. leaving the page lets every key go');},
 async life(open){for(const calm of [false,true]){const p=await open('?wild&m=play',{calm});await start(p);let s={bits:0,str:0,hits:0};for(let i=0;i<30;i++){await p.waitForTimeout(150);const q=await p.evaluate(()=>({bits:WILD.life.bits.length,str:WILD.life.str.length,hits:WILD.hits.length,gl:!!GLV.api}));for(const k in s)s[k]=Math.max(s[k],q[k]);s.gl=s.gl||q.gl;}
   if(calm)ok(!s.bits&&!s.str,'6. reduced motion: no sparks, no shaking walls');else{ok(s.bits>5&&s.str>0&&s.hits>0,`6. bounces make sparks, shaking walls and rings (${s.bits}, ${s.str}, ${s.hits})`);ok(s.gl,'7. the graphics card draws the tank');}
   ok(!p.errs.length,'7. no shader or drawing error'+(calm?' (reduced motion)':'')+' '+p.errs.join().slice(0,300));}},
};
for(const [w,h,t] of [[1440,900,0],[1280,720,0],[1024,768,1],[820,1180,1],[390,844,1],[844,390,1]])for(const m of ['play','studio'])parts[`fit ${m} ${w}x${h}`]=async open=>{const p=await open('?wild&m='+m,{w,h,t,fit:1});
  if(await p.evaluate(()=>{const a=document.querySelector('aside');return !!a&&a.classList.contains('open')&&!document.body.classList.contains('lp');})){await p.evaluate(()=>$('menuBtn').click());await p.waitForTimeout(700);}   /* (an open drawer covers the whole foot, the normal triangle too) */
  const r=await p.evaluate(()=>{const bad=[],P=[...document.querySelectorAll('.pal')];if(!P[0].checkVisibility())return 'hidden';for(const e of P){const a=e.getBoundingClientRect(),n=e.dataset.part;if(a.left<0||a.top<0||a.right>innerWidth+.5||a.bottom>innerHeight+.5)bad.push(n+' off the screen');if(a.width<44||a.height<44)bad.push(n+' too small '+a.width+'x'+a.height);
    const s=e.querySelector('span');if(s.scrollWidth>s.clientWidth+1||s.getBoundingClientRect().width>a.width+8)bad.push(n+' word cut');for(const [x,y] of [[a.left+6,a.top+a.height/2],[a.right-6,a.top+a.height/2],[a.left+a.width/2,a.top+6],[a.left+a.width/2,a.bottom-6]]){const q=document.elementFromPoint(x,y);if(!q||!e.contains(q))bad.push(n+' covered by '+(q&&(q.id||q.className||q.tagName)));}
    for(const o of document.querySelectorAll('button,input,select,a[href]')){if(P.includes(o)||!o.checkVisibility())continue;const c=o.getBoundingClientRect();if(c.width<2||getComputedStyle(o).opacity==='0')continue;const ix=Math.min(a.right,c.right)-Math.max(a.left,c.left),iy=Math.min(a.bottom,c.bottom)-Math.max(a.top,c.top);if(ix>3&&iy>3&&!(o.closest('aside')&&!o.closest('aside.open')))bad.push(n+' over '+(o.id||o.dataset.mood||o.className));}}return [...new Set(bad)].join('; ');});
  ok(!r||(r==='hidden'&&m==='studio'&&w<500),`8. ${m} ${w}x${h}: the band slimes fit ${r}`);};
const want=(process.env.WILD_ONLY||'').split(',').filter(Boolean),q=Object.keys(parts).filter(k=>!want.length||want.some(w=>k.startsWith(w)));
await Promise.all([0,1,2,3].map(async()=>{while(q.length){const k=q.shift();try{await run(parts[k]);}catch(e){ok(false,k+': '+e.message.split('\n')[0]);}}}));await b.close();
console.log(FAIL.length?'\n'+FAIL.length+' FAILURE(S)':'\nthe wild version works');process.exit(FAIL.length?1:0);})();
