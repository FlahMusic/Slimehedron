// ============================================================================================
//  THE DRAWN TANK (ADR 0021): the page's half of doodle.js. The drawing is the tank: the notes bounce inside it, its long
//  walls are the low notes and its short ones the high (like the bars of a xylophone), and every note is the sound that
//  drawing makes when it is hit there. In 3D it is a drum skin, and the shaking you see is the same modes you hear, slowed
//  down. The hooks in index.html all ask for _imp==='doodle'. A drawing is kept on this device, in a song file and in a link.
// ============================================================================================
const CRAYONS=['#5b46a8','#ff6f9c','#ff9d3d','#ffcf33','#5cc46a','#3fa9e8'];
const doodU=()=>R*DOOD.K;
function doodSD(x,y){const P=DOOD.px,n=P.length;let d=1e9;for(let i=0;i<n;i++)d=Math.min(d,DOODLE.segD(x,y,P[i],P[(i+1)%n]));return DOODLE.inside(x,y,P)?d:-d;}   // how far inside (below 0: outside)
// the same, read off a grid made once: the goo asks for it a thousand times a tick
function doodAt(x,y){const G=DOOD.sd,n=DOOD.sn,s=(n-1)/(2*doodU()),u=Math.max(0,Math.min(n-1.001,(x-CX)*s+(n-1)/2)),v=Math.max(0,Math.min(n-1.001,(y-CY)*s+(n-1)/2)),i=u|0,j=v|0,a=u-i,b=v-j;
  return (G[j*n+i]*(1-a)+G[j*n+i+1]*a)*(1-b)+(G[(j+1)*n+i]*(1-a)+G[(j+1)*n+i+1]*a)*b-Math.max(0,Math.abs(x-CX)-doodU(),Math.abs(y-CY)-doodU());}   // a drawing touches the grid's own edge: past it, how far past counts too
function doodGrad(x,y){const h=4,gx=doodAt(x+h,y)-doodAt(x-h,y),gy=doodAt(x,y+h)-doodAt(x,y-h),l=Math.hypot(gx,gy);
  if(l>1e-6)return [gx/l,gy/l];const dx=DOOD.core[0]-x,dy=DOOD.core[1]-y,m=Math.hypot(dx,dy)||1;return [dx/m,dy/m];}
function doodHold(o){const d=doodAt(o.x,o.y);if(d>=o.r)return;const [nx,ny]=doodGrad(o.x,o.y);o.x+=(o.r-d)*nx;o.y+=(o.r-d)*ny;const vn=o.vx*nx+o.vy*ny;if(vn<0){o.vx-=1.7*vn*nx;o.vy-=1.7*vn*ny;}}
function doodIn(x,y){for(let i=0;i<30;i++){const d=doodSD(x,y);if(d>=BR+1)return [x,y];const [nx,ny]=doodGrad(x,y),m=Math.max(2,BR+2-d);x+=nx*m;y+=ny*m;}return DOOD.core.slice();}
function doodEdges(){const P=DOOD.px,n=P.length,td=totalDegrees()||1,key=S.scale+'|'+S.octs+'|'+DOOD.ver;
  if(DOOD.dk!==key){DOOD.dk=key;const D=wallDegrees(n,td).slice().sort((a,b)=>a-b),len=P.map((a,i)=>{const b=P[(i+1)%n];return [Math.hypot(b[0]-a[0],b[1]-a[1]),i];}).sort((a,b)=>b[0]-a[0]);DOOD.deg=[];len.forEach((l,k)=>{DOOD.deg[l[1]]=D[k];});}
  const E=P.map((a,i)=>{const b=P[(i+1)%n],l=Math.hypot(b[0]-a[0],b[1]-a[1])||1,deg=DOOD.deg[i];
    return {ax:a[0],ay:a[1],bx:b[0],by:b[1],nx:-(b[1]-a[1])/l,ny:(b[0]-a[0])/l,deg,cents:centsForDegree(deg),hue:deg/td,flash:0,broken:false,mx:(a[0]+b[0])/2,my:(a[1]+b[1])/2};});
  E._verts=P;E._area=DOOD.area;E._space='normal';E._solid=null;E._imp='doodle';E._seams=null;E._box=impBox('doodle');return E;}
