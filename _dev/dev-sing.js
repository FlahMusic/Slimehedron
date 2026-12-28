// ============================================================================================
//  DOES THE TANK SING? What a person hears from the bounces, as a melody.
//  dev-melody checks the notes the melody ASKS for. A ball is only aimed at that note once; every later bounce rings
//  whatever wall it meets. So this suite records the notes that SOUND, in order, with the chord under each of them,
//  and plays the same seeds twice: the lean off (SING.on=false: plain mirror bounces) and on.
//    jump     mean interval between one note and the next, cents (small = a line, big = random hopping)
//    step     share of moves of a whole step or less (not counting repeats)
//    leap     share of moves wider than a fifth
//    chord    share of notes that belong to the chord that is sounding, weighted by how loud they are
//    clash    share of notes that sound within 1/4 s of another one a semitone or a tritone away, by loudness
//    repeat   share of notes that repeat the last one
//    fg...    the same for the foreground: the notes louder than the middle of the range, which the ear follows
//    strong   share of foreground notes on beats 1 and 3 that are the chord's
//    variety  entropy of the pitches, bits (it must stay playful: a line that locks onto two notes fails)
//  Also: the lean never turns a ball by more than SING.max, and it changes neither how many notes a bar there are nor
//  how many land on the grid.
//  Needs a local server on 8765. Env: BARS (64), SEEDS (2), ONLY=6,cube  VERBOSE=1
//  Run from the project root: node _dev/dev-sing.js
// ============================================================================================
const {launch}=require('./browser');
const FAIL=[];const ok=(c,m)=>{console.log((c?'  PASS  ':'  FAIL  ')+m);if(!c)FAIL.push(m);};
const URL=process.env.SLIME_URL||'http://127.0.0.1:8765/index.html';
const BARS=+(process.env.BARS||64),SEEDS=[11,22,33,44].slice(0,+(process.env.SEEDS||2));
let CASES=[['6','major','normal'],['cube','major','normal'],['icosa','minor','normal'],['4','pentaMaj','normal'],['6','maqamRast','curved'],['dodeca','pelog','normal'],['torus','major','normal']];
if(process.env.ONLY)CASES=CASES.filter(c=>process.env.ONLY.split(',').includes(c[0]));

async function run(b,[shape,scale,space],seed,lean){
 const ctx=await b.newContext({viewport:{width:1000,height:900}});const p=await ctx.newPage();
 const errs=[];p.on('pageerror',e=>{if(!/ServiceWorker/.test(e.message))errs.push(e.message);});
 await p.addInitScript(()=>{try{['slimehedron-coach','slimehedron-coach-studio','slimehedron-tapped'].forEach(k=>localStorage.setItem(k,'1'));}catch(e){}});
 await p.goto(URL+'?m=studio&view=3d&space='+space);await p.waitForTimeout(1500);
 await p.evaluate(async([shape,scale,seed,lean])=>{
   const set=(id,v)=>{const s=document.getElementById(id);s.value=v;s.dispatchEvent(new Event('change'));};
   set('scale',scale);set('shape',shape);await new Promise(r=>setTimeout(r,800));
   let sd=seed;Math.random=function(){sd=(sd+0x6D2B79F5)>>>0;let t=sd;t=Math.imul(t^(t>>>15),t|1);t^=t+Math.imul(t^(t>>>7),t|61);return((t^(t>>>14))>>>0)/4294967296;};
   if(!S.slimeMode)$("slimeBig").click();S.autoNotes=true;S.randomShape=false;_keyPinned=true;setBpm(90);S.spin=14;
   if(!S.playing)setPlaying(true);await new Promise(r=>setTimeout(r,200));
   window.requestAnimationFrame=()=>0;const T0=performance.now();window.__T=T0;performance.now=()=>window.__T;
   drumOn=false;bandOn=false;manualHold=false;slimeModStep=function(){};startBreak=function(){};explodeReform=function(){};drumSchedule=function(){};clockSchedule=function(){};
   balls.length=0;particles.length=0;pendingNotes.length=0;fillState='fill';fillBeats=0;measuredFill=0;curRootDeg=0;nextRootDeg=0;_autoHold=0;_wallBars=0;noteHisto.fill(0);
   _melNext=0;_melStepN=0;lastTick=__T;_acc=0;_lastTick=0;
   if(typeof SING!=='undefined')SING.on=lean;
   // every note as it sounds, with the chord the band would be playing under it
   const rec=window.__rec=[];window.__turn=0;let last=null;
   const chord=()=>{const sc=scaleObj().c,n=sc.length,h=scaleObj().harm||'triad',r=curRootDeg||0;
     return (h==='drone'?[r,(r+degNear(sc,700))%n].concat(r===0?chordDegrees():[]):h==='neutral'?[r,(r+degNear(sc,350,150))%n,(r+degNear(sc,700))%n]:[r,(r+2)%n,(r+4)%n]).map(d=>sc[d%n]);};
   playSynth=function(f,vel,imp,hold,firm,at,pan){const c=1200*Math.log2(f/freqFromCents(0)),m=((c%1200)+1200)%1200;
     rec.push({t:__T,b:beatNow()%beatsPerBar(),c:Math.round(c),v:vel,g:Math.min(Math.abs(__T-lastTick),Math.abs(lastTick+tickInterval()-__T)),in:chord().some(x=>{const d=Math.abs(x-m);return Math.min(d,1200-d)<25;})});};
   sendMidi=function(){};
   const barMs=60000/S.bpm*beatsPerBar();window.__bar=0;let barAt=__T+barMs;const beat0=__T;beatNow=()=>(__T-beat0)*S.bpm/60000;
   window.__go=n=>{for(let i=0;i<n;i++){__T+=FIXED;update(__T);viewTick();wallUpkeep(false);if(i%10===0)measureFill();while(__T>=barAt){barAt+=barMs;advanceHarmony(++__bar);}}};
   window.__ticks=Math.round(barMs/FIXED);
 },[shape,scale,seed,lean]);
 const per=await p.evaluate(()=>__ticks);for(let k=0;k<BARS;k+=8)await p.evaluate(n=>__go(n),per*8);
 const r=await p.evaluate(()=>({rec:__rec,max:typeof SING!=='undefined'?SING.max:0,turn:typeof SING!=='undefined'?SING.most||0:0,n:typeof SING!=='undefined'?SING.n||0:0}));
 await ctx.close();r.errs=errs;return r;}

