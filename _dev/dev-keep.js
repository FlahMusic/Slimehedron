// ============================================================================================
//  NOTHING GOOD IS LOST (ADR 0020). Needs the local server on 8765. Run: node _dev/dev-keep.js   (SHOTS=dir: pictures)
//    1. the die: "go back" brings the exact band before the roll (scale, kit, wave, tempo, pad, space, shape), and again
//       brings the roll back; it works from the deepest roll (an impossible shape)
//    2. pause after a while: "keep the last N seconds" saves a real take: sound in it, the right length, notes for MIDI
//    3. no offer after a second of music, or while recording; the pill is 44 px and covers no button on 4 screens
// ============================================================================================
process.env.SLIME_UI='vibes';
const {launch}=require('./browser');const FAIL=[];const ok=(c,m)=>{console.log((c?'  PASS  ':'  FAIL  ')+m);if(!c)FAIL.push(m);};
const SIZES=[['phone',390,844],['ipad',820,1180],['ipad-side',1180,820],['desktop',1440,900]];
(async()=>{const b=await launch();
 await Promise.all(SIZES.flatMap(([n,w,h])=>['play','studio'].map(async room=>{const c=await b.newContext({viewport:{width:w,height:h},hasTouch:w<1300});const p=await c.newPage();const errs=[];p.on('pageerror',e=>errs.push(e.message));
  await p.addInitScript(()=>{for(const k of ['slimehedron-coach','slimehedron-coach-studio','slimehedron-tapped'])localStorage.setItem(k,'1');});
  await p.goto('http://127.0.0.1:8765/index.html?m='+room);await p.waitForTimeout(2000);const L='['+n+' '+room+'] ';
  const tap=q=>p.evaluate(q=>[...document.querySelectorAll('[data-mood='+q+']')].find(e=>e.offsetWidth||document.body.classList.contains('mode-studio')).click(),q);
  const band=()=>p.evaluate(()=>[S.scale,drumKit,S.wave,Math.round(S.bpm),$('vibePuck').style.left,$('vibePuck').style.top,TSPACE.pick,String(S.shape),document.querySelector('[data-mood=surprise]').dataset.deep||'0'].join(' '));
  const pill=()=>p.evaluate(()=>{const e=$('offer');if(!e||e.hidden)return null;const r=e.getBoundingClientRect(),hit=[...document.querySelectorAll('button,select,input,#vibePad,#triMix')].filter(q=>q!==e&&q.checkVisibility()&&(()=>{const a=q.getBoundingClientRect();return a.width&&a.left<r.right-1&&a.right>r.left+1&&a.top<r.bottom-1&&a.bottom>r.top+1;})()).map(q=>q.id||q.textContent.slice(0,12));
    const top=document.elementFromPoint(r.x+r.width/2,r.y+r.height/2);return {t:e.textContent,h:r.height,in:r.left>=0&&r.right<=innerWidth,hit,top:top===e||hit.length>0&&'covered'};});
  await tap('party');await p.waitForTimeout(500);ok(!(await pill()),L+'3. a plain mood offers nothing');
  // the shape may re-form by itself on a burst (~64 bars): far longer than this test
  const seen=[await band()];for(let i=0;i<4;i++){await tap('surprise');await p.waitForTimeout(400);seen.push(await band());}
  const q=await pill();ok(q&&/go back/.test(q.t)&&q.h>=44&&q.in&&q.top===true&&!q.hit.length,L+'3. the pill is up, 44 px, on screen, on no other control ('+JSON.stringify(q)+')');
  if(process.env.SHOTS)await p.screenshot({path:process.env.SHOTS+'/keep-'+n+'-'+room+'.png'});
  const off=await p.evaluate(()=>{const s=[...document.querySelectorAll('[data-mood=surprise] svg')].find(e=>e.checkVisibility()&&e.getBoundingClientRect().width),r=s&&s.getBoundingClientRect(),a=s&&s.closest('button').getBoundingClientRect();return r?Math.round(Math.abs(r.x+r.width/2-a.x-a.width/2)):0;});ok(off<=2,L+'1. the turned die stays in the middle of its tile ('+off+' px off)');
  await p.click('#offer');await p.waitForTimeout(400);const back=await band();ok(back===seen[3],L+'1. back from the 4th roll: '+back+(back===seen[3]?'':'   WANTED '+seen[3]));
  await p.click('#offer');await p.waitForTimeout(400);const fwd=await band();ok(fwd===seen[4],L+'1. and the roll again: '+fwd+(fwd===seen[4]?'':'   WANTED '+seen[4]));
  await tap('sunny');await p.waitForTimeout(7600);
  await p.evaluate(()=>$('playBtn').click());await p.waitForTimeout(300);const k=await pill(),sec=k?+(/last (\d+) sec/.exec(k.t)||[])[1]:0;
  ok(sec>=8&&sec<=30,L+'2. pause offers to keep it ('+(k&&k.t)+')');
  if(k){await p.click('#offer');await p.waitForTimeout(1500);
   const t=await p.evaluate(async()=>{const d=await recDB(),l=await new Promise(r=>{const q=d.transaction('takes').objectStore('takes').getAll();q.onsuccess=()=>r(q.result);});if(!l.length)return null;const k=l[l.length-1],a=await new OfflineAudioContext(2,48000,48000).decodeAudioData(await k.blob.arrayBuffer()),x=a.getChannelData(0);let s=0,z=0,run=0,gap=0;for(const v of x){s+=v*v;if(v===0){run++;gap=Math.max(gap,run);}else run=0;}
     return {n:l.length,sec:a.duration,rms:Math.sqrt(s/x.length),parts:Object.keys(k.midi),notes:k.notes.melody.length+k.notes.drums.length};});
   ok(t&&t.n===1&&Math.abs(t.sec-sec)<1.2&&t.rms>.01&&t.parts.includes('drums')&&t.notes>10,L+'2. the take is real: '+JSON.stringify(t));}
  await p.evaluate(()=>{offer('');$('playBtn').click();});await p.waitForTimeout(1500);await p.evaluate(()=>$('playBtn').click());await p.waitForTimeout(200);ok(!(await pill()),L+'3. a second of music offers nothing');
  ok(!errs.length,L+'no page errors '+errs.slice(0,2));await c.close();})));
 await b.close();console.log(FAIL.length?FAIL.length+' FAILED':'ALL PASS');process.exit(FAIL.length?1:0);})();
