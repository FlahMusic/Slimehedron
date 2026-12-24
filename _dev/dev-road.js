// ONE ROAD, MANY TRADITIONS (ADR 0018, _docs/specs/2026-12-24-one-road-learn): the new lessons and the scale sheet, as a child meets them.
//   1. every new lesson ends when answered right, and a wrong answer wins nothing (names, pattern, uneven, syll, between, rast, gongs)
//   2. the big one: a tap on it counts, a tap off it and a second tap on the same one do not; the rounds change length
//   3. the pitches asked of the synth: the quarter tone, rast's mi, slendro and pelog, within 2 cents
//   4. the names switch: do / Sa / 1 on the bars, kept over a reload
//   5. the scale sheet in play and studio, vibes and advanced: every scale, a tap sets and pins it, 44 px, on the screen, five sizes;
//      a scale between the keys is still there after going from studio to play
//   6. any scale: all 31, a 44 px button for every note
//   7. a landscape phone shows every bar of every ladder
// Sabotage: SAB=anyright (1)  SAB=offbeat (2)  SAB=nomicro (3)  SAB=noname (4)  SAB=playstrip (5)  SAB=smalltiles (6)  SAB=stack (7)
const {launch}=require('./browser.js');const SAB=process.env.SAB||'',U='http://127.0.0.1:8765/index.html';
let fail=0;const ok=(c,m)=>{console.log((c?'  PASS  ':'  FAIL  ')+m);if(!c)fail++;};
const CUT={anyright:['learn2.js',"score('pattern',ok);","score('pattern',ok);if(!ok){right++;document.querySelectorAll('.lgDots i').forEach((x,i)=>x.classList.toggle('got',i<right));}"],
  offbeat:['learn2.js','ok=Math.abs(near.at-now)<=CY_P*.36','ok=true'],nomicro:['learn2.js',"m=v==='mid'?350:400","m=v==='mid'?300:400"],
  noname:['learn2.js',"function setNames(n){","function setNames(n){return;"],playstrip:['index.html',"SCALE_GROUPS.map(([g,ks])=>'<h4>'","SCALE_GROUPS.slice(0,S.mode==='play'?2:9).map(([g,ks])=>'<h4>'"],
  smalltiles:['index.html','.lgTiles .lgRung{flex:1 1 58px','.lgTiles .lgRung{flex:0 0 30px'],stack:['index.html','.lgLadder:not(.lgTiles){flex-direction:row;','.lgLadder:not(.lgTiles){']}[SAB];