function score(rec){rec=rec.slice().sort((a,b)=>a.t-b.t);const out={};
 // the line: notes closer than 60 ms are one moment, and the ear follows its loudest note
 const line=[];for(const x of rec){const l=line[line.length-1];if(l&&x.t-l.t<60){if(x.v>l.v)line[line.length-1]={...x,t:l.t};}else line.push(x);}
 let step=0,leap=0,rep=0,sum=0,mv=0,rev=0,revN=0,prev=0;
 for(let i=1;i<line.length;i++){const d=line[i].c-line[i-1].c,a=Math.abs(d);if(a<20){rep++;prev=0;continue;}mv++;sum+=a;if(a<=250)step++;if(a>750)leap++;
   if(Math.abs(prev)>450){revN++;if(d*prev<0)rev++;}prev=d;}
 const V=rec.reduce((a,x)=>a+x.v,0)||1;let cl=0;
 rec.forEach((x,i)=>{let bad=false;for(let j=i-1;j>=0&&x.t-rec[j].t<250;j--){let d=Math.abs(x.c-rec[j].c)%1200;d=Math.min(d,1200-d);if((d>40&&d<=130)||(d>=560&&d<=640))bad=true;}if(bad)cl+=x.v;});
 // the foreground: notes above the middle of the loudness range, which is what the ear follows
 const F=rec.filter(x=>x.v>=53);let fj=0,fl=0,fn=0;for(let i=1;i<F.length;i++){const a=Math.abs(F[i].c-F[i-1].c);fn++;fj+=a;if(a>=700)fl++;}
 const st=F.filter(x=>{const k=Math.round(x.b);return Math.abs(x.b-k)<0.13&&k%2===0;});
 const h={};for(const x of rec)h[x.c]=(h[x.c]||0)+1;let ent=0;for(const k in h){const q=h[k]/rec.length;ent-=q*Math.log2(q);}
 return {notes:rec.length/BARS,jump:sum/Math.max(1,mv),step:step/Math.max(1,mv),leap:leap/Math.max(1,mv),rev:rev/Math.max(1,revN),chord:rec.reduce((a,x)=>a+(x.in?x.v:0),0)/V,clash:cl/V,fgjump:fj/Math.max(1,fn),fgleap:fl/Math.max(1,fn),strong:st.filter(x=>x.in).length/Math.max(1,st.length),level:20*Math.log10(Math.sqrt(rec.reduce((a,x)=>a+x.v*x.v,0)/rec.length)),repeat:rep/Math.max(1,line.length-1),variety:ent,grid:rec.filter(x=>x.g<=20).length/Math.max(1,rec.length)};}
