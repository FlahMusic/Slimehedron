// HOW A LESSON TEACHES (2026-12-22, _docs/research/child-learning.md): a miss shows and plays the right answer and waits for it to
// be tapped; the tap is not scored; every answer button has a picture; the instruction is always in the same place; big targets.
//   SAB=noteach  a miss goes straight on, as it used to       SAB=scored  the tap on the shown answer counts as a win      SAB=nopic
process.env.SLIME_LISTEN='wait';   // this suite presses listen itself
const {launch}=require('./browser.js');let fail=0;const ok=(c,m)=>{console.log((c?'  PASS  ':'  FAIL  ')+m);if(!c)fail++;};const SAB=process.env.SAB||'';
const URL='http://127.0.0.1:8765/index.html';
(async()=>{const b=await launch();const S1=[['ipad',820,1180],['phone',390,844],['ipad side',1180,820]];
 const ctxs=await Promise.all(S1.map(([,w,h])=>b.newContext({viewport:{width:w,height:h},hasTouch:true})));
 if(SAB)for(const c of ctxs)await c.route('**/learn2.js*',async r=>{const q=await r.fetch();let s=await q.text();
   if(SAB==='noteach')s=s.replace("if(!st||!els.length){","if(1){");if(SAB==='scored')s=s.replace("hostSays(true);done(700);","hostSays(true);document.querySelector('.lgDots i:not(.got)').classList.add('got');done(700);");if(SAB==='nopic')s=s.replace("(OPT_PIC[o.v]||'')","''");
   await r.fulfill({response:q,body:s});});
 const open=async(i,id)=>{const p=await ctxs[i].newPage();p._e=[];p.on('pageerror',e=>p._e.push(e.message));await p.goto(URL+'?m=learn&l='+id);await p.waitForSelector('.lgStage');await p.waitForTimeout(900);
   await p.evaluate(()=>{window.__n=0;const o=playSynth;playSynth=function(...a){window.__n++;return o.apply(this,a);};});return p;};
 const jobs=[];
 for(const [i,[n]] of S1.entries())for(const id of ['notes','tempo','chords'])jobs.push(async()=>{const p=await open(i,id),T='['+n+' '+id+'] ';
   await p.tap('.lgReady');await p.waitForTimeout(800);await p.evaluate(()=>document.querySelector('.lgListen').click());await p.waitForTimeout(250);
   const st=()=>p.evaluate(()=>({say:document.querySelector('.lgSay').textContent,want:window._labExpect!=null&&document.querySelector('[data-ch]')?String(window._labExpect):String(window._labHintDeg),
     show:[...document.querySelectorAll('.show')].map(e=>e.dataset.ch||e.dataset.deg).join(),got:document.querySelectorAll('.lgDots .got').length,wait:!!document.querySelector('.lgListen.go'),n:window.__n}));
   const tap=(w,good)=>p.evaluate(([w,good])=>{const e=[...document.querySelectorAll('.lgRung,[data-ch]')].find(x=>((x.dataset.ch||x.dataset.deg)===w)===good);e.dispatchEvent(new PointerEvent('pointerdown',{bubbles:true,cancelable:true}));},[w,good]);
   const a=await st();await tap(a.want,false);await p.waitForTimeout(500);const n0=(await st()).n;await p.waitForTimeout(600);const m=await st();
   ok(m.show===a.want,T+'a miss lights the right answer ('+(m.show||'nothing')+', it was '+a.want+')');ok(m.n>n0,T+'and plays it again');
   await tap(a.want,false);await p.waitForTimeout(900);const w=await st();ok(w.show===a.want&&!w.wait,T+'it waits: another wrong tap does not move on');
   await tap(a.want,true);await p.waitForTimeout(1100);const g=await st();ok(!g.show&&g.wait,T+'tapping the lit one goes on to a new question');ok(g.got===0,T+'and it is not scored as a win');
   ok(!p._e.length,T+'no page errors '+(p._e[0]||''));await p.close();});
 jobs.push(async()=>{const p=await open(0,'high');await p.tap('.lgReady');await p.waitForTimeout(800);await p.evaluate(()=>document.querySelector('.lgListen').click());await p.waitForTimeout(250);
   await p.evaluate(()=>[...document.querySelectorAll('.lgRung')].find(r=>+r.dataset.deg!==window._labHintDeg).dispatchEvent(new PointerEvent('pointerdown',{bubbles:true})));await p.waitForTimeout(7600);
   ok(await p.evaluate(()=>!document.querySelector('.show')&&!!document.querySelector('.lgListen.go')),'a child who does nothing is not stuck: it goes on by itself');await p.close();});
 const ys={};
 for(const [i,[n]] of S1.entries())for(const id of ['pulse','make','sayplay','howlong','countbar','tempo','dynamic','rjam','high','steps','brightdark','chords','staff','melody','compose','majorscale','minorshapes','modes','echo'])jobs.push(async()=>{const p=await open(i,id);
   const r=await p.evaluate(()=>{const R=e=>e.getBoundingClientRect(),say=document.querySelector('.lgHost .lgSay'),B=[...document.querySelectorAll('.lgStage button,.lgPad')].filter(e=>e.checkVisibility()),mute=document.getElementById('volMute'),back=document.querySelector('.lgBack');
     const lap=(a,c)=>Math.min(a.right,c.right)-Math.max(a.left,c.left)>2&&Math.min(a.bottom,c.bottom)-Math.max(a.top,c.top)>2;
     const cut=[...document.querySelectorAll('.lgStage button,.lgSay,h3,.lgFeed')].filter(e=>e.checkVisibility()&&e.scrollWidth>e.clientWidth+2&&getComputedStyle(e).overflow!=='visible').length;
     return {y:say?Math.round(R(say).top-R(document.querySelector('.lgTop')).bottom):-1,out:B.filter(e=>{const q=R(e);return q.left<-1||q.right>innerWidth+1||q.bottom>innerHeight+1||q.top<-1;}).length,
       small:B.filter(e=>{const q=R(e);return Math.min(q.width,q.height)<44;}).length,lap:!!mute&&lap(R(mute),R(back)),cut,
       pic:[...document.querySelectorAll('[data-ch]')].every(e=>e.querySelector('img')),ans:Math.round(Math.min(...[...document.querySelectorAll('[data-ch],.lgRung,.lgPad,.mkPad')].map(e=>Math.min(R(e).width,R(e).height))))};});
   const bad=[];if(r.y<0||r.y>70)bad.push('the instruction is '+r.y+' px under the title');if(r.out)bad.push(r.out+' buttons off the screen');if(r.small)bad.push(r.small+' under 44 px');if(r.lap)bad.push('the mute covers "lessons"');if(r.cut)bad.push(r.cut+' texts cut');if(!r.pic)bad.push('an answer with no picture');if(p._e.length)bad.push(p._e[0]);
   if(n==='ipad'&&isFinite(r.ans)&&r.ans<70)bad.push('an answer only '+r.ans+' px');
   (ys[n]=ys[n]||[]).push(bad.length?id+': '+bad.join(', '):'');await p.close();});
 await Promise.all([0,1,2,3,4,5].map(async()=>{while(jobs.length)await jobs.shift()();}));
 for(const n in ys){const bad=ys[n].filter(Boolean);ok(!bad.length,`[${n}] ${ys[n].length} lessons: the instruction under the title, every button on the screen, 44 px or more, pictures on the answers${bad.length?'\n        '+bad.join('\n        '):''}`);}
 await b.close();console.log(fail?'\n'+fail+' FAILURE(S)':'\na miss teaches');process.exit(fail?1:0);})();