// ---- the notes in it ----
function doodStep(b,ts){let bi=-1,bd=BR,cx=0,cy=0;const into=DOODLE.inside(b.x,b.y,edges._verts);if(!into)bd=1e9;
  for(let i=0;i<edges.length;i++){const e=edges[i],ex=e.bx-e.ax,ey=e.by-e.ay,t=Math.max(0,Math.min(1,((b.x-e.ax)*ex+(b.y-e.ay)*ey)/(ex*ex+ey*ey||1))),px=e.ax+t*ex,py=e.ay+t*ey,d=Math.hypot(b.x-px,b.y-py);
    if(d<bd){bd=d;bi=i;cx=px;cy=py;}}
  if(bi<0)return;const e=edges[bi];let nx=e.nx,ny=e.ny;if(into&&bd>1e-6){nx=(b.x-cx)/bd;ny=(b.y-cy)/bd;}   // off a corner that pokes in: away from the corner
  const vn=b.vx*nx+b.vy*ny;b.x=cx+nx*(BR+0.01);b.y=cy+ny*(BR+0.01);if(vn>=0)return;
  b.vx-=2*vn*nx;b.vy-=2*vn*ny;jitter(b);offWall(b,-nx,-ny,0);e.flash=1;_splashZ=0.5;
  if(b.mute)b.mute=0;else{const nw=performance.now();if(!b.lastHit||nw-b.lastHit>60){b.lastHit=nw;
    const gd=gooAt(b.x,b.y,b.z),goo=gd>0.3?Math.min(1,0.35+0.65*Math.min(1,(gd-0.3)/0.6)):0,imp=Math.min(1,Math.abs(vn)/(ts||1));
    _hitPan=(b.x-CX)/stageHalfW();DOOD.wall=bi;doodShake(cx+nx*18,cy+ny*18,imp*(1-goo*0.5));trigger(e.cents,imp*(1-goo*0.45),goo);}}
  splash(b.x,b.y,nx,ny,e.hue);}
function doodTicks(b){let best=Infinity;for(const e of edges){const d=(b.x-e.ax)*e.nx+(b.y-e.ay)*e.ny,vn=b.vx*e.nx+b.vy*e.ny;if(vn>=-1e-6||d<BR)continue;const t=(d-BR)/-vn;if(t>=best)continue;
    const ex=e.bx-e.ax,ey=e.by-e.ay,u=((b.x+b.vx*t-e.ax)*ex+(b.y+b.vy*t-e.ay)*ey)/(ex*ex+ey*ey||1);if(u>=-0.05&&u<=1.05){best=t;_hw=e.cents;}}return best;}
// ---- the sound ----
function doodVoice(){const D=DOOD.rings;if(!D||!D.length||!AC)return null;const i=DOOD.wall>=0&&DOOD.wall<D.length?DOOD.wall:DOOD.belly;let q=DOOD.buf[i];
  if(!q||q.ac!==AC){const a=AC.createBuffer(1,D[i].length,44100);a.copyToChannel(D[i],0);q=DOOD.buf[i]={ac:AC,a};}return q.a;}
// one drawing is worked out at a time and only the newest sketch waits its turn, so quick drawing never queues up; the tank's own
// drawing has its own place and is never dropped; the last answer is kept
const DW={w:null,busy:null,next:null,tank:null,key:'',D:null,rings:null};
function doodAsk(poly,cb,tank){const key=JSON.stringify(poly);if(key===DW.key){setTimeout(()=>cb(DW.D,DW.rings),0);return;}
  if(DW.busy&&DW.busy.key===key){DW.busy.cbs.push(cb);return;}
  const at=tank?'tank':'next';if(DW[at]&&DW[at].key===key)DW[at].cbs.push(cb);else DW[at]={key,poly,cbs:[cb]};doodRun();}
function doodDone(D,rings){const j=DW.busy;DW.busy=null;if(j){DW.key=j.key;DW.D=D;DW.rings=rings;}doodRun();if(j)j.cbs.forEach(f=>f(D,rings));}
function doodRun(){if(DW.busy||!(DW.tank||DW.next))return;const j=DW.busy=DW.tank||DW.next;if(j===DW.tank)DW.tank=null;else DW.next=null;
  const own=()=>setTimeout(()=>{const D=DOODLE.solve(j.poly);doodDone(D,D?DOODLE.spots(j.poly).map(p=>DOODLE.ring(D,p[0],p[1],44100)):null);},0);   // no worker here: on the page
  if(DW.w===false){own();return;}
  try{if(!DW.w){DW.w=new Worker('doodle.js');DW.w.onmessage=e=>doodDone(e.data.D,e.data.rings);}
    DW.w.onerror=()=>{DW.w=false;if(DW.busy===j)own();};DW.w.postMessage({poly:j.poly});}catch(e){DW.w=false;own();}}
