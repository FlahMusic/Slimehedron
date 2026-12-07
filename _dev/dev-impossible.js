// ============================================================================================
//  IMPOSSIBLE SHAPES: the Mobius strip, the Klein bottle, the torus and the Penrose stairs (studio's shape menu,
//  "impossible"; play's 3D shape cycle). What a person sees and hears, measured off the running tank:
//    glue     a ball out through a glued side comes back in through its partner: the Mobius strip's left and right
//             with a half twist (upside down: y mirrored, its up/down speed reversed), the Klein bottle's left and
//             right straight and its top and bottom flipped, the torus straight both ways
//    bars     the Klein bottle's and the torus's notes float inside: a bar rings when a ball hits it from either side
//    stairs   no ball ever stays in the stairwell; the steps climb, a lap is a whole number of octaves, and a step
//             is a Shepard tone: the same octaves (pitch classes and loudness) on the first step of a lap and the
//             first step of the next, so the stairs climb for ever
//    busy     20 s of 9 balls in each, flat and 3D: none ever outside the shape, notes keep coming, the glue is used
//    drawn    3D draws the real surface on the canvas (the GPU tank stands down), different from the flat chart; a tap
//             on the drawing lands on the point of the surface under the finger
//    menu     each is in the shape menu, a song file keeps it
//  SABOTAGE (each must turn it red): SAB=noglue (seams off), SAB=noflip (glue never flips), SAB=onesided (bars struck
//  from one side), SAB=stairwell (balls left in the stairwell), SAB=noshep (one octave a step).
//  Needs a local server on :8765. Run from the project root: node _dev/dev-impossible.js
// ============================================================================================
const {launch}=require('./browser');
const FAIL=[];const ok=(c,m)=>{console.log((c?'  PASS  ':'  FAIL  ')+m);if(!c)FAIL.push(m);};
const URL='http://127.0.0.1:8765/index.html',SAB=process.env.SAB||'';

