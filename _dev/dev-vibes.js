// ============================================================================================
//  VIBES (ADR 0016): the default controls a kid or a first-timer meets, and the switch to every control.
//  Flah 2026-12-21: "more intuitive and fun controls that rely more on vibes and less traditional boring shit ...
//  give option to switch between the default vibes and advanced controls". Checks, in a real browser:
//    1. a first visit to studio opens on vibes: at most 30 controls on a computer, none of the old rig showing
//    2. each mood really changes the band: its scale, rhythm, wave and tempo, it plays, and its button is the lit one
//    3. dragging the slime changes the SOUND at the speakers' end: bright has more top than dark, wild is faster than calm
//    4. the slime's own wobble goes on around where the pad put it, and a mood keeps its scale through the key journey
//    5. the switch: advanced brings the whole rig back, is remembered over a reload, and vibes comes back
//    6. it fits: every word whole, every target 44 px, nothing off the screen or over another control, on 7 screens
//    7. play: moods in the left column (no "sine"), five of them
//    8. the site, the plugin and the FM-1 have the same moods (their three lists, read from the code)
//    9. (ADR 0019) the die goes deeper: 1st press a mix of the moods, 2nd a scale only a hand picks in a tank with portals, 3rd to 5th
//       an impossible shape; notes sound at every step; another mood brings the scale, the space and the shape back
//  Needs the server on :8765. Run: node _dev/dev-vibes.js   (~40 s; its parts run side by side)
//  VIBES_ONLY=sound,studio,sw,play,dice,"fit phone" runs only those parts.
//  VIBES_PAGE=<name>.html checks another copy of the page in the project root (how it was sabotaged).
// ============================================================================================
process.env.SLIME_UI='vibes';
const {launch}=require('./browser');const fs=require('fs');
const FAIL=[];const ok=(c,m)=>{console.log((c?'  PASS  ':'  FAIL  ')+m);if(!c)FAIL.push(m);};
const PAGE=process.env.VIBES_PAGE||'index.html',U='http://127.0.0.1:8765/'+PAGE+'?m=';
const COACHED=()=>{for(const k of ['slimehedron-coach','slimehedron-coach-studio','slimehedron-tapped'])localStorage.setItem(k,'1');};
const open=async(b,m,w,h,mob)=>{const c=await b.newContext({viewport:{width:w,height:h},hasTouch:!!mob,isMobile:!!mob});const p=await c.newPage();
  p.errs=[];p.on('pageerror',e=>p.errs.push(e.message));p.on('console',x=>{if(/vibes skipped/.test(x.text()))p.errs.push(x.text());});
  await p.addInitScript(COACHED);await p.goto(U+m);await p.waitForTimeout(2600);return p;};
const shown=(p,s)=>p.evaluate(s=>{const e=document.querySelector(s);return !!e&&e.checkVisibility()&&e.getBoundingClientRect().width>1;},s);
const tap=(p,m)=>p.evaluate(m=>[...document.querySelectorAll('[data-mood="'+m+'"]')].find(e=>e.checkVisibility()).click(),m);
// the site's list, from its code
const site=fs.readFileSync(PAGE,'utf8'),block=site.slice(site.indexOf('const MOODS=['));
const MOODS=eval(block.slice(block.indexOf('['),block.indexOf('];')+1));