// ---- the shake: the same modes, slow enough to see ----
const SHAKE={q:new Float64Array(16),v:new Float64Array(16),H:null,last:0,turn:0,rot:0};
function doodShake(x,y,imp){const D=DOOD.D;if(!D||_reduced)return;const u=(x-CX)/doodU(),w=(y-CY)/doodU();for(let m=0;m<D.ratio.length;m++)SHAKE.v[m]+=DOODLE.at(D,m,u,w)*(0.25+imp)*0.55/Math.sqrt(D.ratio[m]);}
function shakeStep(dt){const D=DOOD.D,g=D?D.g:0;if(!D){SHAKE.H=null;return;}if(!SHAKE.H||SHAKE.H.length!==g*g)SHAKE.H=new Float32Array(g*g);let any=0;
  for(let m=0;m<D.ratio.length;m++){const w=2*Math.PI*1.5*D.ratio[m],k=Math.exp(-dt*(1.3+0.5*D.ratio[m])),c=Math.cos(w*dt),s=Math.sin(w*dt),q=SHAKE.q[m],v=SHAKE.v[m];SHAKE.q[m]=Math.max(-1.6,Math.min(1.6,k*(q*c+v*s)));SHAKE.v[m]=Math.max(-1.6,Math.min(1.6,k*(v*c-q*s)));any=Math.max(any,Math.abs(SHAKE.q[m]));}
  const H=SHAKE.H;SHAKE.on=any>=0.004;H.fill(0);if(!SHAKE.on)return;for(let m=0;m<D.ratio.length;m++){const a=SHAKE.q[m];if(Math.abs(a)<0.003)continue;const f=D.phi[m];for(let i=0;i<H.length;i++)H[i]+=a*f[i];}}
function doodH(x,y){const D=DOOD.D,H=SHAKE.H;if(!D||!H)return 0;const s=1/(doodU()*D.h),u=Math.max(0,Math.min(D.n-1e-6,(x-CX)*s+D.n/2)),v=Math.max(0,Math.min(D.n-1e-6,(y-CY)*s+D.n/2)),i=u|0,j=v|0,a=u-i,b=v-j,g=D.g;
  return (H[j*g+i]*(1-a)+H[j*g+i+1]*a)*(1-b)+(H[(j+1)*g+i]*(1-a)+H[(j+1)*g+i+1]*a)*b;}