if(SAB&&!CUT)throw new Error('no such sabotage: '+SAB);
(async()=>{const b=await launch();
 const page=async(w,h,url,ls={})=>{const c=await b.newContext({viewport:{width:w,height:h},hasTouch:true});
  if(CUT)await c.route(u=>u.pathname.endsWith(CUT[0]),async r=>{if(!/document|script/.test(r.request().resourceType()))return r.continue();   /* (the page also asks itself for its own size) */
   const q=await r.fetch(),s=await q.text();if(!s.includes(CUT[1]))throw new Error('sabotage no longer matches');await r.fulfill({response:q,body:s.replace(CUT[1],CUT[2])});});
  await c.addInitScript(o=>{if(sessionStorage.x)return;sessionStorage.x=1;localStorage.setItem('slimehedron-tapped','1');for(const k in o)localStorage.setItem(k,o[k]);},ls);
  const p=await c.newPage();p._e=[];p.on('pageerror',e=>p._e.push(e.message));await p.goto(U+url);await p.waitForTimeout(1800);p.done=()=>c.close();return p;};
 const tapEl=(p,s)=>p.evaluate(s=>{const e=document.querySelector(s);if(e)e.dispatchEvent(new PointerEvent('pointerdown',{bubbles:true,cancelable:true}));return !!e;},s);
 const got=p=>p.evaluate(()=>document.querySelectorAll('.lgDots .got').length);
 const jobs=[];
 for(const id of ['names','pattern','uneven','syll','between','rast','gongs'])jobs.push(async()=>{const p=await page(820,1180,'?m=learn&l='+id);
   await p.evaluate(()=>{window.__f=[];const o=playSynth;playSynth=function(f,...a){__f.push(f);return o.call(this,f,...a);};});
   const read=()=>p.evaluate(()=>{const ch=!!document.querySelector('[data-ch]');const listen=document.querySelector('.lgListen.go');
     return {fin:!document.querySelector('.lgStage')||!!document.querySelector('.lgDone,.lgFinish'),listen:!!listen,ready:!!document.querySelector('.lgReady'),want:ch?window._labExpect:window._labHintDeg,ch,show:(document.querySelector('.show')||{dataset:{}}).dataset};});
   let wrong=0,wins=0,done=false,f0=null,want0=null;
   for(let i=0;i<150&&!done;i++){const s=await read();
     done=await p.evaluate(id=>{const q=JSON.parse(localStorage.getItem('slimehedron-learn2')||'{}')[id];return !!(q&&(q.done||q.at)&&!document.querySelector('.lgListen,.lgReady'));},id);if(done)break;
     if(s.ready){await tapEl(p,'.lgReady');await p.waitForTimeout(500);continue;}
     if(s.listen){await p.evaluate(()=>{__f.length=0;document.querySelector('.lgListen').click();});await p.waitForTimeout(300);continue;}
     const sh=s.show.ch||s.show.deg;const w=sh||s.want;if(w==null){await p.waitForTimeout(200);continue;}
     const at=s.ch?'data-ch':'data-deg';
     if(!wrong&&!sh){const n=await got(p);await p.evaluate(([at,w])=>{const e=[...document.querySelectorAll('['+at+']')].find(x=>x.getAttribute(at)!==String(w));e.dispatchEvent(new PointerEvent('pointerdown',{bubbles:true,cancelable:true}));},[at,w]);wrong=1;await p.waitForTimeout(900);wins=(await got(p))-n;continue;}
     await tapEl(p,'['+at+'="'+w+'"]');await p.waitForTimeout(260);}
   ok(wrong&&wins===0,'1. '+id+': a wrong answer wins nothing');ok(done,'1. '+id+': right answers finish it');ok(!p._e.length,'1. '+id+': no page errors '+(p._e[0]||''));await p.done();});
 jobs.push(async()=>{const p=await page(390,844,'?m=learn&l=cycle');
   const r=await p.evaluate(async()=>{const W=ms=>new Promise(r=>setTimeout(r,ms)),G=()=>document.querySelectorAll('.lgDots .got').length,beads=new Set();
     const next=async()=>{for(;;){const c=(_labCycle||[]).find((t,i)=>i>0&&t>AC.currentTime+.05);if(c)return c;await W(20);}},till=async t=>{while(AC.currentTime<t)await W(4);};
     const out={};let t=await next();await till(t+.02);_lab_tap();await W(30);out.on=G();_lab_tap();await W(30);out.twice=G();
     t=await next();await till(t+.9);_lab_tap();await W(30);out.off=G();
     for(let i=0;i<9&&_labCycle;i++){t=await next();beads.add(document.querySelectorAll('.cyBead').length);await till(t+.02);if(!_lab_tap)break;_lab_tap();await W(120);if(G()>=5)break;}
     out.end=G();out.beads=[...beads];return out;});
   ok(r.on===1,'2. a tap on the big one counts');ok(r.twice===1,'2. the same one twice does not');ok(r.off===1,'2. a tap between does not ('+r.off+')');
   ok(r.end===5&&r.beads.length>=2,'2. five of them end it, over rounds of '+r.beads+' beats');await p.waitForTimeout(1500);ok(!p._e.length,'2. no page errors '+(p._e[0]||''));await p.done();});
 const pitch=(id,want)=>jobs.push(async()=>{const p=await page(820,1180,'?m=learn&l='+id);await tapEl(p,'.lgReady');await p.waitForTimeout(700);
   const r=await p.evaluate(async()=>{const seen={},o=playSynth;let f=[];playSynth=function(x,...a){f.push(1200*Math.log2(x/freqFromCents(0)));return o.call(this,x,...a);};
     for(let i=0;i<14;i++){const k=String(document.querySelector('[data-ch]')?_labExpect:window._labHintDeg);if(!seen[k]){f=[];const l=document.querySelector('.lgListen');if(l)l.click();await new Promise(r=>setTimeout(r,2500));seen[k]=f.map(x=>Math.round(x*10)/10);}
       const w=document.querySelector('[data-ch="'+k+'"],[data-deg="'+k+'"]');if(!w){await new Promise(r=>setTimeout(r,500));continue;}w.dispatchEvent(new PointerEvent('pointerdown',{bubbles:true,cancelable:true}));await new Promise(r=>setTimeout(r,1300));if(Object.keys(seen).length>1&&i>5)break;}
     return seen;});
   for(const k in want){const g=(r[k]||[]),okk=g.length&&want[k].every(c=>g.some(x=>Math.abs(x-c)<2));ok(okk,'3. '+id+' "'+k+'": '+want[k].join(' ')+' cents'+(okk?'':' (got '+g.join(' ')+')'));}
   await p.done();});
 pitch('between',{mid:[0,200,350],onkey:[0,200,400]});pitch('gongs',{slendro:[0,240,480,720,960,1200],pelog:[0,120,270,670,785,1200]});
 jobs.push(async()=>{const p=await page(820,1180,'?m=learn'),N={};const names=()=>p.evaluate(()=>{LEARN2._noteName&&0;return [0,200,350,400,700].map(LEARN2._noteName);});
   const pr=await p.evaluate(()=>[...document.querySelectorAll('.lmNames')].map(b=>{const r=b.getBoundingClientRect();return b.scrollWidth>b.clientWidth+1?0:Math.min(r.width,r.height);}));
   for(const n of ['sa','num','do']){await p.click('.lmNames');N[n]=(await names()).join(' ');}
   ok(N.do==='do re mi\u2193 mi so'&&N.sa==='Sa Re Ga\u2193 Ga Pa'&&N.num==='1 2 3\u2193 3 5','4. do, Sa, 1: '+JSON.stringify(N));ok(pr.length===1&&pr[0]>=44,'4. one button, 44 px, its words fit');
   await p.click('.lmNames');await p.goto(U+'?m=learn&l=pattern');await p.waitForTimeout(1500);const l=await p.evaluate(()=>[...document.querySelectorAll('.rgName')].map(e=>e.textContent).join(' '));
   ok(/^Sa Re Ga Pa Dha Sa$/.test(l),'4. kept, and on the bars: '+l);await p.done();});
 for(const [w,h] of [[360,640],[390,844],[844,390],[820,1180],[1440,900]])for(const m of ['play','studio'])for(const ui of ['vibes','all'])jobs.push(async()=>{const T='5. '+m+' '+(ui==='all'?'advanced':'vibes')+' '+w+'x'+h+': ',p=await page(w,h,'?m='+m,{'slimehedron-ui':ui});
   const cb=await p.locator('#hdrChord').boundingBox();if(!cb){ok(false,T+'the chip is on the screen');await p.done();return;}
   await p.mouse.click(cb.x+cb.width/2,cb.y+cb.height/2);await p.waitForTimeout(250);
   const r=await p.evaluate(async()=>{const sh=document.getElementById('scaleSheet'),R=e=>e.getBoundingClientRect(),q=R(sh),B=[...sh.querySelectorAll('button')].filter(e=>e.checkVisibility()),have=[...sh.querySelectorAll('[data-s]')].map(e=>e.dataset.s);
     const e=sh.querySelector('[data-s=maqamRast]');let hit=false;if(e){e.scrollIntoView({block:'center'});const c=R(e),t=document.elementFromPoint(c.left+c.width/2,c.top+c.height/2);hit=!!t&&t.closest('[data-s]')===e;e.click();}
     await new Promise(r=>setTimeout(r,200));
     return {open:!sh.hidden,miss:Object.keys(SCALES).filter(k=>!have.includes(k)),small:B.filter(x=>Math.min(R(x).width,R(x).height)<44).length,off:q.left<-1||q.top<0||q.right>innerWidth+1||q.bottom>innerHeight+1,
       cut:B.filter(x=>x.scrollWidth>x.clientWidth+2).length,hit,s:S.scale,pin:_keyPinned,walls:edges.some(x=>Math.abs((((x.cents-Math.min(...edges.map(q=>q.cents)))%1200)+1200)%1200-350)<1)};});
   const bad=[];if(!r.open)bad.push('did not open');if(r.miss.length)bad.push('missing '+r.miss);if(r.small)bad.push(r.small+' under 44 px');if(r.off)bad.push('off the screen');if(r.cut)bad.push(r.cut+' words cut');if(!r.hit)bad.push('rast cannot be tapped');if(r.s!=='maqamRast'||!r.pin)bad.push('rast not set and pinned');if(!r.walls)bad.push('no wall at 350 cents');
   if(m==='studio'&&w===820){await p.evaluate(()=>applyMode('play'));await p.waitForTimeout(300);if(await p.evaluate(()=>S.scale)!=='maqamRast')bad.push('lost going to play');}
   if(p._e.length)bad.push(p._e[0]);ok(!bad.length,T+(bad.join(', ')||'every scale, set and pinned'));await p.done();});
 for(const [w,h] of [[390,844],[844,390],[820,1180]])jobs.push(async()=>{const p=await page(w,h,'?m=learn&l=anyjam');
   const r=await p.evaluate(async()=>{const s=document.getElementById('lgScale'),bad=[],ks=[...s.options].map(o=>o.value);for(const k of ks){const e=document.getElementById('lgScale');e.value=k;e.dispatchEvent(new Event('change',{bubbles:true}));await new Promise(r=>setTimeout(r,60));
       const g=[...document.querySelectorAll('.lgRung')];if(g.length!==SCALES[k].c.length+1)bad.push(k+' '+g.length+' bars');const m=Math.min(...g.map(x=>Math.min(x.getBoundingClientRect().width,x.getBoundingClientRect().height)));if(m<43.5)bad.push(k+' '+Math.round(m)+'px');}
     return {n:ks.length,bad,want:Object.keys(SCALES).length};});ok(r.n===r.want&&!r.bad.length,'6. any scale '+w+'x'+h+': '+r.n+' scales, a finger-wide button for every note'+(r.bad.length?': '+r.bad.slice(0,5).join(', '):''));await p.done();});
 jobs.push(async()=>{const bad=[];for(const id of ['names','pattern','rast','majorscale','minorscale','notes','echo','jam']){const p=await page(844,390,'?m=learn&l='+id);await tapEl(p,'.lgReady');await p.waitForTimeout(600);
     const o=await p.evaluate(()=>{const l=document.querySelector('.lgLadder').getBoundingClientRect(),h=document.querySelector('.lgHint');const f=h?h.getBoundingClientRect().top+4:innerHeight;return [...document.querySelectorAll('.lgRung')].filter(e=>{const r=e.getBoundingClientRect();return r.top<l.top-2||r.bottom>f+2||r.left<0||r.right>innerWidth;}).length;});if(o)bad.push(id+' '+o);await p.done();}
   ok(!bad.length,'7. a landscape phone shows every bar'+(bad.length?': hidden in '+bad.join(', '):''));});
 await Promise.all([0,1,2,3,4].map(async()=>{while(jobs.length){try{await jobs.shift()();}catch(e){ok(false,'threw: '+e.message.split('\n')[0]);}}}));
 await b.close();console.log(fail?'\n'+fail+' FAILURE(S)':'\none road clean');process.exit(fail?1:0);})();
