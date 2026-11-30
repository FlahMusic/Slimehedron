// ============================================================================================
//  PHONES AS THEY REALLY ARE (2026-11-26; Flah on his phone: "looks like complete ass garbage, the buttons and
//  interface all clipping"). Every layout suite measured a 390x844 phone. Safari's bars leave an iPhone ~664 px (an
//  SE ~553), Display Zoom makes any iPhone 320 wide, and the home-screen app draws under the status bar and the home
//  bar. On those screens the play tank ran to the foot of the screen with the mixer on it and the notes toggle on the
//  mixer, the kit column ran under the cube, the 320 bar wrapped, and the top bar sat under the clock.
//    1. every phone size, play and studio: no control off screen, no two controls on each other, none on the mixer
//       (a control inside a scrolling column counts only where the column shows it)
//    2. play, portrait: the tank ends above the mixer (the mixer's top is under the tank's rim, 92% of the canvas)
//    3. the top bar: portrait two lines at most (transport + faders, <= 120 px), landscape phones one (<= 70 px)
//    4. the home-screen app on a notched iPhone (safe-area insets put into the page): no control under the status bar,
//       the home bar or the notch, in every room
//    5. open panels: with the keybed up, and with studio's sheet up, nothing floats on them
//    6. (2026-11-30, "redesign to make it fit on phone properly") landscape phones: the tank is the hero, as tall as
//       the room under the header allows (85%), and nothing sits on it; studio's portrait mixer ends above the tank
//    7. landscape phones with the keybed up: the tank keeps a real size (it measured 54 px in play, 0 in studio) and no
//       control is on the keys
//  Needs a local server: python -m http.server 8765. Run from the project root: node _dev/dev-phonefit.js
// ============================================================================================
const {launch}=require('./browser');
const FAIL=[];const ok=(c,m)=>{console.log((c?'  PASS  ':'  FAIL  ')+m);if(!c)FAIL.push(m);};
const init=()=>{try{for(const k of ['slimehedron-coach','slimehedron-coach-studio','slimehedron-tapped'])localStorage.setItem(k,'1');}catch(e){}};
// [w,h,why]: portrait sizes are what Safari leaves with its bars in; 390x844 is the old test size, kept as the control
const SIZES=[[320,568,'Display Zoom / SE'],[320,460,'Display Zoom in Safari'],[375,553,'SE in Safari'],[360,640,'small android'],
  [390,664,'iPhone 13/14 in Safari'],[393,660,'iPhone 15 in Safari'],[430,740,'Pro Max in Safari'],[390,844,'the old test phone'],
  [667,375,'SE landscape'],[740,360,'android landscape'],[734,343,'iPhone 15 in Safari, landscape'],[844,390,'iPhone 13/14 landscape'],
  [932,430,'Pro Max landscape']];