// ---- the picture ----
const DV={ca:1,sa:0,ct:1,st:0,asp:1,d3:false},SKIN_H=26;
function doodProj(x,y,h){const X=x-CX,Y=y-CY,x1=X*DV.ca-Y*DV.sa,y1=X*DV.sa+Y*DV.ca,z=-y1*DV.st-(h||0)*DV.ct,f=CAM/(CAM+z);return [CX+x1*f,CY+(y1*DV.ct-(h||0)*DV.st+(DV.d3?-14:0))*f*DV.asp,z,f];}
function doodPick(sx,sy){const s=(sy-CY)/DV.asp,y1=(s+(DV.d3?14:0))*CAM/(DV.ct*CAM+s*DV.st),f=CAM/(CAM-y1*DV.st),x1=(sx-CX)/f;return [CX+x1*DV.ca+y1*DV.sa,CY-x1*DV.sa+y1*DV.ca];}
function drawDood(d3){const now=performance.now(),dt=Math.min(0.1,(now-(SHAKE.last||now))/1000);SHAKE.last=now;shakeStep(dt);
  // a flick whirls it; left alone it comes back upright, so a cat is a cat again. In play the tank's own slow turn is left out
  if(d3&&(SPINU.drag||SPINU.w)){SHAKE.turn+=(SPINU.u||0)*dt*60;}else{SHAKE.turn=Math.atan2(Math.sin(SHAKE.turn),Math.cos(SHAKE.turn))*Math.pow(0.02,dt);}
  if(!_reduced&&S.playing)IMPV.a+=dt*0.55;
  const A=d3?SHAKE.turn+0.13*Math.sin(IMPV.a):0,T=d3?0.66:0;Object.assign(DV,{d3,ca:Math.cos(A),sa:Math.sin(A),ct:Math.cos(T),st:Math.sin(T),asp:d3?impAsp():1});
  if(particles.length&&(++mFrame%10===0||!mMask))measureFill();
  const ph=now*0.000012,P=DOOD.px,n=P.length,path=(h,L)=>{ctx.beginPath();for(let i=0;i<n;i++){const q=doodProj(P[i][0],P[i][1],h);i?ctx.lineTo(q[0],q[1]):ctx.moveTo(q[0],q[1]);}ctx.closePath();};
  ctx.save();ctx.lineJoin=ctx.lineCap='round';
  if(d3){path(-SKIN_H);ctx.fillStyle='rgba(70,50,130,.16)';ctx.fill();   // the drum's body: its far side, then its near walls in their own colours
    edges.map(e=>[e,(-e.nx*DV.sa-e.ny*DV.ca)]).filter(q=>q[1]>0).forEach(([e,k])=>{const a=doodProj(e.ax,e.ay,0),b=doodProj(e.bx,e.by,0),c=doodProj(e.bx,e.by,-SKIN_H),d=doodProj(e.ax,e.ay,-SKIN_H);
      ctx.beginPath();ctx.moveTo(a[0],a[1]);ctx.lineTo(b[0],b[1]);ctx.lineTo(c[0],c[1]);ctx.lineTo(d[0],d[1]);ctx.closePath();ctx.fillStyle=aurora(e.hue+ph,70-16*k+20*(e.flash||0),0.85);ctx.fill();});}
  ctx.save();path(0);ctx.clip();ctx.fillStyle='rgba(255,255,255,.72)';ctx.fillRect(0,0,W,H);
  const D=DOOD.D,Hh=SHAKE.H;
  const flat=()=>{const o=doodProj(CX,CY,0),a=doodProj(CX+100,CY,0),b=doodProj(CX,CY+100,0),A=(a[0]-o[0])/100,B=(a[1]-o[1])/100,c=(b[0]-o[0])/100,d=(b[1]-o[1])/100;ctx.transform(A,B,c,d,o[0]-A*CX-c*CY,o[1]-B*CX-d*CY);};
  if(D&&Hh&&SHAKE.on){const g=D.g;let k=SHAKE.cv;if(!k||k.width!==g){k=SHAKE.cv=document.createElement('canvas');k.width=k.height=g;SHAKE.im=k.getContext('2d').createImageData(g,g);}
    // up is pink, down is blue, and the light comes from the top: the still lines between are where the skin does not move (Chladni's figures)
    const px=SHAKE.im.data;for(let i=0;i<g*g;i++){const h=Hh[i],sl=i>=g?Math.max(-55,Math.min(70,(h-Hh[i-g])*300)):0,a=Math.min(1,Math.abs(h)*1.5),u=h>0;px[4*i]=(u?255:70)+sl;px[4*i+1]=(u?96:170)+sl;px[4*i+2]=(u?170:255)+sl;px[4*i+3]=225*Math.min(1,a+Math.min(0.35,Math.abs(sl)/200));}
    k.getContext('2d').putImageData(SHAKE.im,0,0);const U=doodU(),q=U*D.h;ctx.save();flat();ctx.imageSmoothingEnabled=true;ctx.imageSmoothingQuality='high';ctx.drawImage(k,CX-U-q/2,CY-U-q/2,q*g,q*g);ctx.restore();}
  ctx.save();flat();drawParticles();ctx.restore();
  // the drawing itself, on the skin: it shakes with it
  for(const s of DOOD.strokes){ctx.beginPath();s.p.forEach((q,i)=>{const x=CX+q[0]*doodU(),y=CY+q[1]*doodU(),r=doodProj(x,y,d3?doodH(x,y)*30:0);i?ctx.lineTo(r[0],r[1]):ctx.moveTo(r[0],r[1]);});if(s.p.length<2){const q=s.p[0],r=doodProj(CX+q[0]*doodU(),CY+q[1]*doodU(),0);ctx.lineTo(r[0]+0.1,r[1]);}
    ctx.strokeStyle=CRAYONS[s.c]||CRAYONS[0];ctx.globalAlpha=0.32;ctx.lineWidth=13;ctx.stroke();ctx.globalAlpha=0.75;ctx.lineWidth=7;ctx.stroke();}
  ctx.globalAlpha=1;ctx.restore();
  for(const e of edges){const f=Math.min(1,(e.flash||0)*1.4),a=doodProj(e.ax,e.ay,0),b=doodProj(e.bx,e.by,0);ctx.strokeStyle=glassTint(e.hue+ph,f+formGlow*0.5,0.95,1);ctx.lineWidth=6+f*7;ctx.shadowBlur=f>0.02?18*f:0;ctx.shadowColor=aurora(e.hue+ph,72);ctx.beginPath();ctx.moveTo(a[0],a[1]);ctx.lineTo(b[0],b[1]);ctx.stroke();}
  ctx.shadowBlur=0;
  for(const b of balls){let x=lerpX(b),y=lerpY(b);if(b.px!=null&&Math.hypot(b.x-b.px,b.y-b.py)>BR*2.2){x=b.x;y=b.y;}const h=d3?doodH(x,y)*30:0,s=doodProj(x,y,h),p=doodProj(x,y,h+(d3?BR:0)),r=BR*1.25*p[3]*(b.melt==null?1:Math.max(0,b.melt)),r2=r*2.2;
    if(d3){ctx.fillStyle='rgba(60,40,110,.2)';ctx.beginPath();ctx.ellipse(s[0],s[1],r,r*0.55*DV.asp,0,0,7);ctx.fill();}ctx.drawImage(ballSprite(Math.round(b.hue*360),false),p[0]-r2,p[1]-r2*DV.asp,r2*2,r2*2*DV.asp);}
  ctx.restore();}
