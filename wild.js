// ============================================================================================
//  SLIMEHEDRON WILD (ADR 0025): the plugin's 2026-12-28 life, on the site, beside the normal version so the two can be compared.
//  Loaded only by ?wild (wild.html goes there). It wraps the app's own functions from outside: without it index.html is the
//  normal version. The jelly itself (rings, soap colours, glow) is in tank3d.js, behind window.WILD.
// ============================================================================================
(function(){
const W=window.WILD,calm=matchMedia('(prefers-reduced-motion:reduce)');
document.title='Slimehedron WILD';document.body.classList.add('wild');
const css=document.createElement('style');css.textContent=`
#triMixBar>#triMix{display:none}
#triMixBar>#pals{display:grid!important;grid-template-columns:repeat(2,var(--pal));gap:2px 6px;--pal:92px}
.pal{position:relative;width:var(--pal);height:calc(var(--pal)*.92);min-height:0;padding:0;border:0;background:none;box-shadow:none;cursor:grab;touch-action:none;display:flex;flex-direction:column;align-items:center;justify-content:flex-end;-webkit-user-select:none;user-select:none;-webkit-touch-callout:none}
.pal::before,.pal::after{content:none}
.pal img{height:calc(var(--pal)*.62);max-width:calc(var(--pal)*.9);object-fit:contain;pointer-events:none;transform-origin:50% 100%;transform:translateY(var(--y,0px)) scale(var(--sx,1),var(--sy,1));filter:drop-shadow(0 4px 4px rgba(54,36,104,.25));transition:filter .3s,opacity .3s}
.pal span{font:700 12px/18px Quicksand,system-ui,sans-serif;padding:0 9px;border-radius:999px;background:rgba(255,255,255,.88);color:var(--ink);pointer-events:none}
.pal.off img{opacity:.5;filter:grayscale(.75);--sx:1.12!important;--sy:.72!important}
.pal.off b{display:block}
.pal b{display:none;position:absolute;top:2px;right:8px;font:700 14px Quicksand,system-ui,sans-serif;color:var(--ink);pointer-events:none}
.pal:focus-visible{outline:3px solid #2a6fd6;outline-offset:2px;border-radius:18px}
#palGhost{position:fixed;z-index:9999;height:76px;margin:-52px 0 0 -38px;pointer-events:none;filter:drop-shadow(0 12px 10px rgba(54,36,104,.35))}
#palSay{position:fixed;z-index:9998;max-width:210px;padding:9px 13px;border-radius:16px;background:rgba(255,255,255,.95);color:var(--ink);font:700 14px/1.3 Quicksand,system-ui,sans-serif;box-shadow:0 6px 18px rgba(54,36,104,.22);pointer-events:none}
.wildTag{display:inline-flex;align-items:center;gap:8px;margin:0 auto;padding:0 16px;min-height:44px;border-radius:999px;border:1px solid #fff;background:linear-gradient(#ffd6f0,#ff9fd2 48%,#ff86c6 52%,#ffb7e0);color:#4a1238;font:800 14px Quicksand,system-ui,sans-serif;text-decoration:none;box-shadow:0 4px 12px rgba(200,60,140,.3)}
#kbMap{touch-action:none}
@media (max-width:1100px){#triMixBar>#pals{--pal:76px}}
@media (max-width:820px){#triMixBar>#pals{--pal:62px;gap:2px;grid-template-columns:repeat(4,var(--pal))}}
@media (max-height:500px) and (orientation:landscape){#triMixBar>#pals{--pal:52px;grid-template-columns:repeat(2,var(--pal));gap:0 2px}.pal span{font-size:10px;line-height:13px;padding:0 5px}}
@media (max-height:500px) and (orientation:landscape){body.mode-studio #triMixBar>#pals{grid-template-columns:repeat(4,var(--pal))}}
.mode-learn #pals,body.lab-on #pals{display:none!important}
`;document.head.appendChild(css);

// ---------- the front page says which version this is, and goes back to the other in one tap ----------
function tag(){const m=document.getElementById('modeCards');if(!m||document.querySelector('.wildTag'))return;
  const a=document.createElement('a');a.className='wildTag';a.href=location.pathname.replace(/wild\.html$/,'');a.textContent='WILD version. go to normal';
  const row=document.createElement('div');row.style.cssText='text-align:center;padding:6px 0';row.appendChild(a);m.parentNode.insertBefore(row,m);}
tag();new MutationObserver(tag).observe(document.body,{childList:true,subtree:true});

// ---------- THE LIFE IN THE TANK: rings, sparks, a wall that shakes like a string, trails ----------
const L={fl:new WeakMap(),sf:[],dir:new WeakMap(),trail:new WeakMap(),bits:[],str:[],last:0};W.life=L;
const hue=t=>{try{return auroraHue(t);}catch(e){return ((t%1)+1)%1*360;}};
const at=(x,y,z)=>VIEW.d3?P3(x,y,z):[x,y,1];
function hit(b,x,y,z,nx,ny,f,h){
  W.hits.unshift({x:x-CX,y:y-CY,z:(z-0.5)*BOXD,t:performance.now(),f});if(W.hits.length>6)W.hits.pop();
  if(calm.matches)return;const a0=Math.atan2(ny,nx),n=LITE?3:8;
  for(let k=0;k<n&&L.bits.length<140;k++){const a=a0+(Math.random()-.5)*2.2,v=70+170*Math.random();L.bits.push([x,y,z,Math.cos(a)*v,Math.sin(a)*v,.35+.4*Math.random(),h,1.8+2.8*Math.random()]);}}
function turned(){   // the balls that bounced since the last frame (their heading broke), newest place first
  const out=[];for(const b of balls){const v=Math.hypot(b.vx,b.vy)||1,d=[b.vx/v,b.vy/v],o=L.dir.get(b);if(o&&o[0]*d[0]+o[1]*d[1]<.86)out.push(b);L.dir.set(b,d);}return out;}
function near(list,x,y,far){let r=null,q=far*far;for(const b of list){const d=(b.x-x)**2+(b.y-y)**2;if(d<q){q=d;r=b;}}return r;}
function life(){const now=performance.now(),dt=Math.min(.1,(now-(L.last||now))/1000);L.last=now;
  if(fillState!=='fill'||_imp){L.bits.length=L.str.length=0;return;}
  const t=turned(),used=new Set(),flat=!edges._solid&&edges._space!=='curved';
  edges.forEach((e,i)=>{const was=L.sf[i]||0,f=e.flash||0;L.sf[i]=f;if(edges._solid||f<=was+.25||e.broken)return;
    const mx=(e.ax+e.bx)/2,my=(e.ay+e.by)/2,len=Math.hypot(e.bx-e.ax,e.by-e.ay)||1;let b=null,bd=1e9;
    for(const q of t){if(used.has(q))continue;const d=Math.abs((q.x-e.ax)*(e.by-e.ay)-(q.y-e.ay)*(e.bx-e.ax))/len;if(d<60&&d<bd){bd=d;b=q;}}
    if(b)used.add(b);const x=b?b.x:mx,y=b?b.y:my,nx=CX-mx,ny=CY-my;
    hit(b,x,y,b&&b.z!=null?b.z:.5,nx,ny,Math.min(1,f),hue(e.hue));
    if(flat&&!calm.matches){const o=L.str.find(s=>s.i===i);if(o){o.t=now;o.a=1;}else L.str.push({i,t:now,a:1});}});
  L.sf.length=edges.length;
  if(edges._solid)for(const b of t)if(b.lastHit==null||true)hit(b,b.x,b.y,b.z||0,CX-b.x,CY-b.y,.8,hue(b.hue));
  for(const q of L.bits){q[0]+=q[3]*dt;q[1]+=q[4]*dt;q[4]+=260*dt;q[5]-=dt;}L.bits=L.bits.filter(q=>q[5]>0);
  paint(now);}
function paint(now){ctx.save();ctx.lineCap='round';ctx.lineJoin='round';
  if(!calm.matches)for(const b of balls){let T=L.trail.get(b);if(!T)L.trail.set(b,T=[]);const x=lerpX(b),y=lerpY(b),z=lerpZ(b)||0,p=T[T.length-1];
    if(p&&Math.hypot(p[0]-x,p[1]-y)>70)T.length=0;T.push([x,y,z,now]);while(T.length&&now-T[0][3]>260)T.shift();
    if(T.length<3||LITE)continue;const h=Math.round((b.hue||0)*360);
    for(let k=1;k<T.length;k++){const u=k/T.length,a=at(T[k-1][0],T[k-1][1],T[k-1][2]),c=at(T[k][0],T[k][1],T[k][2]);
      ctx.strokeStyle=`hsla(${h},92%,74%,${(.5*u*u).toFixed(3)})`;ctx.lineWidth=17*u*c[2];ctx.beginPath();ctx.moveTo(a[0],a[1]);ctx.lineTo(c[0],c[1]);ctx.stroke();}}
  L.str=L.str.filter(s=>now-s.t<1100&&edges[s.i]&&!edges[s.i].broken);
  for(const s of L.str){const e=edges[s.i],g=(now-s.t)/1000,len=Math.hypot(e.bx-e.ax,e.by-e.ay)||1,mx=CX-(e.ax+e.bx)/2,my=CY-(e.ay+e.by)/2,m=Math.hypot(mx,my)||1;
    const A=Math.min(20,len*.09)*Math.exp(-g*4.2)*Math.sin(g*2*Math.PI*(9+(s.i%5))),al=Math.exp(-g*3.2),h=hue(e.hue);
    for(const z of VIEW.d3?[0,1]:[0]){ctx.beginPath();for(let k=0;k<=14;k++){const u=k/14,w=A*Math.sin(Math.PI*u),p=at(e.ax+(e.bx-e.ax)*u+mx/m*w,e.ay+(e.by-e.ay)*u+my/m*w,z);k?ctx.lineTo(p[0],p[1]):ctx.moveTo(p[0],p[1]);}
      ctx.strokeStyle=`hsla(${h},95%,72%,${(al*(z?.35:.8)).toFixed(3)})`;ctx.lineWidth=z?4:7;ctx.stroke();ctx.strokeStyle=`rgba(255,255,255,${(al*(z?.4:.9)).toFixed(3)})`;ctx.lineWidth=z?1.5:2.6;ctx.stroke();}}
  for(const q of L.bits){const p=at(q[0],q[1],q[2]),k=Math.min(1,q[5]*3);ctx.fillStyle=`hsla(${q[6]|0},95%,80%,${(.95*k).toFixed(2)})`;ctx.beginPath();ctx.arc(p[0],p[1],q[7]*(.5+.5*k)*p[2],0,7);ctx.fill();}
  ctx.restore();}
const _draw=draw;draw=function(){_draw();try{life();}catch(e){if(!L.err){L.err=1;console.error('wild life:',e);}}};

// ---------- THE BAND SLIMES: each bounces to its own part. Tap: hush. Drag it out: its track of the last 30 seconds ----------
const PARTS=[['melody','slimelogo.png','mel'],['drums','mixslime_drum.png','drums'],['bass','mixslime_bass.png','bass'],['chords','mixslime_keys.png','chords']];
const HUSH=W.hush={},POP={};
const _gain=trackGain;trackGain=k=>HUSH[k]&&S.mode!=='learn'?0:_gain(k);   // (a lesson always sounds)
const _cap=midiCap;midiCap=function(part,note,vel,acT,durSec){_cap(part,note,vel,acT,durSec);if(AC&&PARTS.some(p=>p[0]===part)){const q=POP[part]||(POP[part]=[]);q.push(acT==null?AC.currentTime:acT);if(q.length>40)q.shift();}};
const box=document.createElement('div');box.id='pals';box.setAttribute('role','group');box.setAttribute('aria-label','the band');
const pals=PARTS.map(([name,img,key])=>{const b=document.createElement('button');b.type='button';b.className='pal';b.dataset.part=name;b.title='tap: '+name+' on or off. drag it out: save its track';
  b.innerHTML=`<img src="${img}" alt=""><b aria-hidden="true">z z</b><span>${name}</span>`;box.appendChild(b);
  const say=()=>{const off=!!HUSH[key];b.classList.toggle('off',off);b.setAttribute('aria-pressed',String(!off));b.setAttribute('aria-label',name+(off?', hushed':', playing'));};say();
  const tap=()=>{HUSH[key]=!HUSH[key];say();try{applyMix();}catch(e){}did();};
  let g=null,ghost=null;
  b.addEventListener('pointerdown',e=>{if(e.button)return;g=[e.clientX,e.clientY];try{b.setPointerCapture(e.pointerId);}catch(x){}});
  b.addEventListener('pointermove',e=>{if(!g)return;if(!ghost&&Math.hypot(e.clientX-g[0],e.clientY-g[1])>26){ghost=document.createElement('img');ghost.id='palGhost';ghost.src=img;ghost.alt='';document.body.appendChild(ghost);}
    if(ghost){ghost.style.left=e.clientX+'px';ghost.style.top=e.clientY+'px';}});
  const end=(e,go)=>{if(!g)return;const far=Math.hypot(e.clientX-g[0],e.clientY-g[1]);g=null;b._tapped=performance.now();if(ghost){ghost.remove();ghost=null;if(go&&far>70)save(name);}else if(go)tap();};
  b.addEventListener('pointerup',e=>end(e,true));b.addEventListener('pointercancel',e=>end(e,false));
  b.addEventListener('click',()=>{if(performance.now()-(b._tapped||-1e4)>600)tap();});   // the keyboard, a screen reader
  b.addEventListener('keydown',e=>{if(e.key==='s'||e.key==='S'){e.preventDefault();e.stopPropagation();save(name);}});
  return {b,name,key,v:0,y:0,k:0};});
document.getElementById('triMixBar').appendChild(box);
let pt=0;(function bounce(now){requestAnimationFrame(bounce);const dt=Math.min(.05,(now-pt)/1000);pt=now;if(!AC||!box.checkVisibility())return;const t=AC.currentTime;
  for(const p of pals){const q=POP[p.name]||[];while(q.length&&q[0]<=t){if(t-q.shift()<.2&&!HUSH[p.key])p.v=Math.max(p.v,p.name==='melody'||p.name==='drums'?4.2:5.4);}
    p.v+=(-p.y*260-p.v*13)*dt;p.y+=p.v*dt;const y=calm.matches?0:Math.max(-.12,Math.min(.2,p.y)),r=Math.round(y*400)/400;if(r===p.k)continue;p.k=r;
    p.b.style.setProperty('--sy',(1+r).toFixed(3));p.b.style.setProperty('--sx',(1-r*.6).toFixed(3));p.b.style.setProperty('--y',(-Math.max(0,r)*46).toFixed(1)+'px');}})(0);

// one hint, once, gone at the first tap on a band slime
let bub=null;function did(){try{localStorage.setItem('slimehedron-wild-pal','1');}catch(e){}if(bub){bub.remove();bub=null;}}
const hinted=()=>{try{return !!localStorage.getItem('slimehedron-wild-pal');}catch(e){return true;}};
const onTop=()=>{if(!box.checkVisibility())return false;const r=box.getBoundingClientRect(),e=document.elementFromPoint(r.left+r.width/4,r.top+r.height/4);return !!e&&box.contains(e);};   // (not under studio's drawer)
if(!hinted()){let n=0;const iv=setInterval(()=>{if(hinted()){clearInterval(iv);return;}if(!S.playing||!onTop()){n=0;return;}if(++n<8)return;clearInterval(iv);
  const r=box.getBoundingClientRect();bub=document.createElement('div');bub.id='palSay';bub.setAttribute('role','status');bub.textContent='tap one to hush it. drag one out to keep its track';document.body.appendChild(bub);
  const h=bub.offsetHeight,w=bub.offsetWidth;bub.style.left=Math.max(8,Math.min(innerWidth-w-8,r.left+r.width/2-w/2))+'px';bub.style.top=(r.top>h+12?r.top-h-8:r.bottom+8)+'px';
  if(innerHeight<=500&&r.right+w+16<innerWidth){bub.style.left=r.right+8+'px';bub.style.top=Math.max(8,Math.min(innerHeight-h-8,r.top+r.height/2-h/2))+'px';}   // a sideways phone: beside them, not over the moods
  setTimeout(did,9000);},1000);}

// ---------- A TRACK FOR EACH PART: a 30 second ring for each of the four, on the audio thread ----------
const SEC=30,RING=`class W extends AudioWorkletProcessor{
  constructor(){super();this.n=Math.ceil(sampleRate*${SEC});this.b=[0,1,2,3].map(()=>new Int16Array(this.n*2));this.w=0;this.len=0;this.on=false;
    this.port.onmessage=e=>{const d=e.data;if('on' in d){if(d.on&&!this.on){this.w=0;this.len=0;}this.on=d.on;return;}
      const L=this.len,o=new Int16Array(L*2),s=(this.w-L+this.n)%this.n,a=Math.min(L,this.n-s),b=this.b[d.part];o.set(b.subarray(s*2,(s+a)*2),0);if(a<L)o.set(b.subarray(0,(L-a)*2),a*2);
      this.port.postMessage({id:d.id,pcm:o,end:currentTime},[o.buffer]);};}
  process(I){if(!this.on)return true;const N=128;for(let p=0;p<4;p++){const i=I[p],l=i&&i[0],r=i&&(i[1]||i[0]),b=this.b[p];let w=this.w;
      for(let k=0;k<N;k++){b[w*2]=l?Math.max(-1,Math.min(1,l[k]))*32767:0;b[w*2+1]=r?Math.max(-1,Math.min(1,r[k]))*32767:0;if(++w===this.n)w=0;}}
    this.w=(this.w+N)%this.n;this.len=Math.min(this.n,this.len+N);return true;}
}
registerProcessor('slime-parts',W);`;
let ring=null,busy=null,notes=[],asks={},ask=0;
const _cap2=midiCap;midiCap=function(part,note,vel,acT,durSec){_cap2(part,note,vel,acT,durSec);if(AC&&note>=0&&note<128){notes.push({part,note,vel:Math.max(1,Math.min(127,vel|0)),at:acT==null?AC.currentTime:acT,dur:(durSec||.18)*1000});if(notes.length>5000)notes.splice(0,1500);}};
async function roll(){if(!AC||!AC.audioWorklet||S.mode==='learn')return;
  if(!busy)busy=(async()=>{try{initDrums();const u=URL.createObjectURL(new Blob([RING],{type:'text/javascript'}));await AC.audioWorklet.addModule(u);URL.revokeObjectURL(u);
    const n=new AudioWorkletNode(AC,'slime-parts',{numberOfInputs:4,numberOfOutputs:1}),z=AC.createGain();z.gain.value=.0001;n.connect(z);z.connect(AC.destination);
    [melBus,drumTrim,bandMix,padBus].forEach((b,i)=>b&&b.connect(n,0,i));n.port.onmessage=e=>{const f=asks[e.data.id];delete asks[e.data.id];if(f)f(e.data);};ring=n;}catch(e){console.warn('a track for each part is off:',e&&e.message);}})();
  await busy;if(ring)ring.port.postMessage({on:S.playing});}
const _play=setPlaying;setPlaying=function(p){_play(p);if(p)roll();else if(ring)ring.port.postMessage({on:false});W.stopAt=p?0:AC?AC.currentTime:0;};
function wav(a,sr){const n=a.length/2,f=Math.min(n>>1,Math.round(sr*.01));for(let i=0;i<f;i++)for(let c=0;c<2;c++){a[i*2+c]*=i/f;a[(n-1-i)*2+c]*=i/f;}
  const h=new DataView(new ArrayBuffer(44)),s=(o,t)=>{for(let i=0;i<t.length;i++)h.setUint8(o+i,t.charCodeAt(i));};s(0,'RIFF');h.setUint32(4,36+n*4,true);s(8,'WAVE');s(12,'fmt ');h.setUint32(16,16,true);h.setUint16(20,1,true);h.setUint16(22,2,true);
  h.setUint32(24,sr,true);h.setUint32(28,sr*4,true);h.setUint16(32,4,true);h.setUint16(34,16,true);s(36,'data');h.setUint32(40,n*4,true);return new Blob([h.buffer,a.buffer],{type:'audio/wav'});}
const track=W.track=name=>new Promise(ok=>{if(!ring)return ok(null);const i=PARTS.findIndex(p=>p[0]===name),id=++ask;asks[id]=d=>{const n=d.pcm.length/2,sr=AC.sampleRate;if(n<sr)return ok(null);
    const end=S.playing?d.end:(W.stopAt||d.end),t0=end-n/sr,ev=notes.filter(q=>q.part===name&&q.at>=t0&&q.at<=end).map(q=>({t:(q.at-t0)*1000,note:q.note,vel:q.vel,dur:q.dur}));
    ok({wav:wav(d.pcm,sr),mid:midiFile(ev,S.bpm,name==='drums'?9:['melody','bass','chords'].indexOf(name),name,[]),notes:ev.length,sec:n/sr});};ring.port.postMessage({part:i,id});});
async function save(name){did();const t=await track(name);if(!t){toast('press play first, then drag it out');return;}
  const f=[new File([t.wav],`slimehedron-${name}.wav`,{type:'audio/wav'}),new File([t.mid],`slimehedron-${name}.mid`,{type:'audio/midi'})];
  if(matchMedia('(pointer:coarse)').matches&&navigator.canShare&&navigator.canShare({files:[f[0]]})){try{await navigator.share({files:navigator.canShare({files:f})?f:[f[0]]});return;}catch(e){if(e&&e.name==='AbortError')return;}}
  f.forEach((x,i)=>setTimeout(()=>{const a=document.createElement('a'),u=URL.createObjectURL(x);a.href=u;a.download=x.name;a.click();setTimeout(()=>URL.revokeObjectURL(u),2e4);},i*350));
  toast('saved '+name+': the sound and its MIDI');}

// ---------- KEYS THAT HOLD: a key kept down sings on, bends, slides to the next; a MIDI pedal holds it ----------
const H=W.held={on:new Map(),src:null,pedal:false,bend:0};
function sing(src,m,vel){if(!AC||S.mode==='learn')return;let_go(src,true);const n=snapToScale(Math.round(m)),f=freqFromCents((n-S.root)*100),t=AC.currentTime+.11,o=AC.createOscillator(),lp=AC.createBiquadFilter(),g=AC.createGain(),v=AC.createOscillator(),vg=AC.createGain();
  if(H.on.size>=8)let_go(H.on.keys().next().value,true);
  setOscWave(o,S.wave);o.frequency.value=f;o.detune.value=H.bend*200;v.frequency.value=5.2;vg.gain.setValueAtTime(0,t+.35);vg.gain.linearRampToValueAtTime(calm.matches?0:9,t+1.1);v.connect(vg);vg.connect(o.detune);
  lp.type='lowpass';lp.frequency.value=Math.min(cutHz(S.cut),f*7);g.gain.setValueAtTime(0,t);g.gain.linearRampToValueAtTime(.13*(vel||100)/127,t+.16);
  o.connect(lp);lp.connect(g);g.connect(melBus);if(S.fxOn)g.connect(melEcho||delayNode);o.start(t);v.start(t);H.on.set(src,{o,v,g,t,up:false});}
function let_go(src,now){const h=H.on.get(src);if(!h)return;if(H.pedal&&!now){h.up=true;return;}H.on.delete(src);const t=AC.currentTime;try{h.g.gain.cancelAndHoldAtTime?h.g.gain.cancelAndHoldAtTime(t):h.g.gain.cancelScheduledValues(t);h.g.gain.setTargetAtTime(0,t,.09);}catch(e){}h.o.stop(Math.max(t,h.t)+.7);h.v.stop(Math.max(t,h.t)+.7);}
const drop=()=>{H.pedal=false;for(const k of [...H.on.keys()])let_go(k,true);};
const _note=playNote;playNote=function(m,v){_note(m,v);if(H.src!=null)sing(H.src,m,v);};
const from=k=>{H.src=k;setTimeout(()=>{if(H.src===k)H.src=null;},0);};
addEventListener('keydown',e=>{if(!e.repeat&&KEYMAP[e.code]!==undefined&&!e.ctrlKey&&!e.metaKey)from('k'+e.code);},true);addEventListener('keyup',e=>let_go('k'+e.code),true);
const kb=document.getElementById('kbMap'),fing=new Map(),pad=(x,y)=>{const e=document.elementFromPoint(x,y),b=e&&e.closest&&e.closest('#kbMap b[data-k]');return b&&KEYMAP[b.dataset.k]!==undefined?b:null;};
if(kb){kb.addEventListener('pointerdown',e=>{const b=e.target.closest('b[data-k]');if(b&&KEYMAP[b.dataset.k]!==undefined){fing.set(e.pointerId,b);from('p'+e.pointerId);}},true);
  addEventListener('pointermove',e=>{if(!fing.has(e.pointerId))return;const b=pad(e.clientX,e.clientY);if(!b||b===fing.get(e.pointerId))return;fing.set(e.pointerId,b);H.src='p'+e.pointerId;playNote(60+kbOct*12+KEYMAP[b.dataset.k],96);H.src=null;b.classList.add('dn');setTimeout(()=>b.classList.remove('dn'),130);});
  for(const n of ['pointerup','pointercancel'])addEventListener(n,e=>{if(fing.delete(e.pointerId))let_go('p'+e.pointerId);});}
addEventListener('blur',drop);document.addEventListener('visibilitychange',()=>{if(document.hidden)drop();});
const _midi=midiMsg;midiMsg=function(d){const c=d[0]&0xF0,ch=(d[0]&15)+1;if(d[0]>=0xF0||(S.midiInCh!==0&&ch!==S.midiInCh))return _midi(d);
  if(c===0x90&&d[2]>0){H.src='m'+d[1];_midi(d);H.src=null;return;}
  if(c===0x80||c===0x90){let_go('m'+d[1]);return;}
  if(c===0xE0){H.bend=Math.max(-1,Math.min(1,((d[2]<<7|d[1])-8192)/8191));if(AC)for(const h of H.on.values())h.o.detune.setTargetAtTime(H.bend*200,AC.currentTime,.008);return;}
  if(c===0xB0&&d[1]===64&&!ccMap[64]&&!ccLearn){H.pedal=d[2]>=64;if(!H.pedal)for(const [k,h] of [...H.on])if(h.up)let_go(k);return;}
  if(c===0xB0&&(d[1]===120||d[1]===123))drop();
  _midi(d);};
if(S.playing)roll();
})();