const K=['notes','jump','step','leap','rev','chord','clash','repeat','variety','grid','fgjump','fgleap','strong','level'];
const avg=a=>{const o={};for(const k of K)o[k]=a.reduce((s,x)=>s+x[k],0)/a.length;return o;};
const show=o=>K.map(k=>k+' '+(k==='notes'||k==='variety'||k==='level'?o[k].toFixed(2):k==='jump'||k==='fgjump'?o[k].toFixed(0):(o[k]*100).toFixed(0)+'%')).join('  ');
module.exports={score};
if(require.main===module)(async()=>{const b=await launch();const all={off:[],on:[]};
 const jobs=[];for(const c of CASES)for(const s of SEEDS)for(const l of [false,true])jobs.push([c,s,l]);
 const res=new Map();let at=0;
 await Promise.all([0,1,2,3,4].map(async()=>{while(at<jobs.length){const [c,s,l]=jobs[at++];const r=await run(b,c,s,l);const k=c.join(' ')+'|'+l;if(!res.has(k))res.set(k,[]);res.get(k).push(r);}}));
 await b.close();
 for(const c of CASES){const n=c.join(' '),A=res.get(n+'|false'),B=res.get(n+'|true');
   const a=avg(A.map(r=>score(r.rec))),z=avg(B.map(r=>score(r.rec)));all.off.push(a);all.on.push(z);
   console.log('  ['+n+']\n    off '+show(a)+'\n    on  '+show(z));
   const e=[...A,...B].flatMap(r=>r.errs);ok(!e.length,'['+n+'] no page errors'+(e.length?': '+e[0]:''));
   ok(B.every(r=>r.turn<=r.max+1e-6)&&B.some(r=>r.n>0),'['+n+'] the lean works and never turns a ball more than '+(B[0].max*57.3).toFixed(0)+' degrees (most '+(Math.max(...B.map(r=>r.turn))*57.3).toFixed(1)+', '+B.reduce((s,r)=>s+r.n,0)+' bounces)');
   ok(Math.abs(z.notes-a.notes)<=Math.max(1.2,a.notes*0.2),'['+n+'] as many notes a bar as before ('+a.notes.toFixed(1)+' -> '+z.notes.toFixed(1)+')');
   ok(z.variety>=a.variety*0.8,'['+n+'] still playful: '+z.variety.toFixed(2)+' bits of pitch variety (was '+a.variety.toFixed(2)+')');}
 const a=avg(all.off),z=avg(all.on);console.log('  ALL\n    off '+show(a)+'\n    on  '+show(z));
 ok(z.jump<=a.jump*0.85,'the line jumps less: '+a.jump.toFixed(0)+' -> '+z.jump.toFixed(0)+' cents a move');
 ok(z.chord>=a.chord,'over the whole bar it fits the chord at least as well (passing notes between the beats are welcome): '+(a.chord*100).toFixed(0)+'% -> '+(z.chord*100).toFixed(0)+'%');
 ok(z.fgleap<=0.3,'the notes you follow (the loud ones) rarely leap a fifth or more: '+(a.fgleap*100).toFixed(0)+'% -> '+(z.fgleap*100).toFixed(0)+'%');
 ok(z.strong>=0.75&&z.strong<=0.92,'on the strong beats they are the chord, though not always: '+(a.strong*100).toFixed(0)+'% -> '+(z.strong*100).toFixed(0)+'%');
 ok(Math.abs(z.level-a.level)<=1,'and the tank is as loud as it was: '+(z.level-a.level).toFixed(1)+' dB');
 ok(z.clash<=Math.max(0.01,a.clash*0.75),'fewer clashes: '+(a.clash*100).toFixed(1)+'% -> '+(z.clash*100).toFixed(1)+'%');
 ok(z.repeat<=Math.max(0.15,a.repeat+0.02),'and it does not get there by repeating itself: '+(z.repeat*100).toFixed(0)+'% repeats (was '+(a.repeat*100).toFixed(0)+'%)');
 ok(z.grid>=a.grid-0.03,'the beat is as tight: '+(z.grid*100).toFixed(0)+'% on the grid (was '+(a.grid*100).toFixed(0)+'%)');
 console.log(FAIL.length?('\n'+FAIL.length+' FAILURE(S)'):'\nthe tank sings');process.exit(FAIL.length?1:0);})();