const parts={
 async studio(b){const p=await open(b,'studio',1440,900);
  const n=await p.evaluate(()=>[...document.querySelectorAll('button,input,select,summary,.toggle,[role=slider]')].filter(e=>e.checkVisibility()&&e.getBoundingClientRect().width>0).length);
  ok(n<=30,`1. a first visit to studio meets ${n} controls (at most 30; it was 697)`);
  const old=[];for(const s of ['#studioBar','#stepGrid','#mixer','#advReveal','#padWrap'])if(await shown(p,s))old.push(s);
  ok(!old.length&&await shown(p,'#vibePad')&&await shown(p,'#moods'),'1. moods and the slime pad show, the old rig does not'+(old.length?': '+old:''));
  for(const m of MOODS){await tap(p,m.n);await p.waitForTimeout(700);
   const r=await p.evaluate(()=>({scale:S.scale,kit:drumKit,wave:S.wave,bpm:S.bpm,on:S.playing&&drumOn&&bandOn,sp:TSPACE.cur,lit:[...document.querySelectorAll('#moods [aria-pressed=true]')].map(b=>b.dataset.mood).join()}));
   ok(r.scale===m.scale&&r.kit===m.kit&&r.wave===m.wave&&Math.abs(r.bpm-m.bpm)<1&&r.on&&r.lit===m.n&&(!m.space||r.sp===m.space),`2. ${m.n}: ${r.scale}, ${r.kit}, ${r.wave}, ${r.bpm} bpm, playing, lit (${r.lit})`);}
  await p.evaluate(()=>{const k=$('drumKit');k.value=[...k.options].find(o=>o.value!==drumKit).value;k.dispatchEvent(new Event('change'));});await p.waitForTimeout(700);
  ok(await p.evaluate(()=>!document.querySelector('#moods [aria-pressed=true]')),'2. another rhythm picked: no mood claims to be on');
  ok(!p.errs.length,'studio: no page errors'+(p.errs[0]?': '+p.errs[0]:''));},
 async sound(b){const p=await open(b,'studio',1440,900);await tap(p,'rainy');
  const box=await p.evaluate(()=>{const r=document.getElementById('vibePad').getBoundingClientRect();return {x:r.x,y:r.y,w:r.width,h:r.height};});
  const drag=async(fx,fy)=>{await p.mouse.move(box.x+box.w*.5,box.y+box.h*.5);await p.mouse.down();await p.mouse.move(box.x+box.w*fx,box.y+box.h*fy,{steps:6});await p.mouse.up();await p.waitForTimeout(150);return p.evaluate(()=>({bpm:S.bpm,busy:PAD.x,cut:+$('cut').value,c:MODS.find(m=>m.id==='cut').c}));};
  const calm=await drag(.12,.5),wild=await drag(.88,.5);
  ok(wild.bpm>calm.bpm*1.3&&wild.busy>.9&&calm.busy<.1,`3. calm to wild: ${calm.bpm} to ${wild.bpm} bpm, the band ${calm.busy.toFixed(2)} to ${wild.busy.toFixed(2)} busy`);
  for(let i=0;i<4;i++){await drag(.12,.5);await drag(.88,.5);}
  const again=await drag(.88,.5);ok(Math.abs(again.bpm-wild.bpm)<.6,`3. back and forth four times, the tempo has not crept (${wild.bpm}, ${again.bpm})`);
  // the melody's own voice, rendered through the live filter setting: its brightness (spectral centroid) at each end
  const lv=async fy=>{const s=await drag(.5,fy);return s.cut;};
  const measure=()=>p.evaluate(async()=>{const an=AC.createAnalyser();an.fftSize=4096;an.smoothingTimeConstant=0;(window.__out||master).connect(an);if(drumOn)$('drumBtn').click();if(bandOn)$('bandBtn').click();
    await new Promise(r=>setTimeout(r,900));const f=new Float32Array(2048);let num=0,den=0;
    for(let i=0;i<14;i++){trigger(centsForDegree([0,2,4,1][i%4])+1200,.8,0,true,true);for(let k=0;k<3;k++){await new Promise(r=>setTimeout(r,45));an.getFloatFrequencyData(f);
      for(let j=4;j<2048;j++){const a=Math.pow(10,f[j]/10);if(a>1e-12){num+=a*j;den+=a;}}}}
    an.disconnect();return num/Math.max(1e-20,den)*AC.sampleRate/4096;});
  await p.evaluate(()=>{const w=$('waveSeg').querySelector('[data-w=sawtooth]');w.click();});
  const cb=await lv(.18),hb=await measure(),cd=await lv(.82),hd=await measure();
  ok(cb>cd+40&&hb>hd*1.25,`3. bright to dark: the filter ${cb} to ${cd}, the sound's centre ${Math.round(hb)} to ${Math.round(hd)} Hz`);
  const wob=await p.evaluate(async()=>{const a=[];if(!S.slimeMode)$('slimeBig').click();const t0=performance.now()+6e4;for(let i=0;i<2400;i++){slimeModStep(t0+i*16.7);if(i>1100&&i%40===0)a.push(+$('cut').value);}   /* a whole wobble (~29 s) in one go */return {a,c:MODS.find(m=>m.id==='cut').c};});
  ok(new Set(wob.a).size>3&&wob.a.every(v=>Math.abs(v-wob.c)<=24),`4. the slime still wobbles the filter, round the pad's spot (${Math.min(...wob.a).toFixed(1)}..${Math.max(...wob.a).toFixed(1)} round ${wob.c.toFixed(0)})`);
  ok(!p.errs.length,'sound: no page errors'+(p.errs[0]?': '+p.errs[0]:''));},
 async sw(b){const p=await open(b,'studio',1440,900);
  await p.click('#uiSeg [data-ui=all]');await p.waitForTimeout(500);
  const all=async()=>await shown(p,'#studioBar')&&await shown(p,'#stepGrid')&&await shown(p,'#mixer')&&!(await shown(p,'#vibePad'));
  ok(await all(),'5. advanced: the strip, the drum grid and the mixer are back');
  await p.reload();await p.waitForTimeout(2600);ok(await all(),'5. a reload keeps advanced');
  await p.click('#uiSeg [data-ui=vibes]');await p.waitForTimeout(400);ok(await shown(p,'#vibePad')&&!(await shown(p,'#studioBar')),'5. vibes again: one tap');
  await tap(p,'spooky');await p.waitForTimeout(2500);await p.reload();await p.waitForTimeout(2600);
  const s=await p.evaluate(()=>({m:(window._moodNow()||{}).n,x:parseFloat($('vibePuck').style.left)}));ok(s.m==='spooky'&&Math.abs(s.x-(12+76*.35))<1,'5. a reload keeps the mood and where the slime sat ('+s.m+', '+s.x+'%)');
  ok(!p.errs.length,'switch: no page errors'+(p.errs[0]?': '+p.errs[0]:''));},
 async play(b){const p=await open(b,'play',1440,900);
  const l=await p.evaluate(()=>[...document.querySelectorAll('#psWaves .psItem')].filter(e=>e.checkVisibility()).map(e=>e.innerText.trim()));
  ok(l.join()==='sunny,sleepy,party,spooky,surprise','7. play: the left column is '+l.join(', '));
  await tap(p,'spooky');await p.waitForTimeout(900);
  const r=await p.evaluate(()=>({k:drumKit,on:drumOn&&bandOn&&S.playing,lit:[...document.querySelectorAll('#psWaves .psBtn.on')].filter(e=>e.checkVisibility()).map(e=>e.dataset.mood).join()}));
  ok(r.k==='march'&&r.on&&r.lit==='spooky','7. play: a tap on spooky plays it and lights only it ('+r.lit+')');
  const j=await p.evaluate(()=>{const a=new Set(),r=new Set();for(let i=0;i<12;i++){keyJourney();a.add(S.scale);r.add(S.root);}return {s:[...a],r:r.size};});
  ok(j.s.join()==='harmMin'&&j.r>2,`4. twelve key moves: spooky stays ${j.s}, over ${j.r} keys`);
  ok(!p.errs.length,'play: no page errors'+(p.errs[0]?': '+p.errs[0]:''));}
,
 async dice(b){const p=await open(b,'play',1180,820,1);await p.evaluate(()=>{window.__hits=0;const t=window.trigger||trigger;window.trigger=trigger=function(){window.__hits++;return t.apply(this,arguments);};if(!S.autoNotes)$('autoNotesBtn').click();});
  const st=()=>p.evaluate(()=>({sc:S.scale,far:ADV_SCALES.has(S.scale),sh:String(S.shape),imp:isImpName(S.shape),sp:TSPACE.pick,word:[...document.querySelectorAll('#psWaves [data-mood=surprise]')][0].parentElement.innerText.trim(),hits:__hits,bad:balls.some(q=>!isFinite(q.x)),pin:_shapePinned}));
  const wd=await p.evaluate(()=>Math.round(document.querySelector('#psWaves .md .psBtn:not(.on)').getBoundingClientRect().width));ok(wd>=78,'7. an iPad on its side: a mood is '+wd+' px wide (the mixer 4 px beside the column used to shrink it to 49)');
  const home=await st(),s=[];let last='';
  for(let i=0;i<5;i++){await tap(p,'surprise');await p.waitForTimeout(400);const a=await st();await p.waitForTimeout(4200);const z=await st();s.push(Object.assign(a,{n:z.hits-a.hits,bad:a.bad||z.bad,moved:a.sh!==last}));last=a.sh;}
  ok(!s[0].far&&!s[0].imp&&s[0].word==='weirder','9. the die, 1st press: a mix of the moods ('+s[0].sc+'), and the word is now '+s[0].word);
  ok(s[1].far&&!s[1].imp&&s[1].sp==='portal','9. 2nd: a scale only a hand picks, and portals ('+s[1].sc+')');
  ok(s[2].imp&&s[3].imp&&s[4].imp&&s[4].moved&&s[2].far&&s[3].far&&s[4].far,'9. 3rd to 5th: shapes that cannot exist ('+s[2].sh+', '+s[3].sh+', '+s[4].sh+')');
  ok(s.every(q=>q.n>0&&!q.bad),'9. notes sound at every step ('+s.map(q=>q.n).join(', ')+')');
  await tap(p,'sunny');await p.waitForTimeout(700);const e=await st();
  ok(e.sc==='major'&&!e.imp&&e.sp===home.sp&&!e.pin&&e.word==='surprise','9. sunny: '+e.sc+', shape '+e.sh+', space '+e.sp+', the word is '+e.word+' again');
  ok(!p.errs.length,'dice: no page errors'+(p.errs[0]?': '+p.errs[0]:''));}
};
for(const [tag,w,h,mob] of [['1440',1440,900],['1280',1280,720],['1024',1024,768],['ipad',820,1180,1],['phone',390,844,1],['small',360,640,1],['landscape',844,390,1],['landscape small',667,375,1]])
 parts['fit '+tag]=async b=>{const p=await open(b,'studio',w,h,mob);if(await shown(p,'#menuBtn')&&!await p.evaluate(()=>document.querySelector('aside').classList.contains('open'))){await p.click('#menuBtn');await p.waitForTimeout(600);}   /* (upright, the moods are out already) */
  await tap(p,'surprise');await p.waitForTimeout(300);
  const r=await p.evaluate(()=>{const bad=[],R=e=>e.getBoundingClientRect(),els=[...document.querySelectorAll('#uiSeg button,.moodBtn,#vibePad')];
   for(const e of els){const n=e.id||e.textContent.trim();if(!e.checkVisibility()){bad.push(n+' hidden');continue;}const q=R(e);
    if(q.width<43.5||q.height<43.5)bad.push(n+' '+Math.round(q.width)+'x'+Math.round(q.height));
    if(q.left<-1||q.right>innerWidth+1||q.top<-1||q.bottom>innerHeight+1)bad.push(n+' off screen');
    const s=e.querySelector('span:not(.vx)');if(s&&(s.scrollWidth>e.clientWidth||R(s).bottom>q.bottom+1||R(s).top<q.top))bad.push(n+' word cut');
    const at=document.elementFromPoint(q.left+q.width/2,q.top+q.height/2);if(!at||!(e===at||e.contains(at)))bad.push(n+' covered by '+(at&&(at.id||at.className)));}
   for(let i=0;i<els.length;i++)for(let k=i+1;k<els.length;k++){const a=R(els[i]),c=R(els[k]);if(a.left<c.right-1&&a.right>c.left+1&&a.top<c.bottom-1&&a.bottom>c.top+1)bad.push('overlap '+i+'/'+k);}
   return bad;});
  ok(!r.length&&!p.errs.length,`6. [${tag} ${w}x${h}] everything whole, 44 px, on the screen, uncovered`+(r.length?': '+r.slice(0,5).join(' | '):'')+(p.errs[0]||''));};