// what a person sees of a control: its box clipped by every ancestor that clips (a scrolling column shows part of it)
const AUDIT=(ins)=>{const W=innerWidth,H=innerHeight,out=[];
  const sT=ins.top,sB=ins.bottom,sL=ins.left,sR=ins.right;   // the bars as the phone has them (never read back from the page: a page that ignores them would pass)
  // studio's sheet on a phone is parked below the screen until the menu button opens it: its controls are not on screen
  const aside=document.querySelector('aside'),ar=aside&&aside.getBoundingClientRect(),closedSheet=e=>!!ar&&ar.top>=H-1&&aside.contains(e);
  const splash=document.getElementById('splash'),splashUp=!!splash&&!splash.classList.contains('gone')&&splash.checkVisibility();   // the doors cover the rooms
  const name=e=>e.id||(typeof e.className==='string'&&e.className.split(' ')[0])||e.tagName;
  const seen=e=>{let r=e.getBoundingClientRect(),L=r.left,T=r.top,R=r.right,B=r.bottom;
    for(let a=e.parentElement;a&&a!==document.body;a=a.parentElement){const cs=getComputedStyle(a);
      if(cs.overflowX!=='visible'||cs.overflowY!=='visible'){const q=a.getBoundingClientRect();if(cs.overflowY!=='visible'){T=Math.max(T,q.top);B=Math.min(B,q.bottom);}if(cs.overflowX!=='visible'){L=Math.max(L,q.left);R=Math.min(R,q.right);}}}
    return {L,T,R,B,full:r,cut:R-L<r.width-1||B-T<r.height-1};};
  const ctl=[...document.querySelectorAll('button,select,input[type=range],input[type=number],.psBtn')].filter(e=>e.checkVisibility({checkOpacity:true,checkVisibilityCSS:true})&&!closedSheet(e)&&(!splashUp||splash.contains(e))).map(e=>({e,s:seen(e)})).filter(o=>o.s.R-o.s.L>4&&o.s.B-o.s.T>4);
  // a side column that scrolls hides its last buttons below its edge: a child never finds them (the keybed squeezed
  // the Sound column until "random" was gone)
  for(const {e,s} of ctl)if(e.classList.contains('psBtn')&&s.full.height-(s.B-s.T)>4)out.push('CUT '+name(e)+' ('+(e.title||e.textContent||'').trim().slice(0,12)+') '+Math.round(s.full.width-(s.R-s.L))+'x'+Math.round(s.full.height-(s.B-s.T))+' of '+Math.round(s.full.width)+'x'+Math.round(s.full.height));
  for(const {e,s} of ctl){const f=s.full;if(f.left<sL-1||f.right>W-sR+1||f.top<sT-1||f.bottom>H-sB+1)if(!s.cut)out.push('OFF '+name(e)+' ['+Math.round(f.left)+','+Math.round(f.top)+']');}
  for(let i=0;i<ctl.length;i++)for(let j=i+1;j<ctl.length;j++){const a=ctl[i],c=ctl[j];if(a.e.contains(c.e)||c.e.contains(a.e))continue;
    const ix=Math.min(a.s.R,c.s.R)-Math.max(a.s.L,c.s.L),iy=Math.min(a.s.B,c.s.B)-Math.max(a.s.T,c.s.T);
    if(ix>3&&iy>3)out.push('ON '+name(a.e)+' x '+name(c.e)+' ('+Math.round(ix)+'x'+Math.round(iy)+')');}
  const tm=document.querySelector('#triMix svg');if(tm&&tm.checkVisibility()){const m=tm.getBoundingClientRect();
    for(const {e,s} of ctl){if(e.closest('#triMix'))continue;const ix=Math.min(m.right,s.R)-Math.max(m.left,s.L),iy=Math.min(m.bottom,s.B)-Math.max(m.top,s.T);if(ix>3&&iy>3)out.push('ON MIXER '+name(e)+' ('+Math.round(ix)+'x'+Math.round(iy)+')');}}
  return out;};
const NOBARS={top:0,bottom:0,left:0,right:0};
// the tank's rect and every control (or the mixer) that covers more than a sliver of it
const TANKFREE=()=>{const c=document.getElementById('cv').getBoundingClientRect(),h=document.querySelector('header'),on=[];
  for(const e of document.querySelectorAll('button,select,input[type=range],.psBtn,#triMix svg,#kbMap')){if(!e.checkVisibility({checkOpacity:true,checkVisibilityCSS:true}))continue;
    const r=e.getBoundingClientRect(),ix=Math.min(r.right,c.right)-Math.max(r.left,c.left),iy=Math.min(r.bottom,c.bottom)-Math.max(r.top,c.top);
    if(ix>6&&iy>6)on.push((e.id||(typeof e.className==='string'?e.className:e.className.baseVal)||e.tagName).split(' ')[0]||e.tagName+' ('+Math.round(ix)+'x'+Math.round(iy)+')');}
  return {cvH:c.height,hdrB:h&&h.checkVisibility()?h.getBoundingClientRect().bottom:0,on};};
