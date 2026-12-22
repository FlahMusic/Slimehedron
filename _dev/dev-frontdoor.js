// THE FRONT DOOR (splash, 2026-12-22): it fits every screen, each door performs its own way, the slimes play when tapped,
// nothing sounds before a touch, the doors open by finger and by keyboard, and it holds still for reduced motion.
//   SAB=samedoor  every door performs the learn door's move      SAB=mute  the tune books no sound      SAB=tall  the doors are 60% taller
const {launch}=require('./browser.js');let fail=0;const ok=(c,m)=>{console.log((c?'  PASS  ':'  FAIL  ')+m);if(!c)fail++;};const SAB=process.env.SAB||'';
const URL='http://127.0.0.1:8765/index.html';
(async()=>{const b=await launch();
 const sab=p=>p.addInitScript(k=>{addEventListener('DOMContentLoaded',()=>{const s=document.createElement('style');
   if(k==='samedoor')s.textContent='.go *{animation:sdHop 1.2s both!important}';if(k==='tall')s.textContent='#splash .sdScene{height:28vh!important}';document.head.appendChild(s);});
   if(k==='mute')AudioNode.prototype.connect=(c=>function(...a){return this instanceof OscillatorNode?this:c.apply(this,a);})(AudioNode.prototype.connect);},SAB);
 const open=async(o,q)=>{const p=await (await b.newContext(o)).newPage();const errs=[];p.on('pageerror',e=>errs.push(e.message));if(SAB)await sab(p);await p.goto(URL+(q||''));await p.waitForSelector('#splash');p._e=errs;return p;};
 await Promise.all([
  ...[['desktop',1440,900],['ipad',820,1180],['ipad side',1180,820],['ipad mini',768,1024],['phone',390,844],['small phone',375,667],['phone side',844,390]].map(async([n,w,h])=>{
   const p=await open({viewport:{width:w,height:h},hasTouch:true});await p.waitForTimeout(3300);
   const r=await p.evaluate(()=>{const s=document.getElementById('splash'),R=e=>e.getBoundingClientRect(),inn=q=>q.left>=-2&&q.top>=-2&&q.right<=innerWidth+2&&q.bottom<=innerHeight+2;
     const d=[...document.querySelectorAll('.spDoor')].map(R),sl=[...document.querySelectorAll('.spSlime')].map(R),wm=R(document.querySelector('.splashWm'));
     const hit=(a,c)=>Math.min(a.right,c.right)-Math.max(a.left,c.left)>6&&Math.min(a.bottom,c.bottom)-Math.max(a.top,c.top)>a.height*.12;
     return {over:s.scrollHeight-s.clientHeight,d:d.length,dIn:d.every(inn),min:Math.round(Math.min(...d.map(q=>Math.min(q.width,q.height)))),sl:sl.length,slIn:sl.every(inn),wm:inn(wm),lap:sl.some(a=>d.some(c=>hit(a,c)))};});
   ok(r.over<=1&&r.dIn&&r.d===4,`[${n}] four doors, all on the screen, nothing to scroll (${r.over} px over)`);
   ok(r.sl===4&&r.slIn&&r.wm&&!r.lap,`[${n}] the name and the four slimes are on it too, clear of the doors${r.sl===4&&r.slIn&&r.wm&&!r.lap?'':' (slimes in '+r.slIn+', name in '+r.wm+', touching a door '+r.lap+')'}`);
   ok(r.min>=60,`[${n}] the smallest side of a door is ${r.min} px`);ok(!p._e.length,`[${n}] no page errors ${p._e[0]||''}`);await p.close();}),
  (async()=>{const p=await open({viewport:{width:1180,height:820},hasTouch:true});await p.waitForTimeout(3300);
   // what moves, and how, while a door performs
   const look=k=>p.evaluate(async k=>{const el=document.querySelector('[data-door="'+k+'"]');el.dispatchEvent(new PointerEvent('pointerenter',{pointerType:'mouse'}));await new Promise(r=>setTimeout(r,60));
     return document.getAnimations().filter(a=>a.effect.target&&el.contains(a.effect.target)&&a.playState==='running').map(a=>a.animationName||'').filter((n,i,l)=>n&&l.indexOf(n)===i).sort().join('+');},k);
   const seen=[];for(const k of ['learn','play','studio','tools'])seen.push(await look(k));const tick=await p.evaluate(()=>parseFloat(getComputedStyle(document.querySelector('[data-door=tools] .sdArm')).animationDuration));ok(tick<0.4,'the metronome on the tools door speeds up ('+tick+' s a swing)');
   ok(new Set(seen).size===4&&seen.every(Boolean),'each door has its own move: '+seen.join(' | '));
   await p.waitForTimeout(4600);const turn=await p.evaluate(()=>new Promise(r=>{const s=new Set(),t=setInterval(()=>document.querySelectorAll('.spDoor.go').forEach(e=>s.add(e.dataset.door)),80);setTimeout(()=>{clearInterval(t);r([...s]);},4400);}));
   ok(turn.length>=2,'left alone, the doors take turns ('+turn.join(', ')+')');await p.close();})(),
  (async()=>{const p=await open({viewport:{width:820,height:1180},hasTouch:true});await p.waitForTimeout(3300);
   const peak=ms=>p.evaluate(ms=>new Promise(r=>{if(!AC||AC.state!=='running')return r(0);const a=AC.createAnalyser();a.fftSize=2048;master.connect(a);const d=new Float32Array(2048);let m=0;const t=setInterval(()=>{a.getFloatTimeDomainData(d);for(const v of d)m=Math.max(m,Math.abs(v));},15);setTimeout(()=>{clearInterval(t);master.disconnect(a);r(m);},ms);}),ms);
   for(const k of ['hero','bass','drum','keys']){await p.tap('[data-sl="'+k+'"]');const v=await peak(700);
     if(k!=='drum')ok(v>0.01,'the '+k+' slime plays when it is tapped (peak '+v.toFixed(3)+')');else ok(await p.evaluate(()=>!!AC&&AC.state==='running'),'the drum slime is tappable and sound is on');await p.waitForTimeout(k==='hero'?1800:500);}
   ok(await p.evaluate(()=>!!document.querySelector('#splash:not(.gone)')),'tapping the slimes stays on the front door');await p.close();})(),
  ...[['learn','learn'],['play','play'],['studio','studio']].flatMap(([k,m])=>[0,1].map(async key=>{const p=await open({viewport:{width:820,height:1180},hasTouch:true});await p.waitForTimeout(700);
   if(key){await p.focus('[data-door="'+k+'"]');await p.keyboard.press('Enter');}else await p.tap('[data-door="'+k+'"]');await p.waitForTimeout(1400);
   ok(await p.evaluate(m=>S.mode===m&&!document.getElementById('splash'),m),(key?'enter':'a tap')+' on '+k+' opens it, even while the intro is still going');await p.close();})),
  (async()=>{const p=await open({viewport:{width:820,height:1180},reducedMotion:'reduce'});await p.waitForTimeout(900);
   const n=await p.evaluate(()=>document.getAnimations().filter(a=>a.playState==='running'&&a.effect.target&&a.effect.target.closest('#splash')).length);ok(n===0,'reduced motion: nothing on the front door moves ('+n+')');
   ok(await p.evaluate(()=>getComputedStyle(document.querySelector('.splashWm span')).opacity==='1'),'and the name is simply there');await p.close();})()]);
 { // the intro: once somebody is on the stage they stay on it (2026-12-22: letters and slimes blinked out at 1.2-2.5 s)
  const p=await (await b.newContext({viewport:{width:820,height:1180}})).newPage();
  await p.addInitScript(()=>{window.__gone=[];const was=new Map();const f=()=>{const s=document.getElementById('splash');if(s)s.querySelectorAll('.spSlime,.splashWm span').forEach((e,i)=>{const o=+getComputedStyle(e).opacity,r=e.getBoundingClientRect(),on=o>.9&&r.right>0&&r.bottom>0&&r.top<innerHeight&&r.left<innerWidth;if(on)was.set(e,1);else if(was.get(e)&&s.classList.contains('intro')&&!s.classList.contains('gone')){window.__gone.push(i+'@'+Math.round(performance.now()));was.delete(e);}});requestAnimationFrame(f);};requestAnimationFrame(f);});
  await p.goto('http://127.0.0.1:8765/index.html');await p.waitForSelector('#splash');await p.waitForTimeout(3600);
  const g=await p.evaluate(()=>window.__gone);ok(g.length===0,'in the intro nobody comes in twice ('+(g.slice(0,5).join(' ')||'none')+')');await p.close();}
await b.close();console.log(fail?'\n'+fail+' FAILURE(S)':'\nthe front door works');process.exit(fail?1:0);})();
