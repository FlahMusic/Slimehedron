// ============================================================================================
//  THE DRAWN TANK IN THE PLUGIN'S WINDOW (ADR 0023, vst/slimehedron-plugin/ui/draw.js), served as the plugin serves it.
//    1. the line the window sends is the line the engine's own test reads (_dev/drawn-golden.js), number for number
//    2. draw with the mouse, press play it: one drawing goes to the engine, then it is switched on; undo, clear and Escape work
//    3. the tank shows it: the drum in 3D and flat, the slime inside, a tap lands where it was clicked, the skin shakes
//    4. a shape picked by hand takes it out of the tank; the die takes it out and "go back" brings it back
//    5. the paper and the button are whole and on the screen at both window sizes, in vibes and in advanced
//  Needs cargo (vst/) and Playwright. From the project root: node _dev/dev-vstdraw.js
// ============================================================================================
const {launch}=require('./browser');
const fs=require('fs'),path=require('path'),http=require('http'),os=require('os'),{execFileSync}=require('child_process');
const FAIL=[];const ok=(c,m)=>{console.log((c?'  PASS  ':'  FAIL  ')+m);if(!c)FAIL.push(m);};
const ROOT=path.resolve(__dirname,'..'),VST=path.join(ROOT,'vst'),PLUG=path.join(VST,'slimehedron-plugin'),UI=process.env.VSTDRAW_UI||path.join(PLUG,'ui');
const gold=fs.readFileSync(path.join(VST,'slimehedron-core/src/tank/drawn_golden.txt'),'utf8').split('\n\n')[0].split('\n')[1];
const dump=fs.mkdtempSync(path.join(os.tmpdir(),'vstdraw-'));fs.writeFileSync(path.join(dump,'cat.txt'),gold);
execFileSync('cargo',['run','--release','-q','-p','slimehedron-plugin','--example','dump_ui','--',dump],{cwd:VST,stdio:['ignore','ignore','inherit'],env:Object.assign({},process.env,{DUMP_DRAW:path.join(dump,'cat.txt'),DUMP_SECS:'40'})});
const FILES={};for(const m of fs.readFileSync(path.join(PLUG,'src','gui.rs'),'utf8').matchAll(/\("(\/[^"]+)", "([^"]+)", include_bytes!\("([^"]+)"\)\)/g))FILES[m[1]]=[m[2],path.resolve(PLUG,'src',m[3])];
FILES['/draw.js'][1]=path.join(UI,'draw.js');FILES['/draw']=['text/plain',path.join(dump,'cat.txt')];
const srv=http.createServer((q,r)=>{const u=q.url.split('?')[0],f=u==='/'?['text/html',path.join(UI,'index.html')]:FILES[u]||['application/json',path.join(dump,u.slice(1)+'.json')];
  if(!fs.existsSync(f[1])){r.writeHead(404);return r.end();}r.writeHead(200,{'Content-Type':f[0]});r.end(fs.readFileSync(f[1]));});
(async()=>{await new Promise(res=>srv.listen(0,'127.0.0.1',res));const URL='http://127.0.0.1:'+srv.address().port+'/',b=await launch();
 await Promise.all([[1440,900],[960,620]].map(async([w,h])=>{const at=`${w}x${h}`,p=await (await b.newContext({viewport:{width:w,height:h}})).newPage(),errs=[];p.on('pageerror',e=>errs.push(e.message));
  await p.addInitScript(()=>{window.__sent=[];window.ipc={postMessage(m){window.__sent.push(m);}};});await p.goto(URL);await p.waitForFunction(()=>ST&&drawnOn()&&DR.D,null,{timeout:20000});await p.waitForTimeout(500);
  const whole=sel=>p.evaluate(sel=>[...document.querySelectorAll(sel)].filter(e=>e.checkVisibility()).filter(e=>{const r=e.getBoundingClientRect();return r.right>innerWidth+1||r.bottom>innerHeight+1||r.left<0||r.top<0||e.scrollWidth>e.clientWidth+1;}).map(e=>e.id||e.textContent.trim()||e.tagName),sel);
  const inPic=()=>p.evaluate(()=>{const s=FR.drops.filter(d=>!DOODLE.inside((d[0]-360)/300,(d[1]-360)/300,DR.poly)).length;return {walls:FR.walls.length,poly:DR.poly.length,lines:DR.lines.length,drops:FR.drops.length,out:s,btn:impBtn.checkVisibility()&&impBtn.textContent};});
  let bad=await whole('#vibes button,#drawBtn');ok(!bad.length,`5. ${at}: the draw button is whole on vibes`+(bad.length?' ('+bad.join('|')+')':''));
  const s=await inPic();ok(s.walls===s.poly&&s.lines===1&&s.drops>40&&s.out<=s.drops*0.06&&s.btn==='flat',`3. ${at}: the drawing is the tank, its slime inside it `+JSON.stringify(s));
  await p.screenshot({path:path.join(os.tmpdir(),`vstdraw-3d-${w}.png`)});
  // a tap: the sent point, drawn where it was clicked
  const box=await p.locator('#tank').boundingBox(),tap=async()=>{await p.evaluate(()=>{__sent=[];});await p.mouse.click(box.x+box.width*0.47,box.y+box.height*0.56);return p.evaluate(([x,y])=>{const m=__sent.find(q=>/^tap /.test(q));if(!m)return 99;const v=m.split(' ').map(Number),r=cv.getBoundingClientRect(),d=devicePixelRatio,q=drumPx(v[1],v[2],0);return Math.hypot(q[0]/d+r.left-x,q[1]/d+r.top-y);},[box.x+box.width*0.47,box.y+box.height*0.56]);};
  const t3=await tap();await p.click('#impBtn');await p.waitForTimeout(150);const t2=await tap();ok(t3<4&&t2<2,`3. ${at}: a tap lands where it was clicked (3D ${t3.toFixed(1)} px off, flat ${t2.toFixed(1)})`);
  await p.screenshot({path:path.join(os.tmpdir(),`vstdraw-2d-${w}.png`)});await p.click('#impBtn');
  if(w===1440){
   ok(await p.evaluate(g=>{const ink=g.split('/')[4],G=DOODLE.outline(linesOf(ink).map(s=>s.p));return lineFor(G,DOODLE.solve(G.poly),ink)===g;},gold),'1. the line the window sends is the one the engine is tested with');
   const sh=await p.evaluate(async()=>{DR.q.fill(0);DR.v.fill(0);await nextFrame();await nextFrame();const still=DR.shake;drumHit(300,330,0.8);await new Promise(r=>setTimeout(r,120));let m=0;for(const v of DR.H)m=Math.max(m,Math.abs(v));return {still,m};});
   ok(!sh.still&&sh.m>0.05,'3. the skin shakes when it is hit, and only then ('+sh.m.toFixed(2)+')');
   const hand=await p.evaluate(()=>{__sent=[];setP(10,5);const a=__sent.includes('p 84 0');ST.p[84]=1;__sent=[];const die=document.querySelector('#moods [data-mood=surprise]');for(let i=0;i<3;i++)die.click();const off=ST.p[84]===0&&ST.p[80]>0;document.getElementById('offer').click();document.querySelector('#moods [data-mood=sunny]').click();return {a,off,back:ST.p[84]===1&&ST.p[80]===0};});
   ok(hand.a&&hand.off&&hand.back,'4. a shape by hand or the die takes it out; a mood after the die brings it back '+JSON.stringify(hand));
   const own=await p.evaluate(()=>{ST.p[84]=1;ST.p[85]=1;paintTop();const t=document.getElementById('keyText').textContent;document.querySelector('#moods [data-mood=spooky]').click();const o={t,own:ST.p[85],on:ST.p[84]};
     /* a project with no drawing: the die's memory of one must not switch one on */const ink=DR.ink,die=document.querySelector('#moods [data-mood=surprise]');for(let i=0;i<3;i++)die.click();DR.ink='';document.querySelector('#moods [data-mood=sunny]').click();o.ghost=ST.p[84];DR.ink=ink;ST.p[84]=1;ST.p[80]=0;return o;});
   ok(/your drawing/.test(own.t)&&own.own===0&&own.on===1&&own.ghost===0,"4. a mood's scale takes over from the drawing's own notes, and no drawing means nothing to bring back "+JSON.stringify(own));
   const gb=await p.evaluate(()=>{ST.p[84]=1;ST.p[80]=0;const die=document.querySelector('#moods [data-mood=surprise]');document.querySelector('#moods [data-mood=party]').click();const was=ST.p[84];die.click();die.click();die.click();const a=ST.p[84];return {was,a};});
   ok(gb.was===1&&gb.a===0,'4. a mood keeps the drawing '+JSON.stringify(gb));}
  // the paper
  await p.click('#drawBtn');await p.waitForTimeout(150);
  bad=await whole('#paper *');ok(!bad.length,`5. ${at}: the paper fits`+(bad.length?' ('+bad.join('|')+')':''));
  ok(await p.evaluate(()=>document.querySelector('.pSheet p').hidden&&!document.querySelector('.pPlay').disabled),`2. ${at}: the paper opens on the drawing in the tank`);
  await p.click('.pNew');ok(await p.evaluate(()=>{const b=document.querySelector('.pPlay');return b.textContent===(ST.p[84]>=.5?'back to shapes':'play it');}),`2. ${at}: an empty paper offers the shapes back`);
  const c=await p.locator('#paper canvas').boundingBox(),star=Array.from({length:11},(_,i)=>{const a=-Math.PI/2+i*Math.PI/5,r=i%2?0.17:0.4;return [c.x+c.width*(0.5+r*Math.cos(a)),c.y+c.height*(0.5+r*Math.sin(a))];});
  await p.mouse.move(...star[0]);await p.mouse.down();for(const q of star.slice(1))await p.mouse.move(q[0],q[1],{steps:5});await p.mouse.up();
  await p.mouse.move(c.x+c.width*.9,c.y+c.height*.9);await p.mouse.down();await p.mouse.move(c.x+c.width*.95,c.y+c.height*.95,{steps:3});await p.mouse.up();await p.click('.pUndo');
  await p.screenshot({path:path.join(os.tmpdir(),`vstdraw-paper-${w}.png`)});
  await p.evaluate(()=>{__sent=[];});await p.click('.pPlay');await p.waitForFunction(()=>__sent.some(q=>/^strum/.test(q)),null,{timeout:15000});
  const o=await p.evaluate(()=>({i:__sent.findIndex(q=>/^draw /.test(q)),n:__sent.filter(q=>/^draw /.test(q)).length,on:__sent.indexOf('p 84 1'),line:(__sent.find(q=>/^draw /.test(q))||'').slice(5),shut:document.getElementById('paper').hidden&&!document.getElementById('app').inert}));
  const part=o.line.split('/');ok(o.n===1&&o.i>=0&&o.on>o.i&&o.shut&&part.length===5&&part[4].split(';').length===1&&part[0].split(',').length>=16&&part[2].split(';').length===part[0].split(',').length/2&&!/[^0-9,;.\/-]/.test(o.line),`2. ${at}: play it sends one drawing (${part[0].split(',').length/2} walls), then switches it on`);
  await p.click('#drawBtn');await p.keyboard.press('Escape');ok(await p.evaluate(()=>document.getElementById('paper').hidden),`2. ${at}: Escape closes the paper`);
  await p.click('#uiSeg [data-ui=all]');await p.evaluate(()=>[...document.querySelectorAll('#tabs button')].find(q=>q.textContent==='tank').click());bad=await whole('#drawBtn');
  ok(!bad.length&&await p.locator('#drawBtn').isVisible()&&await p.locator('#drawBtn').count()===1,`5. ${at}: advanced has the same button on the tank tab`);
  ok(!errs.length,`${at}: no page errors`+(errs.length?' ('+errs[0]+')':''));}));
 await b.close();srv.close();fs.rmSync(dump,{recursive:true,force:true});console.log(FAIL.length?`\n${FAIL.length} FAILED`:'\nALL PASS');process.exit(FAIL.length?1:0);
})().catch(e=>{console.error(e);process.exit(2);});