// with the keybed up: what is on the keys (anything but the keys themselves)
const ONKEYS=()=>{const k=document.getElementById('kbMap').getBoundingClientRect(),o=[];
  for(const e of document.querySelectorAll('button,select,input[type=range],.psBtn,#triMix svg')){if(e.closest('#kbMap')||!e.checkVisibility({checkOpacity:true,checkVisibilityCSS:true}))continue;
    const r=e.getBoundingClientRect(),ix=Math.min(r.right,k.right)-Math.max(r.left,k.left),iy=Math.min(r.bottom,k.bottom)-Math.max(r.top,k.top);if(ix>3&&iy>3)o.push((e.id||(typeof e.className==='string'?e.className:e.className.baseVal)||e.tagName).split(' ')[0]||e.tagName);}
  return o;};
const geo=()=>{const h=document.querySelector('header'),c=document.getElementById('cv'),t=document.querySelector('#triMix svg');
  const hr=h&&h.checkVisibility()?h.getBoundingClientRect():null,cr=c.getBoundingClientRect(),tr=t&&t.checkVisibility()?t.getBoundingClientRect():null;
  return {hdr:hr?hr.height:0,cvTop:cr.top,cvH:cr.height,cvBot:cr.bottom,mixTop:tr?tr.top:null,mixL:tr?tr.left:0,mixR:tr?tr.right:0,cvL:cr.left,cvR:cr.right};};
async function page(b,w,h,mode,insets){const ctx=await b.newContext({viewport:{width:w,height:h},deviceScaleFactor:1,hasTouch:true,isMobile:true,serviceWorkers:'block'});
  await ctx.addInitScript(init);
  if(insets)await ctx.route(/index\.html/,async route=>{const r=await route.fetch();let t=await r.text();   // Chromium has no notch: the insets go into the page
    t=t.replace(/env\(\s*safe-area-inset-(top|bottom|left|right)\s*(,[^)]*)?\)/g,(m,s)=>insets[s]+'px');route.fulfill({response:r,body:t,headers:{...r.headers(),'content-type':'text/html'}});});
  const p=await ctx.newPage();const errs=[];p.on('pageerror',e=>errs.push(e.message));
  await p.goto((process.env.SLIME_BASE||'http://127.0.0.1:8765/')+'index.html'+(mode?'?m='+mode:''));await p.waitForTimeout(2600);return {p,ctx,errs};}
