// ============================================================================================
//  A SONG COMES BACK WHOLE (2026-11-30). Studio, a person changes EVERY control a song keeps (every slider and menu,
//  the switches, the segmented rows, the Groove and scale-lock checkboxes), saves the song, and opens it in a fresh
//  browser (nothing remembered): every one of them must read back as it was saved. dev-daw 4 checks a beat, the mixer,
//  the chords, the tempo and the kit; this one checks that no control was left out of the file.
//    1. the song file: every changed control comes back (names the ones that do not)
//    2. the share link: the same, opened from the link in a fresh browser
//    3. the autosave: the same after a reload of the page
//    4. the step menu shows the grid that is running (it said 1/8 while the slime had the bounces on 1/16)
//  Opened as a person opens them: with the slime on (studio's default). The slime's own sliders (MODS, and the delay
//  fader it drives, the spin and the 1/16 grid it sets when it switches on) are automation while it plays, and a song leaves them out
//  then (CODING_STANDARDS): not counted.
//  Found 2026-11-30: Groove and scale lock in no save; a song FILE opened with the slime on kept the old key, scale and
//  shape (the link path pinned the key and put the shape; the file path did not); studio reset the key to G major on
//  every visit. Sabotaged: SAVE_CHECKS emptied -> 1, 2, 3 red; the file path back to applySong -> 1 red; the studio
//  key reset on every visit -> 3 red; setDivUI not touching the menu -> 4 red.
//  Needs a local server: python -m http.server 8765. Run from the project root: node _dev/dev-roundtrip.js
// ============================================================================================
const {launch}=require('./browser');
const fs=require('fs'),os=require('os'),path=require('path');
const FAIL=[];const ok=(c,m)=>{console.log((c?'  PASS  ':'  FAIL  ')+m);if(!c)FAIL.push(m);};
const URL='http://127.0.0.1:8765/index.html?m=studio&view=2d';
const init=()=>{try{for(const k of ['slimehedron-coach','slimehedron-coach-studio','slimehedron-tapped'])localStorage.setItem(k,'1');}catch(e){}};

// what a song keeps, read from the page (the same lists the app saves from; device routing and editor scratch left out)
const READ=()=>{const SKIP=/^(midi|cp|twTempo$|ch(Mel|Drum|Bass|Pad)$)/,o={};
  document.querySelectorAll('input[type=range]').forEach(i=>{if(i.id&&!SKIP.test(i.id))o['r:'+i.id]=i.value;});
  document.querySelectorAll('select').forEach(i=>{if(i.id&&!SKIP.test(i.id))o['s:'+i.id]=i.value;});
  for(const id of ['dotT','quantT','randShapeT','velRandT','filtPwr','fxPwr']){const e=document.getElementById(id);if(e)o['t:'+id]=e.classList.contains('on');}
  for(const id of ['grooveT','scaleLockT']){const e=document.getElementById(id);if(e)o['c:'+id]=e.checked;}
  for(const id of ['divSeg','waveSeg','filtSeg']){const e=document.getElementById(id),a=e&&e.querySelector('.active');if(a)o['g:'+id]=[...e.children].indexOf(a);}
  return o;};

