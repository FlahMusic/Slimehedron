// ============================================================================================
//  DRAW ANYTHING AND IT RINGS: is the sound really the shape's? (doodle.js, ADR 0021). Node only, no browser: ~3 s.
//    1. a square and a circle drum ring at the pitches the textbooks give (sqrt(m^2+n^2); the Bessel zeros)
//    2. the two different shapes of Gordon, Webb & Wolpert 1992 that sound THE SAME do (the answer to Kac's question: no)
//    3. a scribble, a line, a figure of eight, a cat, dots: always one simple closed shape of 8 to 26 walls, or none
//    4. hitting it in different places sounds different; no wall is silent, none clips; the bottom note is the note
//    5. its own scale: 5 to 7 notes, in order, from 0, none nearer than 90 cents
// ============================================================================================
const D=require('../doodle.js');const FAIL=[];const ok=(c,m)=>{console.log((c?'  PASS  ':'  FAIL  ')+m);if(!c)FAIL.push(m);};
const off=(a,b)=>Math.max(...b.map((v,i)=>Math.abs(1200*Math.log2(a[i]/v))));
const poly=(n,f)=>Array.from({length:n},(_,i)=>f(2*Math.PI*i/n));
{const s=D.solve([[-1,-1],[1,-1],[1,1],[-1,1]]),w=[];for(let a=1;a<9;a++)for(let b=1;b<9;b++)w.push(Math.sqrt((a*a+b*b)/2));w.sort((a,b)=>a-b);
 const e=off(s.ratio,w.slice(0,12));ok(e<25,'1. a square: 12 pitches within '+e.toFixed(1)+' cents of sqrt(m2+n2)');}
{const T=Date.now(),s=D.solve(poly(64,t=>[Math.cos(t),Math.sin(t)])),z=[2.40483,3.83171,3.83171,5.13562,5.13562,5.52008,6.38016,6.38016,7.01559,7.01559,7.58834,7.58834],e=off(s.ratio,z.map(v=>v/z[0])),k=s.k0/z[0];
 ok(e<25&&Math.abs(k-1)<.01,'1. a circle: 12 pitches within '+e.toFixed(1)+' cents of the Bessel zeros, the first within '+((k-1)*100).toFixed(2)+'% ('+(Date.now()-T)+' ms)');}
{// seven half-square triangles each, glued two ways: the corners as in Driscoll 1997 (SIAM Rev. 39:1)
 const A=[[0,0],[0,1],[2,3],[2,2],[3,2],[2,1],[1,1],[1,0]],B=[[1,0],[0,1],[0,2],[2,2],[2,3],[3,2],[2,1],[1,1]],fit=v=>v.map(p=>[(p[0]-1.5)/1.5,(p[1]-1.5)/1.5]);
 const a=D.solve(fit(A),60),b=D.solve(fit(B),60);const e=Math.max(...a.ratio.slice(0,12).map((v,i)=>Math.abs(1200*Math.log2(v*a.k0/(b.ratio[i]*b.k0))))),k=a.k0*a.k0/2.25/4;
 ok(Math.abs(D.area(fit(A)))-Math.abs(D.area(fit(B)))<1e-9&&e<20,'2. two different shapes, one sound: 12 pitches within '+e.toFixed(1)+' cents of each other');
 ok(Math.abs(k/2.53794-1)<.02,'2. ...the lowest is the known 2.5379 (triangles with legs of 2): '+k.toFixed(4));}
const DRAW={circle:[poly(40,t=>[200+90*Math.cos(t),300+90*Math.sin(t)])],open:[poly(40,t=>[Math.cos(t*.93),Math.sin(t*.93)])],line:[[[0,0],[10,1],[30,0]]],
 ess:[Array.from({length:50},(_,i)=>[Math.sin(i/8)*40,i*4])],eight:[poly(60,t=>[Math.sin(t)*50,Math.sin(2*t)*30])],
 cat:[[...poly(30,t=>[100+60*Math.cos(t),100+50*Math.sin(t)])],[[50,70],[45,15],[85,52]],[[115,52],[155,15],[150,70]],[[80,95],[81,95]],[[120,95],[121,95]]],
 star:[poly(10,t=>{const r=Math.round(t/(Math.PI/5))%2?20:50;return [r*Math.sin(t),r*Math.cos(t)];})],
 scrib:[Array.from({length:300},(_,i)=>[Math.sin(i*.7)*50+Math.sin(i*2.3)*30,Math.cos(i*.9)*40+Math.sin(i*.11)*30])],hair:[[[0,0],[100,0]],[[50,-60],[50,60]]]};