(async()=>{const b=await launch();let errsAll=[];
 for(const [w,h,why] of SIZES)for(const mode of ['play','studio']){
   const {p,ctx,errs}=await page(b,w,h,mode);errsAll=errsAll.concat(errs);
   const bad=await p.evaluate(AUDIT,NOBARS),g=await p.evaluate(geo);
   ok(bad.length===0,'1. '+w+'x'+h+' ('+why+') '+mode+': every control whole and on its own'+(bad.length?' -- '+bad.slice(0,6).join(' | '):''));
   if(mode==='play'&&h>w&&g.mixTop!==null&&g.mixL<g.cvR&&g.mixR>g.cvL)
     ok(g.mixTop>=g.cvTop+g.cvH*0.92-1,'2. '+w+'x'+h+' play: the tank ends above the mixer (rim '+Math.round(g.cvTop+g.cvH*0.92)+', mixer from '+Math.round(g.mixTop)+')');
   if(h<w&&h<=500){const t=await p.evaluate(TANKFREE);
     ok(t.cvH>=0.85*(h-t.hdrB)-16,'6. '+w+'x'+h+' '+mode+': the tank as tall as the room allows ('+Math.round(t.cvH)+' px of '+Math.round(h-t.hdrB)+')');
     ok(t.on.length===0,'6. '+w+'x'+h+' '+mode+': nothing on the tank'+(t.on.length?' -- '+t.on.slice(0,5).join(' | '):''));}
   if(mode==='studio'&&h>w&&g.mixTop!==null)ok(g.mixTop>=g.cvBot-2,'6. '+w+'x'+h+' studio: the mixer ends above the tank (tank to '+Math.round(g.cvBot)+', mixer from '+Math.round(g.mixTop)+')');
   const cap=h>w?120:70;ok(g.hdr<=cap,'3. '+w+'x'+h+' '+mode+': the top bar is '+(h>w?'two lines at most':'one line')+' ('+Math.round(g.hdr)+' px, at most '+cap+')');
   await ctx.close();}
 for(const [w,h,ins,why] of [[393,852,{top:59,bottom:34,left:0,right:0},'portrait, Dynamic Island'],[375,812,{top:44,bottom:34,left:0,right:0},'portrait, notch'],[812,375,{top:0,bottom:21,left:44,right:44},'landscape, notch']])
  for(const mode of ['','play','studio','learn']){const {p,ctx,errs}=await page(b,w,h,mode,ins);errsAll=errsAll.concat(errs);
   const bad=(await p.evaluate(AUDIT,ins)).filter(s=>s.startsWith('OFF'));
   ok(bad.length===0,'4. home-screen app '+w+'x'+h+' ('+why+') '+(mode||'doors')+': nothing under the iPhone\'s bars'+(bad.length?' -- '+bad.slice(0,6).join(' | '):''));await ctx.close();}
 for(const mode of ['play','studio']){const {p,ctx,errs}=await page(b,390,664,mode);errsAll=errsAll.concat(errs);
   await p.click('#kbBtn');await p.waitForTimeout(1200);const bad=await p.evaluate(AUDIT,NOBARS);
   ok(bad.length===0,'5. 390x664 '+mode+', keybed up: nothing on the keys, every control whole'+(bad.length?' -- '+bad.slice(0,6).join(' | '):''));await ctx.close();}
 for(const [w,h] of [[734,343],[667,375],[932,430]])for(const mode of ['play','studio']){const {p,ctx,errs}=await page(b,w,h,mode);errsAll=errsAll.concat(errs);
   await p.click('#kbBtn');await p.waitForTimeout(1300);await p.evaluate(()=>{const t=document.getElementById('toast');if(t)t.style.display='none';});   // (the word "tap the keys" is a toast: it goes by itself)
   const bad=await p.evaluate(AUDIT,NOBARS),t=await p.evaluate(TANKFREE),ok2=await p.evaluate(ONKEYS);
   ok(bad.length===0,'7. '+w+'x'+h+' '+mode+', keybed up: every control whole and on its own'+(bad.length?' -- '+bad.slice(0,6).join(' | '):''));
   ok(t.cvH>=120,'7. '+w+'x'+h+' '+mode+', keybed up: the tank keeps a real size ('+Math.round(t.cvH)+' px)');
   ok(t.on.length===0&&ok2.length===0,'7. '+w+'x'+h+' '+mode+', keybed up: nothing on the tank or the keys'+(t.on.length||ok2.length?' -- '+t.on.concat(ok2).slice(0,5).join(' | '):''));await ctx.close();}
 {const {p,ctx,errs}=await page(b,390,664,'studio');errsAll=errsAll.concat(errs);await p.click('#menuBtn');await p.waitForTimeout(1200);
   const bad=await p.evaluate(()=>{const a=document.querySelector('aside').getBoundingClientRect(),o=[];for(const id of ['kbBtn','spaceBtn']){const e=document.getElementById(id);if(!e||!e.checkVisibility())continue;const r=e.getBoundingClientRect();if(r.top<a.bottom&&r.bottom>a.top&&r.left<a.right&&r.right>a.left)o.push(id);}return o;});
   ok(bad.length===0,'5. 390x664 studio, the sheet up: nothing floats on it but its own menu button'+(bad.length?' -- '+bad.join(', '):''));await ctx.close();}
 ok(errsAll.length===0,'no page errors ('+errsAll.slice(0,2).join(' | ')+')');
 await b.close();
 console.log(FAIL.length?'\n'+FAIL.length+' FAIL':'\nphones fit: Safari\'s heights, 320 wide, the iPhone\'s bars, open panels');process.exit(FAIL.length?1:0);})();
