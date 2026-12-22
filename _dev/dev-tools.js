// ============================================================================================
//  TOOLS TEST — the four standalone instruments.
//  Three of them BORROW studio's live panel and must hand it back on close; if they don't, studio
//  loses its circle of fifths / chord editor / step grid for the rest of the session. That is the
//  failure mode this suite exists for. Also: every window opens, every window closes, the exit and
//  back buttons are real 44px targets, and the metronome actually clicks.
//  Needs a local server: python3 -m http.server 8765
//  Run: node dev-tools.js
// ============================================================================================
const {launch}=require('./browser');   // one place decides where Chromium is - see _dev/browser.js
const FAIL=[];const ok=(c,m)=>{console.log((c?'  PASS  ':'  FAIL  ')+m);if(!c)FAIL.push(m);};
const TOOLS=[['metro','Metronome'],['cof','Circle of fifths'],['chord','Chords'],['drums','Drum machine']];

(async()=>{const b=await launch();
 for(const [tag,w,h] of [['desktop',1280,900],['phone',393,852]]){
  const ctx=await b.newContext({viewport:{width:w,height:h},hasTouch:w<600,isMobile:w<600});
  const p=await ctx.newPage();
  await p.addInitScript(()=>{try{localStorage.setItem('slimehedron-coach','1')}catch(e){}});
  const errs=[];p.on('pageerror',e=>errs.push(String(e).slice(0,90)));
  await p.goto('http://127.0.0.1:8765/index.html');await p.waitForTimeout(900);

  // the shelf is on the front door, under the three doors
  const card=await p.evaluate(()=>{const e=document.getElementById('toolsCard');if(!e)return null;
    const r=e.getBoundingClientRect(),cards=document.getElementById('modeCards').getBoundingClientRect();
    const o=[...document.querySelectorAll('.modeCard')].map(x=>x.getBoundingClientRect());
    return {h:Math.round(r.height),below:o.length===3&&o.every(q=>q.top<r.top-2||(Math.abs(q.top-r.top)<4&&q.right<=r.left+1)),on:r.bottom<=innerHeight+1};});
  ok(!!card,'['+tag+'] there is a tools card on the front door');
  if(card){ok(card.below,'['+tag+'] and it comes after the three rooms');
           ok(card.h>=44,'['+tag+'] and it is a real target ('+card.h+'px)');}

  // open the shelf
  await (w<600?p.tap('#toolsCard'):p.click('#toolsCard'));
  await p.waitForTimeout(2200);
  const menu=await p.evaluate(()=>({on:document.getElementById('toolsOv').classList.contains('on'),
    picks:[...document.querySelectorAll('#toolsOv [data-tool]')].map(e=>e.dataset.tool)}));
  ok(menu.on,'['+tag+'] tapping it opens the tools window');
  ok(menu.picks.length===4,'['+tag+'] with all four tools ('+menu.picks.join(', ')+')');

  // where studio's panels live BEFORE anything is borrowed
  const homes=await p.evaluate(()=>{const g=id=>{const e=document.getElementById(id);
    return e?(e.parentNode.id||e.parentNode.className||e.parentNode.tagName):null;};
    return {cofWheel:g('cofWheel'),chordPanel:g('chordPanel'),stepGrid:g('stepGrid')};});

  for(const [k,title] of TOOLS){
    await p.click('#toolsOv [data-tool="'+k+'"]');await p.waitForTimeout(700);
    const r=await p.evaluate(()=>{const c=document.querySelector('#toolsOv .twCard');
      const head=document.querySelector('#toolsOv .twHead b');
      const xs=[...document.querySelectorAll('#toolsOv .twX')].map(e=>{const q=e.getBoundingClientRect();
        return Math.round(Math.min(q.width,q.height));});
      const body=document.querySelector('#toolsOv .twBody');
      const host=document.querySelector('#toolsOv .twHost');
      const cr=c?c.getBoundingClientRect():null;
      return {title:head?head.textContent:'', xs, onScreen:cr?(cr.top>=-1&&cr.left>=-1&&cr.right<=innerWidth+1):false,
        w:cr?Math.round(cr.width):0, filled:host?host.children.length:(body?body.children.length:0),
        vw:innerWidth};});
    ok(r.title===title,'['+tag+'] '+k+' opens its own window ("'+r.title+'")');
    ok(r.filled>0,'['+tag+'] '+k+' has something in it');
    ok(r.xs.length>=1&&r.xs.every(v=>v>=44),'['+tag+'] '+k+' close/back buttons are 44px+ ('+r.xs.join(',')+')');
    ok(r.onScreen,'['+tag+'] '+k+' window is fully on screen');
    ok(r.w>=Math.min(320,r.vw*0.8),'['+tag+'] '+k+' window is ENLARGED, not a tooltip ('+r.w+'px of '+r.vw+')');
    if(k==='metro'){
      await p.click('#toolsOv [data-tw="mstart"]');await p.waitForTimeout(1400);
      const lit=await p.evaluate(()=>document.querySelectorAll('#twBeats i.on').length);
      ok(lit>=1,'['+tag+'] the metronome runs and shows the beat ('+lit+' lit)');
      // the clicks are even, and the arm turns round ON them (what you see is what you hear)
      const m=await p.evaluate(()=>new Promise(done=>{const T=[];const t0=performance.now();(function f(){const a=document.getElementById('mtArm').style.transform.match(/-?[\d.]+/);T.push([AC.currentTime-(AC.outputLatency||AC.baseLatency||0),a?+a[0]:0]);
        performance.now()-t0<2600?requestAnimationFrame(f):done({log:window._twMetro(),T});})();}));
      const gaps=m.log.slice(1).map((e,i)=>e.t-m.log[i].t),P=m.log[0].P,off=Math.max(...gaps.map(g=>Math.abs(g-P)))*1000;
      ok(gaps.length>=3&&off<1,'['+tag+'] the clicks are '+Math.round(P*1000)+' ms apart, every one ('+off.toFixed(2)+' ms off at most)');
      const at=m.log.filter(e=>e.t>m.T[0][0]&&e.t<m.T[m.T.length-1][0]-.05).map(e=>Math.abs(m.T.reduce((x,y)=>Math.abs(y[0]-e.t)<Math.abs(x[0]-e.t)?y:x)[1]));
      ok(at.length>=2&&at.every(a=>a>22),'['+tag+'] the arm is at the end of its swing on every click ('+at.map(a=>a.toFixed(0)).join(', ')+' of 27 degrees)');
      await p.click('#toolsOv [data-tw="mstart"]');}
    if(k==='cof'){const at=()=>p.evaluate(()=>[((S.root%12)+12)%12,document.querySelector('.cwSlime').style.left]);const a=await at();
      await p.evaluate(()=>{const c=document.querySelectorAll('.cofNode')[8];c.dispatchEvent(new MouseEvent('click',{bubbles:true}));});await p.waitForTimeout(500);const b=await at();
      ok(b[0]===8&&a[1]!==b[1],'['+tag+'] a tapped key becomes the key and the slime hops to it ('+a[0]+' -> '+b[0]+')');}
    if(k==='chord'){await p.evaluate(()=>{CHORD_MODE.prog=[];});for(const i of [0,5,3])await p.click('.chPad[data-ch="'+i+'"]');
      const c=await p.evaluate(()=>({n:CHORD_MODE.prog.length,s:document.querySelectorAll('#chSong button').length,old:document.querySelectorAll('#cpChips .cpChip').length}));
      ok(c.n===3&&c.s===3&&c.old===3,'['+tag+'] three pads tapped are three chords in the song, here and in the studio panel ('+c.n+', '+c.s+', '+c.old+')');
      await p.click('[data-tw="run"]');await p.waitForTimeout(900);const r1=await p.evaluate(()=>[S.playing,document.querySelectorAll('#chSong .now').length]);
      ok(r1[0]&&r1[1]===1,'['+tag+'] play plays them and shows which one is sounding');await p.click('#chSong button');
      ok(await p.evaluate(()=>CHORD_MODE.prog.length)===2,'['+tag+'] a tapped chord comes out of the song');}
    if(k==='drums'){const cell=()=>p.evaluate(()=>[document.querySelector('.drCell[data-dv="s"][data-di="3"]').classList.contains('on'),document.querySelector('#stepGrid .sgCell[data-v="s"][data-i="3"]').classList.contains('on')]);
      const a=await cell();await p.click('.drCell[data-dv="s"][data-di="3"]');await p.waitForTimeout(80);const b=await cell();
      ok(a[0]===a[1]&&b[0]===b[1]&&a[0]!==b[0],'['+tag+'] a big square and the studio grid are the same pattern ('+a+' -> '+b+')');
      const sz=await p.evaluate(()=>{const r=document.querySelector('.drCell').getBoundingClientRect();return [Math.round(r.width),Math.round(r.height),document.querySelector('.twCard').scrollWidth-document.querySelector('.twCard').clientWidth];});
      ok(sz[1]>=44&&sz[0]>=30&&sz[2]<=1,'['+tag+'] the squares are '+sz[0]+'x'+sz[1]+' and nothing runs off the side');}
    await p.click('#toolsOv [data-tw="back"]');await p.waitForTimeout(500);
    ok(!(await p.evaluate(()=>S.playing)),'['+tag+'] leaving '+k+' stops its sound');
  }

  // THE ONE THAT MATTERS: every borrowed panel went home
  await p.evaluate(()=>window._toolsClose&&window._toolsClose());
  await p.waitForTimeout(400);
  const back=await p.evaluate(()=>{const g=id=>{const e=document.getElementById(id);
    return e?(e.parentNode.id||e.parentNode.className||e.parentNode.tagName):null;};
    return {cofWheel:g('cofWheel'),chordPanel:g('chordPanel'),stepGrid:g('stepGrid'),
            leftBehind:document.querySelectorAll('#toolsOv #cofWheel,#toolsOv #chordPanel,#toolsOv #stepGrid').length};});
  for(const id of ['cofWheel','chordPanel','stepGrid'])
    ok(back[id]===homes[id],'['+tag+'] #'+id+' was handed back to studio ('+homes[id]+' -> '+back[id]+')');
  ok(back.leftBehind===0,'['+tag+'] nothing is stranded inside the tools overlay');

  const real=errs.filter(e=>!/ServiceWorker/.test(e));
  ok(real.length===0,'['+tag+'] no page errors'+(real.length?': '+real[0]:''));
  await ctx.close();}
 await b.close();
 console.log('\n'+(FAIL.length?FAIL.length+' FAILURE(S)':'all four tools open, close, and give studio its panels back'));
 process.exit(FAIL.length?1:0);})();