// ---- a drawing comes in: from the paper, this device, a song or a link ----
// what is kept: {s:[[crayon, x,y,x,y...]...], own}. Whole numbers -1000..1000, at most 24 lines and 700 points
function doodPack(st){let left=700;const all=st.flatMap(s=>s.p);if(!all.length)return null;let a=1e9,b=1e9,c=-1e9,d=-1e9;for(const p of all){a=Math.min(a,p[0]);b=Math.min(b,p[1]);c=Math.max(c,p[0]);d=Math.max(d,p[1]);}const k=2000/(Math.max(c-a,d-b)||1);
  return st.slice(0,24).map(s=>{let p=s.p.map(q=>[Math.round((q[0]-(a+c)/2)*k),Math.round((q[1]-(b+d)/2)*k)]);p=DOODLE.thin(p,5);const room=Math.min(left,160);if(p.length>room){const m=p.length;p=room<2?[]:Array.from({length:room},(_,i)=>p[Math.round(i*(m-1)/(room-1))]);}left-=p.length;return [s.c].concat(p.flat());}).filter(s=>s.length>2);}
function doodClean(o){if(!o||typeof o!=='object'||!Array.isArray(o.s)||o.s.length>24)return null;let n=0;const s=[];for(const r of o.s){if(!Array.isArray(r)||r.length<3||r.length>321||r.length%2===0||!r.every(v=>Number.isInteger(v)&&Math.abs(v)<=1001))return null;n+=r.length;if(r[0]<0||r[0]>=CRAYONS.length)return null;s.push(r.slice());}
  return s.length&&n<1500?{s,own:o.own===true}:null;}
