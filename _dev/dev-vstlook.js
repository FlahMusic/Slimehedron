// ============================================================================================
//  THE PLUGIN WINDOW'S LOOK (vst/slimehedron-plugin/ui/index.html), served as the plugin serves it.
//  Flah 2026-12-17: "the VST version looked super plain compared to my background image for the site ...
//  wheres the crayon art background i made?" and "the vst 'drum grid' button looks weird and too wordy".
//  The art was in the window all along, under a 35% veil and an opaque card round the tank. Checks, at the
//  window's size (1440x900) and its smallest (960x620), on every tab:
//    1. no text is cut: every button, label, value, pill and menu shows all of its words
//    2. a row's choices sit on one line (no lone button wrapping under the rest)
//    3. the tabs sit on one line
//    4. the crayon art shows: the page's veil is the site's (at most 15% white) and the tank has no card over it
//    5. every rhythm wears a picture (no bare note sign)
//    6. the band's four slimes stand beside the tank, clear of it, and bob to their own part (ADR 0024; dev-vstband for the rest)
//    7. (ADR 0016) the window opens on vibes: at most 24 controls, all whole, on the screen; every mood sends its scale,
//       rhythm and wave and lights; the slime drag sends busy and the filter; advanced brings the tabs back and is kept
//  1-6 are asked of the advanced window (every control). Needs: cargo (vst/), the Playwright the other suites use. Run from the project root: node _dev/dev-vstlook.js
// ============================================================================================
const {launch}=require('./browser');
const fs=require('fs'),path=require('path'),http=require('http'),os=require('os'),{execFileSync}=require('child_process');
const FAIL=[];const ok=(c,m)=>{console.log((c?'  PASS  ':'  FAIL  ')+m);if(!c)FAIL.push(m);};
const ROOT=path.resolve(__dirname,'..'),VST=path.join(ROOT,'vst'),PLUG=path.join(VST,'slimehedron-plugin');
const PAGE=process.env.VSTLOOK_PAGE||path.join(PLUG,'ui','index.html');   // a sabotaged copy can stand in

