// ============================================================================================
//  WHAT THE 2026-12-24 REVIEW FOUND (14 bugs no suite saw). Needs the local server on 8765. Run: node _dev/dev-kept.js
//    1. keep that: a stop from anywhere ends the ring; the offer counts only the music since the last start
//    2. portals from the pad's wild edge: a mood shuts them, and so does calm after a reload
//    3. play's button on a kept band starts that band; a first visit starts sunny; a slow press starts it and does not stop it
//    4. a shape picked by hand after the die stays; a pinned shape comes back pinned; after a reload a mood still undoes the die
//    5. the first roll can be taken back, with no mood ever tapped
//    6. learn: the any-scale menu outlives the turns; no pile of drums after a hidden tab; Space taps the slime
//    8. (the next review) go back brings the drums switch and the filter; a hand-picked space outlives the die; a press that slid off play
//    7. the phone sheet's x is on the sheet's top edge
// ============================================================================================
process.env.SLIME_UI='vibes';
const {launch}=require('./browser');const FAIL=[];const ok=(c,m)=>{console.log((c?'  PASS  ':'  FAIL  ')+m);if(!c)FAIL.push(m);};
(async()=>{const b=await launch(),U=(process.env.SLIME_URL||'http://127.0.0.1:8765')+'/index.html';   // SLIME_URL: another copy, for a control run
 const open=async(q,w=1440,h=900,seen=true)=>{const c=await b.newContext({viewport:{width:w,height:h},hasTouch:w<900}),p=await c.newPage();p.errs=[];p.on('pageerror',e=>p.errs.push(e.message));
  await p.addInitScript(s=>{for(const k of ['slimehedron-coach','slimehedron-coach-studio'])localStorage.setItem(k,'1');if(s)localStorage.setItem('slimehedron-tapped','1');},seen);await p.goto(U+q);await p.waitForTimeout(2000);return p;};
 const done=async(p,n)=>{ok(!p.errs.length,n+'. no page errors '+p.errs.slice(0,2));await p.context().close();};
 const mood=(p,m)=>p.evaluate(m=>document.querySelector('#moods [data-mood='+m+']').click(),m);
 const drag=async(p,x)=>{const r=await p.locator('#vibePad').boundingBox();await p.mouse.move(r.x+r.width/2,r.y+r.height/2);await p.mouse.down();await p.mouse.move(r.x+r.width*x,r.y+r.height*.4,{steps:4});await p.mouse.up();await p.waitForTimeout(200);};
 {const p=await open('?m=studio');await mood(p,'sunny');await p.waitForTimeout(3000);await p.evaluate(()=>setPlaying(false));await p.waitForTimeout(6000);
  await p.evaluate(()=>setPlaying(true));await p.waitForTimeout(7300);await p.evaluate(()=>$('playBtn').click());await p.waitForTimeout(200);
  const t=await p.evaluate(()=>!$('offer')||$('offer').hidden?'':$('offer').textContent),n=+(/(\d+)/.exec(t)||[])[1];ok(n>=6&&n<=9,'1. 7 s of music after a stop from elsewhere: "'+t+'"');await done(p,1);}
 {const p=await open('?m=studio');const sp=()=>p.evaluate(()=>TSPACE.pick);await mood(p,'sunny');await drag(p,.98);const a=await sp();await mood(p,'party');const c=await sp();
  await drag(p,.98);await p.reload();await p.waitForTimeout(2000);const d=await sp();await drag(p,.05);const e=await sp();
  ok(a==='portal'&&c==='auto'&&d==='portal'&&e==='auto','2. wild '+a+', a mood '+c+', wild and a reload '+d+', calm '+e);await done(p,2);}
 {const p=await open('?m=play');await p.click('#playBtn');await p.waitForTimeout(900);const f=await p.evaluate(()=>[_moodNow()&&_moodNow().n,drumOn&&bandOn&&S.playing].join());ok(f==='sunny,true','3. a first visit: '+f);
  await p.evaluate(()=>{document.querySelector('#psWaves [data-mood=spooky]').click();});await p.waitForTimeout(900);await p.reload();await p.waitForTimeout(2000);
  const box=await p.locator('#playBtn').boundingBox();await p.mouse.move(box.x+box.width/2,box.y+box.height/2);await p.mouse.down();await p.waitForTimeout(900);await p.mouse.up();await p.waitForTimeout(400);
  const k=await p.evaluate(()=>[S.scale,S.wave,drumKit,drumOn&&bandOn&&S.playing,$('playBtn').textContent.trim()].join());ok(k==='harmMin,square,march,true,⏸ pause','3. back on spooky, a slow press: '+k);await done(p,3);}
 {const p=await open('?m=studio');const pick=v=>p.evaluate(v=>{const e=$('shape');e.value=v;e.dispatchEvent(new Event('change'));},v),st=()=>p.evaluate(()=>[String(S.shape),_shapePinned].join()),imp=()=>p.evaluate(()=>IMP_NAMES.includes(String(S.shape)));
  const roll=async()=>{for(let i=0;i<3;i++)await mood(p,'surprise');await p.waitForTimeout(200);return imp();};
  await mood(p,'sunny');await pick('8');const r1=await roll();await mood(p,'sunny');const back=await st();ok(r1&&back==='8,true','4. a pinned octagon, the die, sunny: '+back);
  const r2=await roll();await pick('cube');await mood(p,'party');const hand=await st();ok(r2&&hand==='cube,true','4. a cube picked over the die stays: '+hand);
  await pick('5');const r3=await roll();await p.waitForTimeout(1000);await p.reload();await p.waitForTimeout(2000);const kept=await imp();await mood(p,'sunny');const un=await st();
  ok(r3&&kept&&un.startsWith('5,'),'4. a reload, still impossible ('+kept+'), sunny: '+un);await done(p,4);}
 {const p=await open('?m=studio');const st=()=>p.evaluate(()=>[S.scale,drumKit,S.wave,Math.round(S.bpm)].join());
  await p.evaluate(()=>{const e=$('scale');e.value='phrygian';e.dispatchEvent(new Event('change'));$('waveSeg').querySelector('[data-w=square]').click();setBpm(93);if(!S.playing)setPlaying(true);});const a=await st();await mood(p,'surprise');await p.waitForTimeout(300);
  const up=await p.evaluate(()=>{const o=$('offer');return !!o&&!o.hidden;});if(up)await p.click('#offer');await p.waitForTimeout(300);const c=await st();ok(up&&a===c&&a.startsWith('phrygian'),'5. the first roll taken back: '+a+' / '+c);await done(p,5);}
 {const p=await open('?m=learn&l=anyjam',820,1180);await p.waitForTimeout(600);await p.waitForSelector('#lgScale');await p.focus('#lgScale');
  const r=await p.evaluate(async()=>{const e=document.getElementById('lgScale'),n0=_labJam().rounds,T=performance.now();while(_labJam().rounds<n0+2&&performance.now()-T<25000)await new Promise(q=>setTimeout(q,200));
   return {turns:_labJam().rounds-n0,same:e.isConnected&&document.activeElement===e,done:!!document.querySelector('.lgDoneJam')};});ok(r.turns>=2&&r.same&&r.done,'6. the scale menu outlives two turns '+JSON.stringify(r));await done(p,6);}
 {const p=await open('?m=learn&l=cycle',820,1180);await p.waitForTimeout(600);await p.waitForFunction(()=>window._labCycle&&_labCycle.length>0);
  // a hidden tab: frames stop, the audio clock goes on
  await p.evaluate(()=>{const raf=window.requestAnimationFrame,q=[];window.requestAnimationFrame=f=>{q.push(f);return 0;};window._wake=()=>{window.requestAnimationFrame=raf;q.forEach(f=>raf(f));};});await p.waitForTimeout(9000);
  const r=await p.evaluate(async()=>{const n=_labCycle.length,now=AC.currentTime;_wake();await new Promise(q=>setTimeout(q,700));return {added:_labCycle.length-n,late:_labCycle.slice(n).filter(t=>t<now).length};});ok(r.added>=1&&r.added<=2&&!r.late,'6. back after 9 s with no frames: '+JSON.stringify(r));
  await p.focus('#lgPad');const hit=await p.evaluate(async()=>{const at=_labCycle[_labCycle.length-1]+2;const c=()=>document.querySelector('.lgCount').textContent;window._keyAt=null;const T=performance.now();
   while(performance.now()-T<9000){const n=_labCycle.find(t=>Math.abs(t-AC.currentTime)<.04);if(n){document.getElementById('lgPad').dispatchEvent(new KeyboardEvent('keydown',{key:' ',bubbles:true,cancelable:true}));await new Promise(q=>setTimeout(q,60));if(!/^0/.test(c()))break;}await new Promise(q=>setTimeout(q,8));}return c();});
  ok(/^1/.test(hit),'6. Space on the big one counts: '+hit);await done(p,6);}
 {const p=await open('?m=studio',390,844);await p.waitForTimeout(600);const r=await p.evaluate(()=>{const a=document.querySelector('aside').getBoundingClientRect(),m=$('menuBtn').getBoundingClientRect(),q=[...document.styleSheets].flatMap(s=>{try{return [...s.cssRules];}catch(e){return [];}});
   const vh=JSON.stringify(q.map(x=>x.cssText).filter(t=>/#menuBtn/.test(t)&&/--sheet/.test(t)));return {gap:Math.round(m.top+m.height/2-a.top),vh:/100vh/.test(vh)};});ok(Math.abs(r.gap)<=4&&!r.vh,'7. the x is on the edge, measured from the sheet\'s own foot '+JSON.stringify(r));await done(p,7);}
 await Promise.all([async()=>{const p=await open('?m=studio');const st=()=>p.evaluate(()=>[!!drumOn,!!bandOn,(+$('cut').value).toFixed(2),TSPACE.pick].join());
  await mood(p,'sunny');await p.evaluate(()=>{setSpace('curved');if(drumOn)$('drumBtn').click();S.slimeMode&&$('slimeBig').click();const e=$('cut');e.value=+e.min+(+e.max-+e.min)*.9;e.dispatchEvent(new Event('input',{bubbles:true}));});await p.waitForTimeout(200);const a=await st();
  await mood(p,'surprise');await p.waitForTimeout(200);const m=await st();await p.click('#offer');await p.waitForTimeout(250);const c=await st();ok(a===c&&a!==m&&a.startsWith('false'),'8. go back: '+a+' / rolled '+m+' / back '+c);
  for(let i=0;i<2;i++)await mood(p,'surprise');await mood(p,'party');const s=await p.evaluate(()=>TSPACE.pick);ok(s==='curved','8. curved picked by hand, the die twice, party: '+s);await done(p,8);},
 async()=>{const p=await open('?m=play',1440,900,false);const q=await p.locator('#playBtn').boundingBox();await p.mouse.move(q.x+q.width/2,q.y+q.height/2);await p.mouse.down();await p.waitForTimeout(60);await p.mouse.move(q.x+q.width/2,q.y-200);await p.mouse.up();await p.waitForTimeout(300);
  await p.evaluate(()=>{document.querySelector('#psWaves [data-mood=spooky]').click();if(!S.playing)setPlaying(true);});await p.waitForTimeout(400);await p.evaluate(()=>$('playBtn').click());await p.waitForTimeout(300);const s=await p.evaluate(()=>S.playing);ok(!s,'8. a press slid off play, then a click from the keyboard (as Space in studio does) pauses at once');await done(p,8);}].map(f=>f()));
 await b.close();console.log(FAIL.length?FAIL.length+' FAILED':'ALL PASS');process.exit(FAIL.length?1:0);})().catch(e=>{console.log('  FAIL  crashed: '+e.message);process.exit(1);});