// the notes changed under the same name: what was worked out from the old ones (the walls' notes, the home chord) goes
function doodScale(c){SCALES.doodle={n:'your drawing',c};DOOD.dk='';delete _CHORDC.doodle;SING.key='';}
const doodRead=s=>s.map(r=>({c:r[0],p:Array.from({length:(r.length-1)/2},(_,i)=>[r[1+2*i],r[2+2*i]])}));
function doodTake(o,done){o=doodClean(o);if(!o)return false;const key=JSON.stringify(o);if(key===DOOD.key&&DOOD.poly){if(done)DOOD.D?done():DOOD.wait.push(done);return true;}
  const st=doodRead(o.s),G=DOODLE.outline(st.map(s=>s.p));if(!G)return false;const U=doodU();
  DOOD.key=key;DOOD.kept=o;DOOD.poly=G.poly;DOOD.strokes=st.map(s=>({c:s.c,p:s.p.map(G.map)}));DOOD.px=G.poly.map(p=>[CX+p[0]*U,CY+p[1]*U]);DOOD.area=Math.abs(DOODLE.area(DOOD.px));DOOD.ver=(DOOD.ver||0)+1;DOOD.D=DOOD.rings=null;DOOD.buf=[];DOOD.wall=-1;DOOD.wait=done?[done]:[];
  let best=-1,big=0;DOOD.poly.forEach((a,i)=>{const b=DOOD.poly[(i+1)%DOOD.poly.length],l=Math.hypot(b[0]-a[0],b[1]-a[1]);if(l>big){big=l;DOOD.belly=i;}});
  const n=DOOD.sn=73,sd=DOOD.sd=new Float32Array(n*n);for(let j=0;j<n;j++)for(let i=0;i<n;i++){const x=CX+(i/(n-1)*2-1)*U,y=CY+(j/(n-1)*2-1)*U,d=doodSD(x,y);sd[j*n+i]=d;if(d>best){best=d;DOOD.core=[x,y];}}
  SHAKE.q.fill(0);SHAKE.v.fill(0);SHAKE.H=null;const ver=DOOD.ver;
  doodAsk(G.poly,(D,rings)=>{if(ver!==DOOD.ver)return;DOOD.D=D;DOOD.rings=rings;if(D){doodScale(DOODLE.scale(D));if(S.scale==='doodle'){rebuild();updateScaleNote();}}const w=DOOD.wait;DOOD.wait=[];w.forEach(f=>f());},true);
  if(!SCALES.doodle)doodScale(SCALES.pentaMaj.c.slice());
  for(const id of ['scale','scaleTop']){const e=$(id);if(e&&![...e.options].some(q=>q.value==='doodle'))e.add(new Option('your drawing','doodle'));}
  const sh=$('shape');if(![...sh.options].some(q=>q.value==='doodle'))sh.add(new Option('✎ your drawing','doodle'),0);
  try{localStorage.setItem('slimehedron-doodle',key);}catch(e){}
  if(String(S.shape)==='doodle'){rebuild();balls.length=0;particles=[];measuredFill=0;}return true;}
// at boot, before the saved controls come back (its shape and its scale have to be on the menus by then). Two places on the device:
// the drawing in the tank, whoever made it, and the last one made on this paper: a friend's link never writes over yours
function doodBoot(){if(!window.DOODLE)return;try{const g=k=>JSON.parse(localStorage.getItem(k)||'null'),s=(g('slimehedron2')||{}).s||{},v=g('slimehedron-vibe')||{},on=s.shape==='doodle'||s.scale==='doodle'||v.ws==='doodle';
  const o=(on&&g('slimehedron-doodle'))||g('slimehedron-doodle-mine')||g('slimehedron-doodle');if(o)doodTake(o);}catch(e){}}
