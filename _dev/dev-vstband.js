// ============================================================================================
//  THE BAND, THE MIDI AND THE SLIME IN THE PLUGIN'S WINDOW (ADR 0024), served as the plugin serves it, at 1440x900 and 960x620.
//    1. a tap on a band slime hushes its part and nothing else, and wakes it (also when advanced had switched the part off)
//    2. a drag on it asks for that part's MIDI once, and does not hush it; the DAW tab drags the whole band
//    3. nothing in the way: the slimes stand clear of every wall the tank can have, whole, on the screen
//    4. the keyboard: a key sounds while it is held, a slide goes from key to key, letting go (or losing the window) ends it;
//       a dot on the scale's keys and no other; the band's notes light their keys
//    5. one hint at a time, each gone for good once done; stopped and silent it says what starts it
//    6. the slime is drawn by the graphics card where there is one, in the tank, and by the page where there is none
//    7. the DAW tab: the outputs switch sends 86, one line of help for the way picked, every label whole, the top bar on the screen
//  Needs cargo (vst/) and Playwright. From the project root: node _dev/dev-vstband.js   (VSTBAND_PAGE: a sabotaged copy)
// ============================================================================================
const {launch}=require('./browser');
const fs=require('fs'),path=require('path'),http=require('http'),os=require('os'),{execFileSync}=require('child_process');
const FAIL=[];const ok=(c,m)=>{console.log((c?'  PASS  ':'  FAIL  ')+m);if(!c)FAIL.push(m);};
const ROOT=path.resolve(__dirname,'..'),VST=path.join(ROOT,'vst'),PLUG=path.join(VST,'slimehedron-plugin'),PAGE=process.env.VSTBAND_PAGE||path.join(PLUG,'ui','index.html');
const dump=fs.mkdtempSync(path.join(os.tmpdir(),'vstband-'));
execFileSync('cargo',['run','--release','-q','-p','slimehedron-plugin','--example','dump_ui','--',dump],{cwd:VST,stdio:['ignore','ignore','inherit'],env:Object.assign({},process.env,{DUMP_SECS:'30'})});
const FILES={};for(const m of fs.readFileSync(path.join(PLUG,'src','gui.rs'),'utf8').matchAll(/\("(\/[^"]+)", "([^"]+)", include_bytes!\("([^"]+)"\)\)/g))FILES[m[1]]=[m[2],path.resolve(PLUG,'src',m[3])];
const srv=http.createServer((q,r)=>{const u=q.url.split('?')[0],f=u==='/'?['text/html',PAGE]:FILES[u]||['application/json',path.join(dump,u.slice(1)+'.json')];
  if(!fs.existsSync(f[1])){r.writeHead(404);return r.end();}r.writeHead(200,{'Content-Type':f[0]});r.end(fs.readFileSync(f[1]));});
(async()=>{await new Promise(res=>srv.listen(0,'127.0.0.1',res));const URL='http://127.0.0.1:'+srv.address().port+'/',b=await launch();
 await Promise.all([[1440,900],[960,620]].map(async([w,h])=>{const at=`${w}x${h}`,ctx=await b.newContext({viewport:{width:w,height:h}}),errs=[];
  const open=async(gl,ui)=>{const p=await ctx.newPage();p.on('pageerror',e=>errs.push(e.message));p.on('console',m=>{if(m.type()==='error'&&/goo/.test(m.text()))errs.push(m.text());});
    await p.addInitScript(([gl,ui])=>{window.__sent=[];const over={},real=window.fetch.bind(window);
      window.ipc={postMessage(m){window.__sent.push(m);const x=/^p (\d+) (.+)$/.exec(m);if(x)over[x[1]]=+x[2];}};   /* the engine answers with what it was told */
      window.fetch=async(u,o)=>{const r=await real(u,o);if(u!=='/params')return r;const j=await r.json();Object.assign(j.p,over);return {json:async()=>j};};localStorage.setItem('slime-gl',gl);localStorage.setItem('slime-ui',ui);},[gl,ui]);
    await p.goto(URL);await p.waitForFunction(()=>ST&&ST.p&&FR,null,{timeout:20000});await p.waitForTimeout(600);return p;};
  const p=await open('any','vibes'),sent=()=>p.evaluate(()=>{const s=__sent.slice();__sent.length=0;return s;});
  const mid=async s=>{const r=await p.locator(s).boundingBox();return [r.x+r.width/2,r.y+r.height*.45];};
  // 5 first: nothing has been done yet
  const hintNow=()=>p.evaluate(()=>{const e=document.getElementById('tankHint');return e.hidden?'':e.textContent;});
  const H=[await hintNow()];const box=await p.locator('#tank').boundingBox(),cx=box.x+box.width/2,cy=box.y+box.height/2;
  await p.mouse.click(cx+20,cy+10);await p.waitForTimeout(80);H.push(await hintNow());
  await p.evaluate(([x,y])=>{const go=(t,X,Y)=>cv.dispatchEvent(new PointerEvent(t,{pointerId:1,clientX:X,clientY:Y,bubbles:true}));const cap=cv.setPointerCapture;cv.setPointerCapture=()=>{};go('pointerdown',x-60,y);for(let i=1;i<=6;i++)go('pointermove',x-60+20*i,y-8*i);go('pointerup',x+60,y-48);cv.setPointerCapture=cap;},[cx,cy]);   /* in one breath: on a busy box a slow hand is a hold */
  await p.waitForTimeout(80);H.push(await hintNow());
  const q=await p.evaluate(()=>{const F=FR,o=[];FR=Object.assign({},F,{playing:0,free:false,asleep:true});hint();o.push(document.getElementById('tankHint').textContent);FR=F;for(const x of ['hold','strum','take'])did(x);o.push(document.getElementById('tankHint').hidden);return o;});
  ok(/drop a note/.test(H[0])&&/spin/.test(H[1])&&/loop/.test(H[2])&&/press play/.test(q[0])&&q[1]===true,`5. ${at}: one hint at a time (${H.join(' > ')} > none); stopped: ${q[0]}`);
  // 1, 2
  const M={melody:57,drums:60,bass:63,chords:66},bad=[];
  for(const n in M){const [x,y]=await mid(`.pal[data-part=${n}]`);await sent();await p.mouse.click(x,y);let s=(await sent()).filter(l=>/^p /.test(l));if(s.join()!==`p ${M[n]} 1`)bad.push(n+' hush: '+s);
    const off=await p.evaluate(n=>document.querySelector('.pal[data-part='+n+']').classList.contains('off'),n);await p.mouse.click(x,y);s=(await sent()).filter(l=>/^p /.test(l));if(!off||s.join()!==`p ${M[n]} 0`)bad.push(n+' wake: '+off+' '+s);
    await p.mouse.move(x,y);await p.mouse.down();await p.mouse.move(x+30,y+12,{steps:5});await p.mouse.up();s=await sent();if(s.join()!=='drag '+n)bad.push(n+' drag: '+s);}
  ok(!bad.length,`1, 2. ${at}: a tap hushes and wakes each part, a drag asks for its MIDI once`+(bad.length?' ('+bad.join(' | ')+')':''));
  const sw=await p.evaluate(()=>{ST.p[40]=0;for(const f of extraPainters)f();const e=document.querySelector('.pal[data-part=drums]'),off=e.classList.contains('off');__sent=[];e.click();const s=__sent.slice();ST.p[40]=1;return {off,s};});
  ok(sw.off&&sw.s.includes('p 40 1')&&sw.s.includes('p 60 0'),`1. ${at}: drums switched off in advanced sleep here, and a tap wakes them`);
  // 3: the tank's own reach is 300 of its 360 (every shape's corners, spinning)
  const clear=await p.evaluate(()=>{const r=cv.getBoundingClientRect(),d=devicePixelRatio,X=r.left+(VIEW.ox+360*VIEW.s)/d,Y=r.top+(VIEW.oy+360*VIEW.s)/d;let far=0;for(const w of FR.walls)far=Math.max(far,Math.hypot(w[0]-360,w[1]-360));far*=VIEW.s/d;
    return {far,bad:[...document.querySelectorAll('.pal')].filter(e=>{const q=e.getBoundingClientRect(),x=Math.max(q.left,Math.min(X,q.right)),y=Math.max(q.top,Math.min(Y,q.bottom));return Math.hypot(x-X,y-Y)<far||q.left<0||q.right>innerWidth||q.bottom>innerHeight||e.scrollWidth>e.clientWidth+1||q.width<44||q.height<44;}).map(e=>e.dataset.part)};});
  ok(!clear.bad.length,`3. ${at}: the slimes stand clear of the tank (its corners reach ${clear.far.toFixed(0)} px)`+(clear.bad.length?' ('+clear.bad+')':''));
  // 4
  const k=async n=>{const r=await p.locator(`#keys [data-n="${n}"]`).boundingBox();return [r.x+r.width/2,r.y+r.height*(n%12===1?.4:.88)];};
  await sent();await p.mouse.move(...await k(60));await p.mouse.down();await p.waitForTimeout(260);let s=await sent();const held=s.join();await p.mouse.move(...await k(62));await p.mouse.move(...await k(64));s=await sent();const slid=s.join();await p.mouse.up();const up=(await sent()).join();
  await p.mouse.move(...await k(61));await p.mouse.down();await sent();await p.evaluate(()=>window.dispatchEvent(new Event('blur')));const blur=(await sent()).join();await p.mouse.up();
  ok(held==='note 60'&&slid.startsWith('noteoff 60,note 6')&&slid.endsWith('note 64')&&up==='noteoff 64'&&blur==='noteoff 61',`4. ${at}: a key is held, slid (${slid}) and let go`);
  const ky=await p.evaluate(()=>{const dots=[...document.querySelectorAll('#keys .in')].map(e=>+e.dataset.n%12),F=FR;const root=Math.round(FR.root)%12,want=new Set(SCALES[Math.round(ST.p[2])].map(c=>(root+Math.round(c/100))%12));FR=Object.assign({},F,{keys:[0,1<<28,1,0]});lightKeys();const lit=[...document.querySelectorAll('#keys .lit')].map(e=>+e.dataset.n).sort().join();FR=F;return {n:dots.length,ok:dots.every(d=>want.has(d))&&new Set(dots).size===want.size,lit};});
  ok(ky.ok&&ky.n>12&&ky.lit==='60,64',`4. ${at}: a dot on the scale's ${ky.n} keys and no other; the band lights its keys (${ky.lit})`);
  // 6
  const look=async p=>{const g=await p.evaluate(()=>({on:GOO.on,n:FR.drops.length,box:(()=>{const r=cv.getBoundingClientRect(),d=devicePixelRatio;let a=1e9,b=1e9,c=-1e9,e=-1e9;for(const q of FR.drops){const v=P(q[0],q[1],q[2]);a=Math.min(a,v[0]);b=Math.min(b,v[1]);c=Math.max(c,v[0]);e=Math.max(e,v[1]);}return [r.left+a/d,r.top+b/d,r.left+c/d,r.top+e/d];})()}));
    const png=(await p.screenshot()).toString('base64');const px=await p.evaluate(async([png,B])=>{const im=new Image();im.src='data:image/png;base64,'+png;await im.decode();const c=document.createElement('canvas');c.width=im.width;c.height=im.height;const g=c.getContext('2d');g.drawImage(im,0,0);const s=(x,y)=>[...g.getImageData(x|0,y|0,1,1).data].slice(0,3);let hit=0;
      for(let i=1;i<6;i++)for(let j=1;j<6;j++){const q=s(B[0]+(B[2]-B[0])*i/6,B[1]+(B[3]-B[1])*j/6);if(Math.max(...q)-Math.min(...q)>70)hit++;}return hit;},[png,g.box]);return Object.assign(g,{px});};
  const a=await look(p);await p.screenshot({path:path.join(os.tmpdir(),`vstband-${w}.png`)});
  const p2=await open('off','vibes'),c=await look(p2);
  ok(a.on&&a.n>40&&a.px>=9,`6. ${at}: the slime is there on the graphics card (${a.px} of 25 spots of ${a.n} drops)`);ok(!c.on&&c.px>=6,`6. ${at}: and without one the page paints it (${c.px} of 25)`);await p2.close();
  // 7
  const p3=await open('any','all');await p3.evaluate(()=>[...document.querySelectorAll('#tabs button')].find(q=>q.textContent==='DAW').click());await p3.waitForTimeout(150);
  const d=await p3.evaluate(()=>{const pg=[...document.querySelectorAll('.page')].find(e=>e.classList.contains('on')),cut=[...pg.querySelectorAll('button,label,h3')].filter(e=>e.checkVisibility()&&e.scrollWidth>e.clientWidth+1).map(e=>e.textContent),btn=t=>[...pg.querySelectorAll('button')].find(b=>b.textContent===t),say=()=>[...pg.querySelectorAll('p')].filter(e=>e.checkVisibility()).map(e=>e.textContent);
    __sent=[];btn('separate parts').click();paintAll();const sent=__sent.join(),out=say()[0],n=say().length;btn('MPE').click();paintAll();const mpe=say().filter(t=>/pitch bend|nearest|retunes/.test(t)).length;btn('show the file').click();return {cut,sent,out,n,mpe,file:__sent.includes('midifile band'),off:[...document.querySelectorAll('#top>*')].filter(e=>e.checkVisibility()&&e.getBoundingClientRect().right>innerWidth+1).map(e=>e.id),h:pg.scrollHeight<=pg.parentNode.clientHeight+1};});
  const dr=await p3.locator('.mdrag').boundingBox();await p3.evaluate(()=>{__sent=[];});await p3.mouse.move(dr.x+30,dr.y+20);await p3.mouse.down();await p3.mouse.move(dr.x+70,dr.y+40,{steps:4});await p3.mouse.up();const all=await p3.evaluate(()=>__sent.join());
  await p3.screenshot({path:path.join(os.tmpdir(),`vstband-daw-${w}.png`)});
  ok(!d.cut.length&&d.sent==='p 86 1'&&/outputs 2 to 5/.test(d.out)&&d.mpe===1&&d.file&&!d.off.length&&all==='drag band',`7. ${at}: the DAW tab `+JSON.stringify({cut:d.cut,offScreen:d.off,sent:d.sent,oneTuningLine:d.mpe,all,noScroll:d.h}));
  ok(!errs.length,`${at}: no page errors`+(errs.length?' ('+errs[0]+')':''));}));
 await b.close();srv.close();fs.rmSync(dump,{recursive:true,force:true});console.log(FAIL.length?`\n${FAIL.length} FAILED`:'\nALL PASS');process.exit(FAIL.length?1:0);
})().catch(e=>{console.error(e);process.exit(2);});