(async()=>{const b=await launch();
 const fresh=async()=>{const ctx=await b.newContext({viewport:{width:1440,height:900},acceptDownloads:true});await ctx.addInitScript(init);
   const p=await ctx.newPage();const errs=[];p.on('pageerror',e=>errs.push(e.message));p.errs=errs;p.ctx=ctx;return p;};
 const p=await fresh();
 await p.goto(URL);await p.waitForTimeout(2500);
 // the slime off first: it moves the key, the sliders and the shape by itself (a song keeps what a person set)
 await p.evaluate(()=>{if(S.slimeMode)document.getElementById('slimeBig').click();});await p.waitForTimeout(300);
 const before=await p.evaluate(READ);
 // change every one, through its own event, as a person would (a different value each, seeded)
 await p.evaluate(()=>{let seed=7;const rnd=()=>(seed=(seed*16807)%2147483647)/2147483647;
   const SKIP=/^(midi|cp|twTempo$|ch(Mel|Drum|Bass|Pad)$|slimeBig)/;
   document.querySelectorAll('select').forEach(e=>{if(!e.id||SKIP.test(e.id)||e.options.length<2)return;
     const opts=[...e.options].filter(o=>!o.disabled&&o.value!==e.value);if(!opts.length)return;
     e.value=opts[Math.floor(rnd()*opts.length)].value;e.dispatchEvent(new Event('change',{bubbles:true}));});
   document.querySelectorAll('input[type=range]').forEach(e=>{if(!e.id||SKIP.test(e.id))return;
     const lo=+e.min||0,hi=e.max===''?100:+e.max,st=e.step==='any'||!+e.step?(hi-lo)/100:+e.step,n=Math.round((hi-lo)/st);
     let v=lo+Math.round(rnd()*n)*st;if(String(+v.toFixed(6))===e.value)v=v>lo?v-st:v+st;
     e.value=String(+v.toFixed(6));e.dispatchEvent(new Event('input',{bubbles:true}));e.dispatchEvent(new Event('change',{bubbles:true}));});
   for(const id of ['quantT','randShapeT','velRandT','filtPwr','fxPwr']){const e=document.getElementById(id);if(e)e.click();}   // (dotT and divSeg are a hidden row
   // the step menu writes for itself: no person reaches them, and the menu sets them back on load)
   for(const id of ['grooveT','scaleLockT']){const e=document.getElementById(id);if(e){e.checked=!e.checked;e.dispatchEvent(new Event('change',{bubbles:true}));}}
   for(const id of ['waveSeg','filtSeg']){const e=document.getElementById(id);if(!e)continue;const a=e.querySelector('.active'),k=[...e.children].indexOf(a);
     const nb=e.children[(k+1)%e.children.length];if(nb)nb.click();}});
 await p.waitForTimeout(1200);
 const want=await p.evaluate(READ);
 const changed=Object.keys(want).filter(k=>JSON.stringify(want[k])!==JSON.stringify(before[k]));
 ok(changed.length>=20,'a person changed '+changed.length+' of the '+Object.keys(want).length+' controls a song keeps');
 const AUTO=await p.evaluate(()=>['r:dlyTop','r:spin','s:divSel','g:divSeg',...MODS.map(m=>'r:'+m.id)]);   // the slime's own (see the header;
   // switching it on sets the spin and locks the grid to 1/16, and the step menu shows it)
 const diff=(got)=>changed.filter(k=>!AUTO.includes(k)&&JSON.stringify(got[k])!==JSON.stringify(want[k])).map(k=>k+' '+JSON.stringify(want[k])+'->'+JSON.stringify(got[k]));
 const N=changed.filter(k=>!AUTO.includes(k)).length;

 // ---- 1. the song file ----
 const [dl]=await Promise.all([p.waitForEvent('download'),p.click('#songSave')]);
 const fpath=path.join(os.tmpdir(),'dev-roundtrip.slime');await dl.saveAs(fpath);
 const q=await fresh();await q.goto(URL);await q.waitForTimeout(2500);
 await q.setInputFiles('#songFile',fpath);await q.waitForTimeout(1500);
 const d1=diff(await q.evaluate(READ));
 ok(d1.length===0,'1. the song file opens back every changed control ('+(N-d1.length)+' of '+N+(d1.length?'; lost: '+d1.slice(0,6).join(', '):'')+')');
 ok(q.errs.length===0,'1. no page errors opening it ('+q.errs.slice(0,2).join(' | ')+')');await q.ctx.close();

 // ---- 2. the share link ----
 const link=await p.evaluate(async()=>{let u='';const orig=navigator.clipboard&&navigator.clipboard.writeText;
   try{navigator.clipboard.writeText=t=>{u=t;return Promise.resolve();};}catch(e){}
   document.querySelector('aside .songShare').click();for(let i=0;i<50&&!u;i++)await new Promise(r=>setTimeout(r,40));return u;});
 if(link){const l=await fresh();const lu=link.replace(/^https?:\/\/[^/]+\/[^?#]*/,'http://127.0.0.1:8765/index.html');
   await l.goto(lu);await l.waitForTimeout(3500);
   const d2=diff(await l.evaluate(READ));
   ok(d2.length===0,'2. the share link opens back every changed control ('+(N-d2.length)+' of '+N+(d2.length?'; lost: '+d2.slice(0,6).join(', '):'')+')');
   await l.ctx.close();}
 else ok(false,'2. the share button made a link');

 // ---- 3. the autosave: a reload of the same browser ----
 await p.evaluate(()=>{if(!S.slimeMode)document.getElementById('slimeBig').click();});   // back on, as a person leaves it
 await p.waitForTimeout(900);await p.reload();await p.waitForTimeout(3000);
 const d3=diff(await p.evaluate(READ));
 ok(d3.length===0,'3. a reload keeps every changed control ('+(N-d3.length)+' of '+N+(d3.length?'; lost: '+d3.slice(0,6).join(', '):'')+')');
 // ---- 4. the step menu shows the grid that is running (the slime locks it to 1/16 when it switches on) ----
 {const g=await fresh();await g.goto(URL);await g.waitForTimeout(2500);
  const rd=()=>g.evaluate(()=>{const d=S.div,b={0.5:'1/2',0.25:'1/4',0.125:'1/8',0.0625:'1/16',0.03125:'1/32'}[d];return {menu:document.getElementById('divSel').value,grid:b+(S.triplet?'T':'')};});
  const r0=await rd();
  await g.evaluate(()=>{const e=document.getElementById('divSel');e.value='1/8T';e.dispatchEvent(new Event('change',{bubbles:true}));});const r1=await rd();
  await g.evaluate(()=>{document.getElementById('slimeBig').click();});await g.waitForTimeout(200);
  await g.evaluate(()=>{document.getElementById('slimeBig').click();});await g.waitForTimeout(200);const r2=await rd();
  ok(r0.menu===r0.grid&&r1.menu===r1.grid&&r1.grid==='1/8T'&&r2.menu===r2.grid,'4. the step menu shows the grid that is running (studio opens: '+r0.menu+' / '+r0.grid+
    '; 1/8T picked: '+r1.menu+' / '+r1.grid+'; the slime off and on: '+r2.menu+' / '+r2.grid+')');
  await g.ctx.close();}
 ok(p.errs.length===0,'no page errors ('+p.errs.slice(0,2).join(' | ')+')');
 await b.close();
 console.log(FAIL.length?'\n'+FAIL.length+' FAILURE(S)':'\na song comes back whole: file, link and reload');process.exit(FAIL.length?1:0);})();