window._doodSong=()=>(String(S.shape)==='doodle'||S.scale==='doodle')&&DOOD.kept?{draw:DOOD.kept}:{};
// ---- the paper ----
function doodPaper(){try{if(!window.DOODLE)return;
  const PEN='<svg viewBox="0 0 24 24" width="22" height="22" aria-hidden="true"><path d="M4 20l1.2-4.6L15.8 4.8a1.6 1.6 0 0 1 2.3 0l1.1 1.1a1.6 1.6 0 0 1 0 2.3L8.6 18.8z" fill="#ffcf33" stroke="#5a4f78" stroke-width="1.8" stroke-linejoin="round"/><path d="M4 20l1.2-4.6 3.4 3.4z" fill="#ff6f9c" stroke="#5a4f78" stroke-width="1.8" stroke-linejoin="round"/></svg>';
  const btn=document.createElement('button');btn.type='button';btn.id='doodBtn';btn.className='btn';btn.title='draw your own shape and play it';btn.innerHTML=PEN+'<span>draw</span>';
  const place=()=>{const c=document.body.classList,to=c.contains('mode-play')?$('notesSlot'):c.contains('vibes')?$('vibeCard'):$('shape').closest('.card');if(to&&btn.parentNode!==to){to.appendChild(btn);if(window._notesSlot)window._notesSlot.place();}};
  place();new MutationObserver(place).observe(document.body,{attributes:true,attributeFilter:['class']});
  const sh=document.createElement('div');sh.id='doodSheet';sh.hidden=true;sh.setAttribute('role','dialog');sh.setAttribute('aria-modal','true');sh.setAttribute('aria-label','draw a shape to play');
  sh.innerHTML='<div class="ddTop"><button type="button" class="btn ddX" aria-label="close">×</button><b>draw anything</b><button type="button" class="btn ddNew">clear</button><button type="button" class="btn ddUndo">undo</button></div><div class="ddPaper"><canvas width="900" height="900" tabindex="-1" role="img" aria-label="paper: draw with a finger or a mouse"></canvas><p class="ddHint">draw a cat, a star, your name, a mess</p></div>'+
    '<div class="ddPens" role="group" aria-label="crayons">'+['purple','pink','orange','yellow','green','blue'].map((n,i)=>'<button type="button" data-c="'+i+'" aria-label="'+n+'" aria-pressed="'+(i===0)+'" style="--c:'+CRAYONS[i]+'"></button>').join('')+'</div>'+
    '<div class="ddGo"><label><input type="checkbox" id="ddOwn"> <span>use its own notes</span></label><button type="button" class="btn ddPlay" disabled>play it</button></div>';
  document.body.appendChild(sh);
  const c=sh.querySelector('canvas'),g=c.getContext('2d'),hint=sh.querySelector('.ddHint'),go=sh.querySelector('.ddPlay'),own=$('ddOwn');let st=[],cur=null,pen=0,glow=0,poly=null,raf=0,tok=0;
  function paint(){raf=0;g.clearRect(0,0,900,900);const k=Math.max(0,1-(performance.now()-glow)/700);
    if(poly){g.beginPath();poly.forEach((p,i)=>i?g.lineTo(p[0],p[1]):g.moveTo(p[0],p[1]));g.closePath();g.fillStyle='rgba(120,200,255,'+(0.13+0.3*k)+')';g.fill();}
    g.lineJoin=g.lineCap='round';for(const s of st){g.beginPath();s.p.forEach((p,i)=>i?g.lineTo(p[0],p[1]):g.moveTo(p[0],p[1]));if(s.p.length<2)g.lineTo(s.p[0][0]+0.1,s.p[0][1]);g.strokeStyle=CRAYONS[s.c];g.globalAlpha=0.35;g.lineWidth=30;g.stroke();g.globalAlpha=0.85;g.lineWidth=17;g.stroke();g.globalAlpha=1;}
    if(k>0&&!_reduced)ask();}
  const ask=()=>{if(!raf)raf=requestAnimationFrame(paint);};
  // each time the crayon lifts, the drawing so far is hit once: you hear it change as you draw
  function hear(){const s=doodPack(st),me=++tok;hint.hidden=st.length>0;poly=null;go.disabled=true;if(!s||!s.length){ask();return;}const L=doodRead(s),G=DOODLE.outline(L.map(q=>q.p));if(!G||L.flatMap(q=>q.p).length<3){ask();return;}
    let a=1e9,b=1e9,d=-1e9,e=-1e9;for(const p of st.flatMap(q=>q.p)){a=Math.min(a,p[0]);b=Math.min(b,p[1]);d=Math.max(d,p[0]);e=Math.max(e,p[1]);}const o=G.map([0,0]),u=G.map([1000,0])[0]-o[0],k=Math.max(d-a,e-b)/2000*1000/u;
    poly=G.poly.map(p=>[(p[0]-o[0])*k+(a+d)/2,(p[1]-o[1])*k+(b+e)/2]);go.disabled=false;glow=performance.now();ask();
    doodAsk(G.poly,(D,R0)=>{if(me!==tok||sh.hidden||!R0||!AC)return;const w=R0[Math.floor(Math.random()*R0.length)],q=AC.createBuffer(1,w.length,44100);q.copyToChannel(w,0);const n=AC.createBufferSource(),v=AC.createGain();n.buffer=q;v.gain.value=0.3;n.connect(v);v.connect(melBus||master);n.start();sh.dataset.heard=(+sh.dataset.heard||0)+1;});}
  const at=e=>{const r=c.getBoundingClientRect();return [Math.max(12,Math.min(888,(e.clientX-r.left)*900/r.width)),Math.max(12,Math.min(888,(e.clientY-r.top)*900/r.height))];};
  c.addEventListener('pointerdown',e=>{if(cur||st.length>=24)return;initAudio();if(AC&&AC.state==='suspended')AC.resume();e.preventDefault();c.focus({preventScroll:true});cur={id:e.pointerId,s:{c:pen,p:[at(e)]}};st.push(cur.s);try{c.setPointerCapture(e.pointerId);}catch(x){}hint.hidden=true;ask();});
  c.addEventListener('pointermove',e=>{if(!cur||e.pointerId!==cur.id)return;for(const v of (e.getCoalescedEvents&&e.getCoalescedEvents().length?e.getCoalescedEvents():[e])){const p=at(v),q=cur.s.p[cur.s.p.length-1];if(Math.hypot(p[0]-q[0],p[1]-q[1])>4)cur.s.p.push(p);}ask();});
  const up=e=>{if(cur&&e.pointerId===cur.id){cur=null;hear();}};c.addEventListener('pointerup',up);c.addEventListener('pointercancel',up);c.addEventListener('lostpointercapture',up);
  const back=[];
  function open(){let was=null;try{was=doodClean(JSON.parse(localStorage.getItem('slimehedron-doodle-mine')||'null'));}catch(e){}if(String(S.shape)==='doodle'&&DOOD.kept)was=DOOD.kept;   // the tank's drawing, whoever's it is; else your last one
    st=was?doodRead(was.s).map(s=>({c:s.c,p:s.p.map(p=>[450+p[0]*0.38,450+p[1]*0.38])})):[];own.checked=S.scale==='doodle';sh.hidden=false;cur=null;[...document.body.children].forEach(e=>{if(e!==sh&&!e.inert&&e.tagName!=='SCRIPT'){e.inert=true;back.push(e);}});hear();sh.querySelector('.ddX').focus();}
  function close(){sh.hidden=true;tok++;back.splice(0).forEach(e=>{e.inert=false;});btn.focus();}
  function play(){const s=doodPack(st);if(!s)return;const mine=own.checked;
    if(!doodTake({s,own:mine},()=>{const e=$('scale');if(mine||S.scale==='doodle'){e.value=mine?'doodle':'major';e.dispatchEvent(new Event('change'));}}))return;
    try{localStorage.setItem('slimehedron-doodle-mine',DOOD.key);}catch(e){}
    close();const e=$('shape');e.value='doodle';e.dispatchEvent(new Event('change'));if(window._tapInviteDone)window._tapInviteDone();
    initAudio();if(!S.playing)setPlaying(true);formGlow=1;DOOD.wait.push(()=>{for(let i=0;i<3;i++)setTimeout(()=>{if(_imp==='doodle')LAB.strike(Math.floor(edges.length*i/3));},i*170);const [x,y]=DOOD.core;if(_imp==='doodle'&&!balls.length){spawn(x-8,y);spawn(x+8,y);}});if(DOOD.D){const w=DOOD.wait;DOOD.wait=[];w.forEach(f=>f());}}
  btn.addEventListener('click',open);sh.querySelector('.ddX').addEventListener('click',close);go.addEventListener('click',play);
  sh.querySelector('.ddUndo').addEventListener('click',()=>{st.pop();hear();});
  sh.querySelector('.ddPens').addEventListener('click',e=>{const b=e.target.closest('[data-c]');if(!b)return;pen=+b.dataset.c;sh.querySelectorAll('[data-c]').forEach(q=>q.setAttribute('aria-pressed',String(q===b)));});
  sh.querySelector('.ddNew').addEventListener('click',()=>{st=[];hear();});
  // while the paper is open every key is the paper's, wherever the focus is: nothing behind it plays, stops or is undone
  addEventListener('keydown',e=>{if(sh.hidden)return;e.stopImmediatePropagation();if(e.key==='Escape'){e.preventDefault();close();}else if((e.ctrlKey||e.metaKey)&&e.key.toLowerCase()==='z'){e.preventDefault();st.pop();hear();}},true);
  window._dood={open,close,play,sheet:sh};
}catch(e){console.warn('drawing skipped:',e);}}