(async()=>{const b=await launch();
 // the sound part alone (it listens), then the rest side by side
 if(process.env.VIBES_ONLY)for(const k in parts)if(!process.env.VIBES_ONLY.split(',').includes(k))delete parts[k];
 if(parts.sound)await parts.sound(b).catch(e=>ok(false,'sound: '+e.message));delete parts.sound;
 const q=Object.entries(parts);await Promise.all([1,2,3,4,5,6].map(async()=>{while(q.length){const [n,f]=q.shift();await f(b).catch(e=>ok(false,n+': '+e.message.split('\n')[0]));}}));
 await b.close();
 // 8. one list, three homes
 const want=MOODS.map(m=>[m.n,m.scale,m.kit,m.wave,m.space||''].join(' ')).join('\n');
 const pl=fs.readFileSync('vst/slimehedron-plugin/ui/index.html','utf8'),pb=pl.indexOf('const MOODS=[');
 if(pb<0)ok(false,'8. the plugin has moods');else{const P=eval(pl.slice(pl.indexOf('[',pb),pl.indexOf('];',pb)+1));ok(P.map(m=>[m.n,m.scale,m.kit,m.wave,m.space||''].join(' ')).join('\n')===want,'8. the plugin has the same moods: scale, rhythm, wave, space');}
 const fm=fs.readFileSync('fm1/firmware/slime_ui.c','utf8'),F=[...fm.matchAll(/\{"(\w+)", "(\w+)", "(\w+)", (\d+),/g)].map(m=>[m[1],m[2],m[3],m[4]].join(' ')).join('\n');
 ok(F===MOODS.map(m=>[m.n,m.scale,m.kit,m.bpm].join(' ')).join('\n'),'8. the FM-1 has the same moods: scale, rhythm, tempo');
 console.log(FAIL.length?'\n'+FAIL.length+' FAILED':'\nALL PASS');process.exit(FAIL.length?1:0);})();
