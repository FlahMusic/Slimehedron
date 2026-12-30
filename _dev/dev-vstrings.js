// ============================================================================================
//  THE RINGS IN THE PLUGIN'S WINDOW (vst/slimehedron-plugin/ui/rings.js; spec 2026-12-30-seven-ideas, idea 2).
//  The page talks to a stand-in that keeps what it is told (p and ring lines) and hands it back in /params, as the plugin does.
//  At 1440x900 and 960x620, by mouse, by finger and by keys:
//    1. a slime dragged onto a knob puts a ring there; dropped anywhere else it does nothing
//    2. tap the slime, then the knob: the same
//    3. the ring drags deeper and shallower, all the way back takes it off; the knob's middle still turns the knob
//    4. the ring drawn ends where the depth says, and the white dot stands where the sound is
//    5. keys: arrows on a ring, Delete takes it off
//    6. every knob's words are whole, knobs are at least 44 px, no page errors
//    7. the bass's beat knob shows with the reese only, in Hz
//    9. the melody as eight tones: only its own controls show
//   10. the simple face and the full face are one patch (idea 7), over a switch and a reload
//    8. the range of an effect: each handle, the bar between, back to everything
//  What the sound does with a ring: cargo test -p slimehedron-core --test ring. Needs cargo and Playwright; ~20 s.
//  VSTRINGS_JS=<file> checks a sabotaged rings.js. Run from the project root: node _dev/dev-vstrings.js
// ============================================================================================
const {launch}=require('./browser');
const fs=require('fs'),path=require('path'),http=require('http'),os=require('os'),{execFileSync}=require('child_process');
const FAIL=[];const ok=(c,m)=>{console.log((c?'  PASS  ':'  FAIL  ')+m);if(!c)FAIL.push(m);};
const ROOT=path.resolve(__dirname,'..'),VST=path.join(ROOT,'vst'),PLUG=path.join(VST,'slimehedron-plugin');
const dump=fs.mkdtempSync(path.join(os.tmpdir(),'vstrings-'));
execFileSync('cargo',['run','--release','-q','-p','slimehedron-plugin','--example','dump_ui','--',dump],{cwd:VST,stdio:['ignore','ignore','inherit']});
const FILES={};
for(const m of fs.readFileSync(path.join(PLUG,'src','gui.rs'),'utf8').matchAll(/\("(\/[^"]+)", "([^"]+)", include_bytes!\("([^"]+)"\)\)/g))FILES[m[1]]=[m[2],path.resolve(PLUG,'src',m[3])];
if(process.env.VSTRINGS_JS)FILES['/rings.js'][1]=process.env.VSTRINGS_JS;
const J=n=>JSON.parse(fs.readFileSync(path.join(dump,n+'.json'),'utf8'));
const P0=J('params'),F0=J('frame');F0.src=[.6,.5,0,0];
let LATE=0;   // how old an answer is when it lands, ms
const KEEP={};   // each page its own song, by the number in its address
const srv=http.createServer((q,r)=>{const u=new URL(q.url,'http://x'),id=(q.headers.referer||'').split('song=')[1]||u.searchParams.get('song')||'0',S=KEEP[id]=KEEP[id]||JSON.parse(JSON.stringify(P0));
  const js=o=>{r.writeHead(200,{'Content-Type':'application/json'});r.end(JSON.stringify(o));};
  if(u.pathname==='/ipc'){let b='';q.on('data',d=>b+=d);q.on('end',()=>{const w=b.split(' ');if(w[0]==='p')S.p[w[1]]=+w[2];
    if(w[0]==='ring'){S.rings=S.rings.filter(x=>!(x[0]===+w[1]&&x[1]===+w[2]));if(+w[3])S.rings.push([+w[1],+w[2],+w[3]]);}js({});});return;}
  if(u.pathname==='/')return r.writeHead(200,{'Content-Type':'text/html'}),r.end(fs.readFileSync(path.join(PLUG,'ui','index.html')));
  if(u.pathname==='/params'){const was=JSON.stringify(S);return setTimeout(()=>{r.writeHead(200,{'Content-Type':'application/json'});r.end(was);},LATE);}if(u.pathname==='/frame')return js(F0);
  if(['/meta','/kits','/scales'].includes(u.pathname))return js(J(u.pathname.slice(1)));
  const f=FILES[u.pathname];if(f){r.writeHead(200,{'Content-Type':f[0]});return r.end(fs.readFileSync(f[1]));}r.writeHead(404);r.end();});

(async()=>{await new Promise(res=>srv.listen(0,'127.0.0.1',res));const URL_='http://127.0.0.1:'+srv.address().port+'/?song=';
 const b=await launch();
 await Promise.all([[1440,900],[960,620]].map(async([w,h],n)=>{const tag=`${w}x${h}: `;
  const p=await (await b.newContext({viewport:{width:w,height:h},hasTouch:true})).newPage();const errs=[];p.on('pageerror',e=>errs.push(e.message));
  await p.addInitScript(()=>{window.ipc={postMessage(m){fetch('/ipc',{method:'POST',body:m});}};if(!sessionStorage.x){sessionStorage.x=1;localStorage.setItem('slime-ui','all');localStorage.setItem('slime-tab','sound');}});
  await p.goto(URL_+n);await p.waitForFunction(()=>window.ST!==0&&typeof ST==='object'&&ST&&ST.rings&&FR,null,{timeout:20000});await p.waitForTimeout(400);
  const S=()=>KEEP[n],ring=(id,q)=>(S().rings.find(r=>r[0]===id&&r[1]===q)||[0,0,0])[2],mid=async sel=>{const e=p.locator(sel);await e.scrollIntoViewIfNeeded();const r=await e.boundingBox();return [r.x+r.width/2,r.y+r.height/2,r.width];};
  const src=q=>`#tray button[data-src=${q}]`,kb=id=>`.kb[data-id="${id}"] svg`,settle=()=>p.waitForTimeout(260);
  const drag=async(a,z)=>{await p.mouse.move(a[0],a[1]);await p.mouse.down();await p.mouse.move((a[0]+z[0])/2,(a[1]+z[1])/2,{steps:4});await p.mouse.move(z[0],z[1],{steps:4});await p.mouse.up();await settle();};
  const a=await mid(src('wobble')),c=await mid(kb(28));
  await drag(a,c);ok(Math.abs(Math.abs(ring(28,0))-.35)<.001&&S().rings.length===1,tag+'1. the wobble dragged onto the cutoff: a ring of '+ring(28,0));
  await drag(await mid(src('dice')),[w/2-200,h/2]);ok(S().rings.length===1&&!await p.$('#ghost'),tag+'1. dropped beside the knobs: nothing');
  await p.locator(src('hits')).click();const armed=await p.evaluate(()=>document.body.classList.contains('arming'));await p.touchscreen.tap(...(await mid(kb(21))).slice(0,2));await settle();
  ok(armed&&Math.abs(Math.abs(ring(21,2))-.35)<.001&&!await p.evaluate(()=>document.body.classList.contains('arming')),tag+'2. a tap on the slime, a tap on the knob: a ring of '+ring(21,2));
  const tip=async(id,q)=>mid(`.kb[data-id="${id}"] .tip[data-src="${q}"]`);
  const was=ring(28,0),v0=S().p[28];let t=await tip(28,0);await drag(t,[t[0],t[1]-30]);const up=ring(28,0);
  ok(Math.abs(up-was-.2)<.02&&S().p[28]===v0,tag+`3. the ring dragged up 30 px: ${was} to ${up}, the knob did not move`);
  const geo=await p.evaluate(()=>{const k=KB[28].el,q=k.querySelector('.tip'),n=k.querySelector('.now'),A=(x,y)=>{let a=Math.atan2(y-55,x-55)-A0;while(a<-0.01)a+=TAU;return a/SWEEP;};const v=(ST.p[28]),d=ST.rings.find(r=>r[0]===28)[2];
    return {end:A(+q.getAttribute('cx'),+q.getAttribute('cy')),want:Math.max(0,Math.min(1,v+d)),dot:A(+n.getAttribute('cx'),+n.getAttribute('cy')),dotWant:Math.max(0,Math.min(1,v+d*FR.src[0]))};});
  ok(Math.abs(geo.end-geo.want)<.005&&Math.abs(geo.dot-geo.dotWant)<.005,tag+`4. the ring ends at ${geo.end.toFixed(3)} (${geo.want.toFixed(3)}), the dot stands at ${geo.dot.toFixed(3)} (${geo.dotWant.toFixed(3)})`);
  const c2=await mid(kb(28));await drag(c2,[c2[0],c2[1]+30]);ok(Math.abs(S().p[28]-(v0-.2))<.01&&ring(28,0)===up,tag+'3. the middle of the knob turns the knob, not the ring');
  await p.screenshot({path:path.join(os.tmpdir(),`vstrings-${w}.png`)});
  t=await tip(28,0);await drag(t,[t[0],t[1]+up*150+(up<0?2:-2)]);ok(up!==0&&!S().rings.some(r=>r[0]===28),tag+'3. all the way back (2 px short of it): the ring is gone');
  await p.locator(`.kb[data-id="21"] .tip`).focus();await p.keyboard.press('ArrowUp');await settle();const k1=ring(21,2);await p.keyboard.press('Delete');await settle();ok(Math.abs(Math.abs(k1)-.4)<.001&&!S().rings.length,tag+'5. keys: an arrow made it '+k1.toFixed(2)+', Delete took it off');
  // the bass: its beat's knob is there with the reese only, and says Hz
  const beat=()=>p.evaluate(()=>{const e=KB[89].el;return e.checkVisibility()?e.children[2].textContent:'';});const b0=await beat();
  await p.evaluate(()=>[...document.querySelectorAll('#pages .seg button')].find(b=>b.textContent==='reese').click());await settle();await p.locator('.kb[data-id="89"]').scrollIntoViewIfNeeded();const b1=await beat();
  await p.locator(kb(89)).focus();await p.keyboard.press('ArrowUp');await settle();const b2=await beat();
  ok(b0===''&&b1==='1.0 Hz'&&b2==='1.3 Hz'&&S().p[88]===1,tag+`7. the reese's beat: hidden, then ${b1}, an arrow up ${b2}`);await p.screenshot({path:path.join(os.tmpdir(),`vstreese-${w}.png`)});
  // 8. where an effect works: a handle dragged, the bar dragged, back to everything (its page is mix; not run yet when it was written)
  await p.evaluate(()=>[...document.querySelectorAll('#tabs button')].find(b=>b.textContent==='mix').click());await settle();const row=p.locator('.range').first();await row.scrollIntoViewIfNeeded();const say=()=>row.locator('span').innerText(),s0=await say();
  const bx=await row.locator('.bar').boundingBox(),pull=async(a,b)=>{await p.mouse.move(bx.x+bx.width*a,bx.y+bx.height/2);await p.mouse.down();await p.mouse.move(bx.x+bx.width*b,bx.y+bx.height/2,{steps:6});await p.mouse.up();await settle();};
  await pull(0,.4);const lo=S().p[90];await pull(1,.8);const hi=S().p[91];await pull(.6,.7);const both=[S().p[90],S().p[91]],s1=await say();await p.screenshot({path:path.join(os.tmpdir(),`vstrange-${w}.png`)});
  await row.locator('.bar').dblclick();await settle();const s2=await say();
  ok(s0==='everything'&&Math.abs(lo-.4)<.03&&Math.abs(hi-.8)<.03&&Math.abs(both[0]-.5)<.04&&Math.abs(both[1]-.9)<.04&&/ to /.test(s1)&&s2==='everything',tag+`8. an effect's range: ${s0}, ${s1}, ${s2} (${[lo,hi,...both].map(x=>x.toFixed(2))})`);
  // 9. eight tones: its two sliders in, the wave's row out, and back (not run yet when it was written)
  await p.evaluate(()=>[...document.querySelectorAll('#tabs button')].find(b=>b.textContent==='sound').click());await settle();const press=async t=>{await p.evaluate(t=>[...document.querySelectorAll('#pages .seg button')].find(b=>b.title===t).click(),t);await settle();return p.evaluate(()=>[...document.querySelectorAll('#pages .page.on .row>label')].filter(e=>e.checkVisibility()).map(e=>e.textContent));};
  const many=await press('eight tones'),had=S().p[96];await p.screenshot({path:path.join(os.tmpdir(),`vsttones-${w}.png`)});const one=await press('one wave');
  ok(had===1&&many.includes('shimmer')&&many.includes('how many tones')&&!many.includes('wave')&&one.includes('wave')&&!one.includes('shimmer'),tag+'9. eight tones: their sliders come and go with them');
  // 11. a click is not undone by an answer that left before it
  LATE=150;await p.waitForTimeout(300);const back=await p.evaluate(async()=>{let n=0;const B=t=>[...document.querySelectorAll('#pages .seg button')].find(b=>b.title===t);for(let k=0;k<6;k++){const w=k%2?0:1;B(w?'eight tones':'one wave').click();const t=performance.now();while(performance.now()-t<330){await new Promise(r=>setTimeout(r,15));if(Math.round(ST.p[96])!==w)n++;}}return n;});LATE=0;await settle();
  ok(back===0,tag+'11. six clicks, answers 150 ms old: none flips back ('+back+')');
  // 10. two faces, one patch (idea 7): switching changes nothing; a mood shows on the knobs; a knob moves the slime on the pad; both are there after a reload
  const face=async v=>{await p.locator(`#uiSeg [data-ui=${v}]`).click();await settle();},puck=()=>p.evaluate(()=>parseFloat(document.getElementById('vibePuck').style.top)),knob=()=>p.evaluate(()=>KB[28].el.children[2].textContent);
  const p0=JSON.stringify(S().p),r0=JSON.stringify(S().rings);await face('vibes');await face('all');const same=JSON.stringify(S().p)===p0&&JSON.stringify(S().rings)===r0;
  const k0=await knob();await face('vibes');await p.locator('#moods [data-mood=party]').click();await settle();await p.waitForTimeout(400);const lit=await p.evaluate(()=>(document.querySelector('#moods .on')||{dataset:{}}).dataset.mood),py=await puck();await face('all');const k9=await knob(),kv=S().p[28];
  await p.locator(kb(28)).focus();for(let i=0;i<4;i++)await p.keyboard.press('ArrowDown');await settle();const lower=S().p[28];await face('vibes');const py2=await puck();
  await p.reload();await p.waitForFunction(()=>typeof ST==='object'&&ST&&ST.rings&&FR,null,{timeout:20000});await p.waitForTimeout(400);const py3=await puck(),vib=await p.evaluate(()=>document.body.classList.contains('vibes'));await face('all');
  ok(same,tag+'10. switching faces changes nothing in the patch');ok(lit==='party'&&k9!==k0&&k9===Math.round(kv*100)+'%',tag+`10. a mood on the simple face turns the full face's cutoff: ${k0} to ${k9}`);
  ok(lower<kv-.1&&py2>py+5,tag+`10. the cutoff turned down on the full face moves the slime down the pad: ${py.toFixed(0)}% to ${py2.toFixed(0)}%`);ok(vib&&Math.abs(py3-py2)<.6,tag+'10. closed and opened: the same face, the same patch');
  // each page with knobs: whole words, big enough, and the tray came along
  for(const t of ['sound','mix']){await p.evaluate(t=>[...document.querySelectorAll('#tabs button')].find(b=>b.textContent===t).click(),t);await p.waitForTimeout(80);
   const q=await p.evaluate(()=>{const v=[...document.querySelectorAll('.kb')].filter(e=>e.checkVisibility());return {n:v.length,small:v.filter(e=>e.firstChild.getBoundingClientRect().width<60).length,cut:v.filter(e=>[...e.querySelectorAll('b,span')].some(s=>s.getBoundingClientRect().width>e.getBoundingClientRect().width+.5)).map(e=>e.textContent),tray:document.getElementById('tray').checkVisibility(),side:document.getElementById('pages').scrollWidth-document.getElementById('pages').clientWidth};});
   ok(q.n>=3&&!q.small&&!q.cut.length&&q.tray&&q.side<=0,tag+`6. ${t}: ${q.n} knobs, whole words, no sideways scroll`+(q.cut.length?' (cut: '+q.cut.join(', ')+')':''));}
  ok(!errs.length,tag+'6. no page errors'+(errs.length?' ('+errs[0]+')':''));}));
 await b.close();srv.close();fs.rmSync(dump,{recursive:true,force:true});
 console.log(FAIL.length?`\n${FAIL.length} FAILED`:'\nALL PASS');process.exit(FAIL.length?1:0);
})().catch(e=>{console.error(e);process.exit(2);});