(async()=>{const b=await launch();
 const open=async(q,vp)=>{const ctx=await b.newContext(vp||{viewport:{width:1280,height:860}});const p=await ctx.newPage();
   const errs=[];p.on('pageerror',e=>{if(!/ServiceWorker/.test(e.message))errs.push(e.message);});
   await p.addInitScript(()=>{for(const k of ['slimehedron-coach','slimehedron-coach-studio','slimehedron-tapped'])try{localStorage.setItem(k,'1');}catch(e){}});
   await p.goto(URL+q);await p.waitForTimeout(900);
   await p.evaluate(sab=>{   // the sabotages: the app's own functions, broken in place
     if(sab==='noglue')window.impSeam=()=>false;
     if(sab==='noflip'){const f=impEdges;window.impEdges=n=>{const E=f(n);if(E._seams)for(const s of E._seams)s.flip=false;return E;};}
     if(sab==='onesided'){const f=impEdges;window.impEdges=n=>{const E=f(n);for(const e of E)e.two=false;return E;};}
     if(sab==='stairwell')window.penOut=()=>{};
     if(sab==='noshep')window.shepPartials=c=>[{c,w:1}];},SAB);
   return {ctx,p,errs};};
 const setShape=(p,sh)=>p.evaluate(sh=>{const s=document.getElementById('shape');s.value=sh;s.dispatchEvent(new Event('change'));return s.value;},sh);

 // ---- 1. the glue, ball by ball (2D: the flat piece) ----
 {const {ctx,p,errs}=await open('?m=studio&view=2d');
  await p.evaluate(()=>setPlaying(false));
  // one ball, aimed through a seam, stepped until it has crossed; where and how does it come back in?
  const cross=(sh,place)=>p.evaluate(([sh,place])=>{const s=document.getElementById('shape');s.value=sh;s.dispatchEvent(new Event('change'));
    S.chaos=0;S.grav=0;const [x0,y0,x1,y1]=edges._box;balls.length=0;spawn(CX,CY);const b=balls[0];b.mute=0;b.tq=1;
    const P={right:[x1-4,y0+(y1-y0)*0.25,4,1.2],top:[x0+(x1-x0)*0.3,y0+4,1.2,-4],left:[x0+4,y0+(y1-y0)*0.3,-4,1]}[place];
    b.x=P[0];b.y=P[1];b.vx=P[2];b.vy=P[3];const before={x:b.x,y:b.y,vx:b.vx,vy:b.vy};
    const _sp=window.ballSpeed;window.ballSpeed=()=>Math.hypot(P[2],P[3]);   // hold its speed for the look
    for(let i=0;i<4;i++)step();window.ballSpeed=_sp;
    return {before,after:{x:b.x,y:b.y,vx:b.vx,vy:b.vy},box:[x0,y0,x1,y1],seamN:b.seamN||0};},[sh,place]);
  {const r=await cross('mobius','right'),[x0,y0,x1,y1]=r.box,my=y0+y1-r.before.y;
   ok(r.seamN===1&&r.after.x<x0+40,'Mobius: out of the right, in on the left (x '+r.before.x.toFixed(0)+' -> '+r.after.x.toFixed(0)+')');
   ok(Math.abs(r.after.y-my)<14,'...upside down: y mirrored ('+r.before.y.toFixed(0)+' -> '+r.after.y.toFixed(0)+', mirror '+my.toFixed(0)+')');
   ok(r.after.vx>0&&r.after.vy<0&&r.before.vy>0,'...still going right, its up/down speed reversed (vy '+r.before.vy.toFixed(1)+' -> '+r.after.vy.toFixed(1)+')');}
  {const r=await cross('klein','top'),[x0,y0,x1,y1]=r.box,mx=x0+x1-r.before.x;
   ok(r.seamN===1&&r.after.y>y1-40,'Klein: out of the top, in at the bottom (y '+r.before.y.toFixed(0)+' -> '+r.after.y.toFixed(0)+')');
   ok(Math.abs(r.after.x-mx)<14&&r.after.vx<0,'...flipped: x mirrored ('+r.before.x.toFixed(0)+' -> '+r.after.x.toFixed(0)+', mirror '+mx.toFixed(0)+'), sideways speed reversed');}
  {const r=await cross('klein','left'),[x0,y0,x1,y1]=r.box;
   ok(r.seamN===1&&r.after.x>x1-40&&Math.abs(r.after.y-r.before.y)<14,'Klein: out of the left, in on the right at the same height (straight)');}
  {const r=await cross('torus','top'),[x0,y0,x1,y1]=r.box;
   ok(r.seamN===1&&r.after.y>y1-40&&Math.abs(r.after.x-r.before.x)<14&&r.after.vx>0,'torus: out of the top, in at the bottom, NOT flipped (x '+r.before.x.toFixed(0)+' -> '+r.after.x.toFixed(0)+')');}
  // ---- 2. the floating bars ring from both sides ----
  const bars=await p.evaluate(()=>{const s=document.getElementById('shape');s.value='klein';s.dispatchEvent(new Event('change'));S.chaos=0;
    const e=edges[0],mx=(e.ax+e.bx)/2,my=(e.ay+e.by)/2,out={};
    for(const side of [1,-1]){balls.length=0;spawn(CX,CY);const b=balls[0];b.mute=0;b.x=mx+e.nx*side*40;b.y=my+e.ny*side*40;b.vx=-e.nx*side*4;b.vy=-e.ny*side*4;
      const _sp=window.ballSpeed;window.ballSpeed=()=>4;for(let i=0;i<20;i++)step();window.ballSpeed=_sp;
      out[side>0?'outside':'inside']=((b.x-e.ax)*e.nx+(b.y-e.ay)*e.ny)*side>0;}
    return out;});
  ok(bars.outside&&bars.inside,'a floating bar bounces a ball back from outside the ring ('+bars.outside+') and from inside it ('+bars.inside+')');
  // ---- 3. the stairs ----
  const st=await p.evaluate(()=>{const s=document.getElementById('shape');s.value='penrose';s.dispatchEvent(new Event('change'));
    const outer=edges.filter(e=>!e.two),S2=edges._steps,lap=centsForDegree(S2)-centsForDegree(0);
    const climbs=outer.every((e,i)=>i===0||e.cents>outer[i-1].cents);
    const pcs=c=>shepPartials(c).map(q=>((Math.round(q.c)%1200)+1200)%1200+':'+q.w.toFixed(2)).sort().join(' ');
    const first=pcs(outer[0].cents),next=pcs(outer[0].cents+lap),mid=pcs(outer[Math.floor(S2/2)].cents);
    const parts=shepPartials(outer[0].cents).length;
    // a ball planted in the stairwell is out on a flight a tick later (unless sabotaged)
    balls.length=0;spawn(CX,CY);const b=balls[0];b.x=CX+6;b.y=CY-4;b.vx=0.3;b.vy=0.2;
    step();const ih=(edges._box[2]-edges._box[0])/2*PEN_IN;return {S2,lap,climbs,first,next,mid,parts,out:Math.abs(b.x-CX)>ih||Math.abs(b.y-CY)>ih,ih};});
  ok(st.S2>=12,'the stairs have a step a note, '+st.S2+' of them');
  ok(st.climbs,'every step is higher than the one before, all the way round');
  ok(st.lap>0&&st.lap%1200===0,'a lap is a whole number of octaves ('+st.lap+' cents)');
  ok(st.parts>=2,'a step sounds as a Shepard tone: '+st.parts+' octaves at once');
  ok(st.first===st.next,'a lap later the first step sounds the same octaves, so the climb never ends ('+st.first+')');
  ok(st.first!==st.mid,'...while halfway round it does not');
  ok(st.out,'a ball dropped in the stairwell is out on a flight a tick later');
  ok(errs.length===0,'no page errors'+(errs.length?': '+errs[0]:''));
  await ctx.close();}

 // ---- 4. busy: 20 s each, flat and 3D, nothing escapes, notes keep coming ----
 for(const view of ['2d','3d']){const {ctx,p,errs}=await open('?m=studio&view='+view);
  for(const sh of ['mobius','klein','torus','penrose']){await setShape(p,sh);
    const r=await p.evaluate(async(sab)=>{S.chaos=0.15;balls.length=0;for(let i=0;i<9;i++)spawn(CX+Math.cos(i*0.7)*90,CY+Math.sin(i*0.7)*30);setPlaying(true);
      let n=0;const t0=trigger;trigger=function(){n++;return t0.apply(this,arguments);};
      const [x0,y0,x1,y1]=edges._box,ih=(x1-x0)/2*PEN_IN;let outside=0,well=0,samples=0;
      if(sab==='stairwell'&&_imp==='penrose')for(const b of balls){b.x=CX+(Math.random()-0.5)*ih;b.y=CY+(Math.random()-0.5)*ih;}
      const iv=setInterval(()=>{const open=edges.some(e=>e.broken);for(const b of balls){if(b.leave)continue;samples++;
        if(!open&&!b._gone&&(b.x<x0-BR||b.x>x1+BR||b.y<y0-BR||b.y>y1+BR))outside++;if(b.x<x0-BR||b.x>x1+BR||b.y<y0-BR||b.y>y1+BR)b._gone=1;
        if(_imp==='penrose'&&Math.abs(b.x-CX)<ih-BR&&Math.abs(b.y-CY)<ih-BR)well++;}},100);
      await new Promise(r=>setTimeout(r,20000));clearInterval(iv);trigger=t0;let seams=0;for(const b of balls)seams+=b.seamN||0;
      const glOn=!!(window.__gl&&window.__gl.api);
      return {n,outside,well,samples,seams,balls:balls.length,imp:_imp,goo3d:goo3D()};},SAB);
    ok(r.imp===sh,'['+view+' '+sh+'] the tank is the '+sh);
    ok(r.outside===0,'['+view+' '+sh+'] 20 s busy: never a ball out of it with every wall whole ('+r.outside+' of '+r.samples+' looks)');
    ok(r.n>=20,'['+view+' '+sh+'] notes keep coming ('+r.n+')');
    if(sh!=='penrose')ok(r.seams>=3,'['+view+' '+sh+'] the balls go through the glue ('+r.seams+' crossings)');
    else ok(r.well===0,'['+view+' '+sh+'] none ever in the stairwell ('+r.well+')');
    ok(!r.goo3d,'['+view+' '+sh+'] the goo is the flat one, drawn on it');}
  ok(errs.length===0,'['+view+'] no page errors'+(errs.length?': '+errs[0]:''));
  await ctx.close();}

 // ---- 5. drawn: the 3D surface on the canvas, a tap lands on it ----
 {const {ctx,p,errs}=await open('?m=studio&view=3d');
  const ink=()=>p.evaluate(()=>{const c=document.getElementById('cv'),x=c.getContext('2d'),d=x.getImageData(0,0,c.width,c.height).data;let n=0;for(let i=3;i<d.length;i+=16)if(d[i]>30)n++;return n;});
  for(const sh of ['mobius','klein','torus','penrose']){await setShape(p,sh);await p.evaluate(()=>{balls.length=0;particles.length=0;setPlaying(false);});await p.waitForTimeout(250);
    const a=await ink();
    const flat=await p.evaluate(()=>{VIEW.d3=false;return 0;});await p.waitForTimeout(250);const f=await ink();await p.evaluate(()=>{VIEW.d3=true;});await p.waitForTimeout(250);
    const sig=await p.evaluate(()=>{const c=document.getElementById('cv'),x=c.getContext('2d'),d=x.getImageData(0,0,c.width,c.height).data;let h=0;for(let i=3;i<d.length;i+=4096)h=(h*31+d[i])|0;return h;});
    ok(a>3000,'['+sh+'] 3D draws the surface on the canvas ('+a+' inked samples)');
    // the same tank drawn flat looks different (the 3D is the surface, not the chart)
    const diff=await p.evaluate(async()=>{const c=document.getElementById('cv'),x=c.getContext('2d');const A=x.getImageData(0,0,c.width,c.height).data.slice();
      VIEW.d3=false;await new Promise(r=>setTimeout(r,250));const B=x.getImageData(0,0,c.width,c.height).data;VIEW.d3=true;let n=0;for(let i=3;i<A.length;i+=16)if(Math.abs(A[i]-B[i])>40)n++;return n;});
    ok(diff>2000,'['+sh+'] ...and it is not the flat chart ('+diff+' samples differ)');
    // a tap where a point of the surface is drawn lands on that point
    const tap=await p.evaluate(()=>{const [x0,y0,x1,y1]=edges._box,pts=[[0.3,0.35],[0.7,0.6],[0.45,0.8],[0.15,0.2],[0.85,0.45]];let worst=0,behind=0;
      for(const [u,v] of pts){let x=x0+(x1-x0)*u,y=y0+(y1-y0)*v;if(_imp==='penrose'){x=x0+(x1-x0)*0.12;y=y0+(y1-y0)*v;}
        const s=tankToScreen(x,y),q=tankPt(s[0],s[1]);if(!q)return {worst:1e9,behind:1};const s2=tankToScreen(q[0],q[1]);
        worst=Math.max(worst,Math.hypot(s2[0]-s[0],s2[1]-s[1]));   // where it landed is drawn under the finger
        const dA=impProj(x,y)[2],dB=impProj(q[0],q[1])[2];if(dB>dA+R*0.08)behind++;}   // ...and is not a hidden point behind the one you see
      return {worst,behind};});
    ok(tap.worst<20&&tap.behind===0,'['+sh+'] a tap on the drawing lands on the surface under the finger (worst '+tap.worst.toFixed(0)+' px on screen, '+tap.behind+' behind)');}
  ok(errs.length===0,'[3d draw] no page errors'+(errs.length?': '+errs[0]:''));
  await ctx.close();}

 // ---- 6. the menu, a song file ----
 {const {ctx,p,errs}=await open('?m=studio&view=3d');
  const m=await p.evaluate(()=>[...document.querySelectorAll('#shape option')].map(o=>o.value));
  ok(['mobius','klein','torus','penrose','star','heart'].every(v=>m.includes(v)),'the shape menu has the Mobius strip, the Klein bottle, the torus, the Penrose stairs, the star and the heart');
  const kept=await p.evaluate(()=>{try{const s=document.getElementById('shape');s.value='klein';s.dispatchEvent(new Event('change'));
    const snap=window._song.snapshot();return window._song.cleanControls(JSON.parse(JSON.stringify(snap.controls))).s.shape;}catch(e){return String(e);}});
  ok(kept==='klein','a song file keeps it, through the loader checks ('+kept+')');
  ok(errs.length===0,'[menu] no page errors'+(errs.length?': '+errs[0]:''));
  await ctx.close();}

 await b.close();
 console.log(FAIL.length?'\n'+FAIL.length+' FAILED':'\nimpossible shapes: glued, struck, climbing, drawn');process.exit(FAIL.length?1:0);})();