let worst=0;const shapes=[];
for(const n in DRAW){const T=process.cpuUsage().user,o=D.outline(DRAW[n]),s=o&&D.solve(o.poly),ms=Math.round((process.cpuUsage().user-T)/1000);worst=Math.max(worst,ms);
 const good=o&&s&&o.poly.length>=8&&o.poly.length<=26&&D.simple(o.poly)&&o.poly.flat().every(v=>Math.abs(v)<=1.0001);ok(good,'3. '+n+': '+(o?o.poly.length+' walls, '+(s?s.ratio.slice(1,5).map(v=>v.toFixed(2)).join(' '):'NO SOUND'):'nothing')+', '+ms+' ms');if(good)shapes.push([n,o.poly,s]);}
ok(D.outline([[[5,5]]])===null&&D.outline([])===null,'3. a dot or nothing at all is not a shape');
let r=7;const rnd=()=>(r=r*16807%2147483647)/2147483647;let bad=0;for(let i=0;i<50;i++){let x=0,y=0;const st=Array.from({length:1+(rnd()*4|0)},()=>{x=rnd()*200;y=rnd()*200;return Array.from({length:2+(rnd()*40|0)},()=>[x+=(rnd()-.5)*50,y+=(rnd()-.5)*50]);}),o=D.outline(st);
 if(!o||!D.simple(o.poly)||o.poly.length<8||o.poly.length>26||o.poly.flat().some(v=>!Number.isFinite(v)))bad++;}
ok(!bad,'3. 50 random scribbles: '+bad+' bad shapes');
{const [,p,s]=shapes.find(q=>q[0]==='cat'),spot=i=>D.spots(p)[i];
 const M=p.map((_,i)=>D.mix(s,...spot(i))),far=Math.max(...M.flatMap(a=>M.map(b=>Math.hypot(...a.map((v,k)=>Math.abs(v)-Math.abs(b[k]))))));ok(far>.6,'4. a cat hit in two places: the mixes differ by '+far.toFixed(2));
 ok(p.every((_,i)=>D.inside(...spot(i),p)),'4. every wall\'s spot is inside');ok(M.every(a=>a[0]===Math.max(...a.map(Math.abs))),'4. the bottom note leads on every wall');
 const T=Date.now(),R=p.map((_,i)=>D.ring(s,...spot(i),44100)),ms=(Date.now()-T)/p.length,rms=R.map(o=>Math.sqrt(o.slice(0,6615).reduce((a,v)=>a+v*v,0)/6615)),pk=Math.max(...R.map(o=>o.reduce((a,v)=>Math.max(a,Math.abs(v)),0)));
 ok(Math.min(...rms)>.25&&pk<=2.01,'4. the walls ring at '+Math.min(...rms).toFixed(2)+'..'+Math.max(...rms).toFixed(2)+', peak '+pk.toFixed(2)+', '+ms.toFixed(1)+' ms to make one');}
for(const [n,,s] of shapes){const c=D.scale(s);ok(c[0]===0&&c.length>=5&&c.length<=7&&c.every((v,i)=>!i||v-c[i-1]>=89)&&1200-c[c.length-1]>=89,'5. '+n+' has its own scale: '+c.join(' '));}
ok(worst<1500,'3. the slowest drawing took '+worst+' ms of processor time (off the page: a worker does it)');
console.log(FAIL.length?FAIL.length+' FAILED':'ALL PASS');process.exit(FAIL.length?1:0);