// the feeds: the plugin's own JSON after 6 s of play (examples/dump_ui)
const dump=fs.mkdtempSync(path.join(os.tmpdir(),'vstlook-'));
execFileSync('cargo',['run','--release','-q','-p','slimehedron-plugin','--example','dump_ui','--',dump],{cwd:VST,stdio:['ignore','ignore','inherit']});
// the files: the plugin's own list (src/gui.rs FILES), paths as served
const FILES={};
for(const m of fs.readFileSync(path.join(PLUG,'src','gui.rs'),'utf8').matchAll(/\("(\/[^"]+)", "([^"]+)", include_bytes!\("([^"]+)"\)\)/g))
  FILES[m[1]]=[m[2],path.resolve(PLUG,'src',m[3])];
const FEED={'/frame':'frame.json','/params':'params.json','/meta':'meta.json','/kits':'kits.json','/scales':'scales.json','/state':'state.json'};
const srv=http.createServer((q,r)=>{const u=q.url.split('?')[0];
  if(u==='/'||u==='/index.html'){r.writeHead(200,{'Content-Type':'text/html'});return r.end(fs.readFileSync(PAGE));}
  if(FEED[u]){r.writeHead(200,{'Content-Type':'application/json'});return r.end(fs.readFileSync(path.join(dump,FEED[u])));}
  if(FILES[u]){r.writeHead(200,{'Content-Type':FILES[u][0]});return r.end(fs.readFileSync(FILES[u][1]));}
  r.writeHead(404);r.end();});

(async()=>{await new Promise(res=>srv.listen(0,'127.0.0.1',res));const URL='http://127.0.0.1:'+srv.address().port+'/';
 const b=await launch();
 for(const [w,h] of [[1440,900],[960,620]]){
  const ctx=await b.newContext({viewport:{width:w,height:h}});const p=await ctx.newPage();
  const errs=[];p.on('pageerror',e=>errs.push(e.message));
  await p.addInitScript(()=>{window.ipc={postMessage(){}};localStorage.setItem('slime-ui','all');});
  await p.goto(URL);await p.waitForFunction(()=>ST&&ST.p&&FR,null,{timeout:20000});await p.waitForTimeout(600);
  const tabs=await p.$$eval('#tabs button',bs=>bs.filter(b=>b.checkVisibility()).map(b=>b.textContent));
  const cut=[],wrapped=[];
  for(let i=0;i<tabs.length;i++){
   await p.evaluate(i=>[...document.querySelectorAll('#tabs button')].filter(b=>b.checkVisibility())[i].click(),i);
   await p.waitForTimeout(120);
   const r=await p.evaluate(()=>{const cut=[],wrapped=[];
     for(const e of document.querySelectorAll('button,label,.val,.pill span,select,#left h2,#left h3,#pages h3,.pal span,#tankHint,.kn')){
       if(!e.checkVisibility()||!e.textContent.trim())continue;const r=e.getBoundingClientRect();if(r.width<1)continue;
       // text wider than its box (a menu: its picked option wider than the menu)
       if(e.tagName==='SELECT'){const o=e.options[e.selectedIndex];if(!o)continue;const c=document.createElement('canvas').getContext('2d');const cs=getComputedStyle(e);
         c.font=cs.fontWeight+' '+cs.fontSize+' '+cs.fontFamily;if(c.measureText(o.text).width>e.clientWidth-30)cut.push(o.text);continue;}   // 30: the arrow and padding
       if(e.scrollWidth>e.clientWidth+1)cut.push(e.textContent.trim().slice(0,30));}
     for(const g of document.querySelectorAll('.row .seg')){if(!g.checkVisibility())continue;
       const tops=new Set([...g.children].map(c=>c.offsetTop));   /* layout, not the pressed button's 2 px dip */if(tops.size>1)wrapped.push([...g.children].map(c=>c.textContent).join('/'));}
     return {cut,wrapped};});
   r.cut.forEach(t=>cut.push(tabs[i]+': '+t));r.wrapped.forEach(t=>wrapped.push(tabs[i]+': '+t));
  }
  ok(!cut.length,`${w}x${h}: no text cut on any of the ${tabs.length} tabs`+(cut.length?' ('+[...new Set(cut)].slice(0,6).join(' | ')+')':''));
  ok(!wrapped.length,`${w}x${h}: every row's choices on one line`+(wrapped.length?' ('+[...new Set(wrapped)].join(' | ')+')':''));
  const tabTops=await p.$$eval('#tabs button',bs=>[...new Set(bs.filter(b=>b.checkVisibility()).map(b=>b.offsetTop))].length);
  ok(tabTops===1,`${w}x${h}: the tabs on one line (${tabs.join(' · ')})`);
  const look=await p.evaluate(()=>{const a=c=>{const m=c.match(/rgba?\(([^)]+)\)/);if(!m)return 0;const v=m[1].split(',').map(Number);return v.length>3?v[3]:1;};
    const veil=getComputedStyle(document.body,'::before'),t=getComputedStyle(document.getElementById('tankWrap'));
    return {veil:a(veil.backgroundColor),veilImg:veil.backgroundImage,art:getComputedStyle(document.body).backgroundImage,
      tank:a(t.backgroundColor),tankImg:t.backgroundImage,
      kitsBare:[...document.querySelectorAll('#kits button')].filter(b=>!b.querySelector('img')).map(b=>b.textContent),
      kits:document.querySelectorAll('#kits button').length,
      pals:[...document.querySelectorAll('.pal img')].filter(i=>i.complete&&i.naturalWidth>0&&i.checkVisibility()).length};});
  ok(/bg\.webp/.test(look.art)&&look.veil<=0.15&&look.veilImg==='none',`${w}x${h}: the crayon art shows through the page's veil (${Math.round(look.veil*100)}% white)`);
  ok(look.tank===0&&look.tankImg==='none',`${w}x${h}: no card over the art behind the tank`);
  if(w===1440)ok(look.kits>=10&&!look.kitsBare.length,`every rhythm wears a picture (${look.kits} rhythms`+(look.kitsBare.length?', bare: '+look.kitsBare.join(','):'')+')');
  if(w===1440){
   ok(look.pals===4,`the band's four slimes stand beside the tank (${look.pals} loaded)`);
   const bob=await p.evaluate(async()=>{const e=[...document.querySelectorAll('.pal img')],h=()=>e.map(i=>i.getBoundingClientRect().height);const f=JSON.parse(JSON.stringify(FR)),feed=l=>{for(let i=0;i<40;i++){FR=Object.assign({},f,{level:l});bandBob();}};
     feed([0,0,0,0]);const a=h();feed([0,0.4,0,0]);const b=h();return b.map((v,i)=>+(v-a[i]).toFixed(1));});
   ok(bob[1]>5&&bob.every((v,i)=>i===1||Math.abs(v)<1.5),`loud drums stretch the drums' slime and no other (${bob.join(', ')} px)`);
   await p.screenshot({path:path.join(os.tmpdir(),'vstlook-1440.png')});
  }
  ok(!errs.length,`${w}x${h}: no page errors`+(errs.length?' ('+errs[0]+')':''));
  await ctx.close();
 }
 /* 7. vibes: the default */
 await Promise.all([[1440,900],[960,620]].map(async([w,h])=>{const p=await (await b.newContext({viewport:{width:w,height:h}})).newPage();const errs=[];p.on('pageerror',e=>errs.push(e.message));
  await p.addInitScript(()=>{window.__sent=[];window.ipc={postMessage(m){window.__sent.push(m);}};});await p.goto(URL);await p.waitForFunction(()=>ST&&ST.p&&FR,null,{timeout:20000});await p.waitForTimeout(600);
  const see=()=>p.evaluate(()=>{const v=[...document.querySelectorAll('button,select,input,[role=slider]')].filter(e=>e.checkVisibility()&&e.getBoundingClientRect().width>1);
    const bad=v.filter(e=>{const r=e.getBoundingClientRect();return r.right>innerWidth+1||r.bottom>innerHeight+1||r.left<-1||(e.id!=='vibePad'&&e.scrollWidth>e.clientWidth+1);}).map(e=>e.id||e.textContent.trim());
    return {n:v.length,bad,tabs:document.getElementById('tabs').checkVisibility(),pad:document.getElementById('vibePad').checkVisibility()};});
  let s=await see();ok(s.n<=24&&!s.bad.length&&!s.tabs&&s.pad,`7. ${w}x${h}: opens on vibes, ${s.n} controls, all whole and on the screen`+(s.bad.length?' ('+s.bad.join(' | ')+')':''));
  await p.screenshot({path:path.join(os.tmpdir(),'vstvibes-'+w+'.png')});
  if(w===1440){const re=await p.evaluate(()=>{ST.p[80]=3;__sent=[];const c=n=>document.querySelector('#moods [data-mood='+n+']').click();c('sunny');const hand=!__sent.some(q=>/^p 80 /.test(q));ST.p[80]=0;for(let i=0;i<3;i++)c('surprise');return {hand,left:ST.p[80]};});
   await p.reload();await p.waitForFunction(()=>ST&&ST.p&&FR,null,{timeout:20000});await p.waitForTimeout(400);const rb=await p.evaluate(v=>{ST.p[80]=v;ST.p[8]=0;__sent=[];document.querySelector('#moods [data-mood=sunny]').click();return __sent.includes('p 80 0');},re.left);
   ok(re.hand&&re.left>0&&rb,'7. an impossible shape picked by hand stays through a mood ('+re.hand+'); one the die left goes, even after the window is reopened ('+rb+')');
   const r=await p.evaluate(()=>MOODS.map(m=>{window.__sent=[];document.querySelector('#moods [data-mood='+m.n+']').click();const P={};for(const q of __sent){const x=String(q).match(/^p (\d+) (.+)$/);if(x)P[x[1]]=+x[2];}
     for(const f of extraPainters)f();return {n:m.n,ok:BYID[2].opts[P[2]]===SCALE_WORD[m.scale]&&BYID[42].opts[P[42]]===m.kit&&BYID[20].opts[P[20]]===m.wave&&Math.abs(P[47]-m.x)<.01&&P[28]>.2&&P[40]===1&&P[41]===1&&(!m.space||BYID[8].opts[P[8]]===m.space),lit:[...document.querySelectorAll('#moods .on')].map(b=>b.dataset.mood).join()};}));
   const no=r.filter(q=>!q.ok||q.lit!==q.n);ok(r.length===7&&!no.length,'7. every mood sends its scale, rhythm, wave and pad spot, and is the lit one'+(no.length?': not '+no.map(q=>q.n+'/'+q.lit).join(', '):''));
   const di=await p.evaluate(()=>{const o=[],b=document.querySelector('#moods [data-mood=surprise]'),read=()=>{const P={};for(const q of __sent){const x=String(q).match(/^p (\d+) (.+)$/);if(x){P[x[1]]=+x[2];ST.p[+x[1]]=+x[2];}}return P;};
     for(let i=0;i<5;i++){__sent=[];b.click();const P=read();o.push({far:P[2]>=BYID[2].opts.indexOf('Maqam Rast \u00bc-tone'),sp:BYID[8].opts[P[8]],imp:P[80]||0,w:b.textContent.trim()});}
     __sent=[];document.querySelector('#moods [data-mood=sunny]').click();const P=read();o.push({imp:P[80],w:b.textContent.trim()});return o;});
   ok(!di[0].far&&!di[0].imp&&di[0].w==='weirder'&&di[1].far&&!di[1].imp&&di[1].sp==='portal'&&di[2].far&&di[2].imp>0&&di[3].imp>0&&di[4].imp>0&&di[3].imp!==di[4].imp&&di[5].imp===0&&di[5].w==='surprise','7. the die (ADR 0019): a mix, a far scale with portals, impossible shapes '+di[3].imp+' then '+di[4].imp+', and sunny takes them back');
   const bk=await p.evaluate(()=>{const ids=[2,42,20,8,80,47,28],now=()=>ids.map(i=>+(+ST.p[i]).toFixed(4)).join(' '),die=document.querySelector('#moods [data-mood=surprise]'),pill=document.getElementById('offer');
     document.querySelector('#moods [data-mood=party]').click();const none=pill.hidden;for(let i=0;i<4;i++)die.click();const a=now();die.click();const b=now(),r=pill.getBoundingClientRect(),top=document.elementFromPoint(r.x+r.width/2,r.y+r.height/2)===pill;pill.click();const c=now();pill.click();const d=now();document.querySelector('#moods [data-mood=sunny]').click();return {none,top,h:r.height,back:a===c&&a!==b,again:b===d,gone:pill.hidden};});
   ok(bk.none&&bk.top&&bk.h>=44&&bk.back&&bk.again&&bk.gone,'7. go back (ADR 0020): the band before the roll, then the roll again '+JSON.stringify(bk));
   const bx=await p.locator('#vibePad').boundingBox();const drag=async(x,y)=>{await p.evaluate(()=>{__sent=[];});await p.mouse.move(bx.x+bx.width/2,bx.y+bx.height/2);await p.mouse.down();await p.mouse.move(bx.x+bx.width*x,bx.y+bx.height*y,{steps:4});await p.mouse.up();return p.evaluate(()=>({b:ST.p[47],c:ST.p[28],n:__sent.length,l:parseFloat(document.getElementById('vibePuck').style.left)}));};
   const lo=await drag(.1,.85),hi=await drag(.9,.15);ok(lo.b<.05&&hi.b>.95&&hi.c-lo.c>.5&&lo.n>4,`7. the drag: busy ${lo.b.toFixed(2)} to ${hi.b.toFixed(2)}, filter ${lo.c.toFixed(2)} to ${hi.c.toFixed(2)}`);
   await p.click('#uiSeg [data-ui=all]');await p.reload();await p.waitForFunction(()=>ST&&ST.p&&FR,null,{timeout:20000});await p.waitForTimeout(400);s=await see();ok(s.tabs&&!s.pad&&s.n>40,'7. advanced: '+s.n+' controls, kept when the window opens again');}
  ok(!errs.length,`7. ${w}x${h}: no page errors`+(errs.length?' ('+errs[0]+')':''));}));
 await b.close();srv.close();fs.rmSync(dump,{recursive:true,force:true});
 console.log(FAIL.length?`\n${FAIL.length} FAILED`:'\nALL PASS');process.exit(FAIL.length?1:0);
})().catch(e=>{console.error(e);process.exit(2);});
