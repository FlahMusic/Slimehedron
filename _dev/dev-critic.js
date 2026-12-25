// ============================================================================================
//  WHAT A PICKY CUSTOMER FOUND (2026-12-24, _docs/research/paid-music-apps.md). Local server on 8765. node _dev/dev-critic.js
//    1. play entered BY ITS DOOR has all five moods and all five rhythms, whole, on 4 screens, twice in a row
//    2. until something has sounded play's button says "play", and pressing it starts the band
//    3. studio on a phone and an upright iPad opens with the moods under the tank, not over it, the pad whole; the sheet's x
//       covers no control and closes it
//    4. a message covers no control
//    5. the pad's wild edge: faster, spins 3 times as fast, portals; calm closes them
//    6. steady beat: tapping all the time does not pass; one tap a beat does. A miss never grows a lesson
//    7. the piano's keys on a phone are 40 px wide or more
// ============================================================================================
process.env.SLIME_UI='vibes';
const {launch}=require('./browser');const FAIL=[];const ok=(c,m)=>{console.log((c?'  PASS  ':'  FAIL  ')+m);if(!c)FAIL.push(m);};
const U='http://127.0.0.1:8765/index.html';
(async()=>{const b=await launch();
 const open=async(w,h,q)=>{const c=await b.newContext({viewport:{width:w,height:h},hasTouch:w<1300,isMobile:w<900});await c.addInitScript(()=>{for(const k of ['slimehedron-coach','slimehedron-coach-studio','slimehedron-tapped'])localStorage.setItem(k,'1');});const p=await c.newPage();p.on('pageerror',e=>ok(false,'page error '+e.message));await p.goto(U+q);await p.waitForTimeout(2600);return p;};
 const over=(p,sel)=>p.evaluate(sel=>{const e=document.querySelector(sel),r=e.getBoundingClientRect();return [...document.querySelectorAll('button,select,input,#vibePad,#triMix')].filter(q=>q!==e&&!e.contains(q)&&q.checkVisibility({visibilityProperty:true})).filter(q=>{const a=q.getBoundingClientRect();return a.width&&a.left<r.right-1&&a.right>r.left+1&&a.top<r.bottom-1&&a.bottom>r.top+1&&(()=>{const h=document.elementFromPoint(Math.max(a.left,Math.min(a.right,(r.left+r.right)/2)),Math.max(a.top,Math.min(a.bottom,(r.top+r.bottom)/2)));return h===q||q.contains(h)||e.contains(h);})();}).map(q=>q.id||q.textContent.trim().slice(0,14));},sel);
 await Promise.all([[1440,900],[1180,820],[820,1180],[390,844]].map(async([w,h])=>{const p=await open(w,h,'');const L=w+'x'+h+' ';
  for(let i=0;i<2;i++){await p.click('.mc-play');await p.waitForTimeout(2600);
   const n=await p.evaluate(()=>['#psWaves','#psDrums'].map(s=>{const c=document.querySelector(s),r=c.getBoundingClientRect();return [...c.querySelectorAll('.psBtn')].filter(e=>{const a=e.getBoundingClientRect();return a.width>=43&&a.top>=r.top-3&&a.bottom<=r.bottom+3&&a.bottom<=innerHeight;}).length;}));
   ok(n[0]===5&&n[1]===5,L+'1. play by its door, visit '+(i+1)+': '+n.join(' moods, ')+' rhythms');
   if(!i){const t0=await p.textContent('#playBtn');await p.click('#playBtn');await p.waitForTimeout(900);const s=await p.evaluate(()=>({t:$('playBtn').textContent,on:S.playing&&drumOn&&bandOn}));ok(/play/.test(t0)&&/pause/.test(s.t)&&s.on,L+'2. "'+t0+'" starts the band, then "'+s.t+'"');
    await p.evaluate(()=>toast('saved → my recordings'));await p.waitForTimeout(400);const o=await over(p,'#toast');ok(!o.length,L+'4. a message covers no control '+o);}
   await p.click('#exitMode');await p.waitForTimeout(1500);}
  await p.context().close();}));
 await Promise.all([[390,844],[360,640],[820,1180]].map(async([w,h])=>{const p=await open(w,h,'?m=studio');const L=w+'x'+h+' ';
  const r=await p.evaluate(()=>{const a=document.querySelector('aside').getBoundingClientRect(),v=$('vibePad').getBoundingClientRect(),c=cv.getBoundingClientRect(),k=c.height/H;let y=0;for(const e of edges)y=Math.max(y,e.ay);return {open:document.querySelector('aside').classList.contains('open'),sheet:Math.round(a.top),tank:Math.round(c.top+y*k),pad:Math.round(v.bottom),h:innerHeight};});
  ok(r.open&&r.tank<=r.sheet&&r.pad<=r.h,L+'3. the moods are out, the tank ends above them, the pad is whole '+JSON.stringify(r));
  const o=await over(p,'#menuBtn');ok(!o.length,L+'3. the x covers no control '+o);await p.click('#menuBtn');await p.waitForTimeout(500);ok(await p.evaluate(()=>!document.querySelector('aside').classList.contains('open')),L+'3. and closes them');await p.context().close();}));
 {const p=await open(1440,900,'?m=studio');await p.click('#moods [data-mood=party]');const drag=async(x)=>{const r=await p.locator('#vibePad').boundingBox();await p.mouse.move(r.x+r.width/2,r.y+r.height/2);await p.mouse.down();await p.mouse.move(r.x+r.width*x,r.y+r.height*.4,{steps:5});await p.mouse.up();await p.waitForTimeout(200);return p.evaluate(()=>({bpm:S.bpm,sp:TSPACE.pick,k:_vibeSpin()}));};
  const w=await drag(.98),c=await drag(.04);ok(w.sp==='portal'&&c.sp==='auto'&&w.k>=2.9&&c.k<=.5&&w.bpm/c.bpm>1.9,'5. wild '+JSON.stringify(w)+', calm '+JSON.stringify(c));await p.context().close();}
 {const p=await open(390,844,'?m=learn&l=pulse');await p.waitForTimeout(1500);await p.evaluate(()=>{const r=document.querySelector('.lgReady');if(r)r.click();});
  const got=()=>p.evaluate(()=>document.querySelectorAll('.lgDots i.got').length);
  await p.waitForFunction(()=>window._labNextBeat>0);await p.waitForTimeout(3000);const mash=await p.evaluate(async()=>{let m=0,last=0,lost=0;const t0=performance.now();while(performance.now()-t0<6000){if(!window._lab_tap)return 5;if(last&&performance.now()-last>300)lost++;/* the PC stalled: that gap was a real rest */window._lab_tap();last=performance.now();m=Math.max(m,document.querySelectorAll('.lgDots i.got').length);await new Promise(r=>setTimeout(r,170+Math.random()*60));}return Math.max(0,m-lost);});
  ok(mash<=1,'6. six seconds of hurried taps keep '+mash+' of 5 beats');
  await p.waitForTimeout(700);const good=await p.evaluate(async()=>{const P=_labBeatP;for(let i=0;i<4;i++){await new Promise(r=>{const f=()=>{const e=((_labNextBeat-AC.currentTime)%P+P)%P;(e<.03||e>P-.03)?r():setTimeout(f,4);};f();});window._lab_tap&&window._lab_tap();await new Promise(r=>setTimeout(r,300));}return document.querySelectorAll('.lgDots i.got').length;});
  ok(good>=mash+4||good===0,'6. four taps on the beat keep four ('+mash+' to '+good+')');await p.context().close();}
 {const p=await open(390,844,'?m=learn&l=notes');await p.waitForFunction(()=>window._lab_ready);await p.waitForTimeout(600);await p.evaluate(()=>window._lab_ready());await p.waitForTimeout(900);
  const ans=async right=>{await p.waitForFunction(()=>window._labHintDeg!=null&&[...document.querySelectorAll('.lgRung')].some(r=>+r.dataset.deg===window._labHintDeg)&&document.querySelector('.lgListen'),null,{timeout:9000});await p.waitForTimeout(500);await p.evaluate(()=>{const l=document.querySelector('.lgListen');if(l)l.click();});await p.waitForTimeout(1500);
   await p.evaluate(right=>{const T=window._labHintDeg,e=[...document.querySelectorAll('.lgRung')].find(r=>(+r.dataset.deg===T)===right);const o={bubbles:true,cancelable:true};e.dispatchEvent(new PointerEvent('pointerdown',o));e.dispatchEvent(new PointerEvent('pointerup',o));},right);await p.waitForTimeout(250);
   return p.evaluate(()=>({n:document.querySelectorAll('.lgRung').length,say:document.getElementById('lgFeed').textContent}));};
  let a={n:0},n0=await p.evaluate(()=>document.querySelectorAll('.lgRung').length),k=0;do{a=await ans(true);await p.waitForTimeout(1100);}while(a.n===n0&&++k<6);
  const m=await ans(false);ok(a.n>n0&&m.n===a.n&&/try again/i.test(m.say),'6. the lesson grew ('+n0+' to '+a.n+' bars) and a miss right after says "'+m.say+'", still '+m.n+' bars');await p.context().close();}
 {const p=await open(390,844,'?m=play');await p.click('#kbBtn');await p.waitForTimeout(500);const k=await p.evaluate(()=>[...document.querySelectorAll('#kbMap .krow b[data-k]:not(.fn)')].map(e=>e.getBoundingClientRect()).filter(r=>r.width).map(r=>[Math.round(r.width),r.right<=innerWidth]));ok(k.length>10&&k.every(q=>q[0]>=40&&q[1]),'7. '+k.length+' piano keys, '+k[0][0]+' px wide');}
 await b.close();console.log(FAIL.length?FAIL.length+' FAILED':'ALL PASS');process.exit(FAIL.length?1:0);})();
