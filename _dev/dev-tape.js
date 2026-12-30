// THE TAPE IS NOT A COMB (mix pass 2026-12-30): the saturated copy and the dry one must arrive together, or the bass loses 12 dB at 125 Hz.
// White noise into slimeComp's output place (tapeDrive and the dry path), read after the mix (tapeTone), third-octave by third-octave, against noise read straight.
//   flat within 2 dB from 60 Hz to 4 kHz at tape 0, half and full. Sabotage: SAB=late (the dry copy goes straight again)
// Needs a local server: node _dev/serve.js 8765
const {launch}=require('./browser.js');const SAB=process.env.SAB||'';let fail=0;const ok=(c,m)=>{console.log((c?'  PASS  ':'  FAIL  ')+m);if(!c)fail++;};
(async()=>{const b=await launch(),p=await (await b.newContext({viewport:{width:700,height:500}})).newPage();await p.goto('http://127.0.0.1:8765/index.html?m=studio');await p.waitForTimeout(1500);
 const r=await p.evaluate(async SAB=>{initAudio();if(AC.state==='suspended')await AC.resume();const W=ms=>new Promise(r=>setTimeout(r,ms));
  if(SAB==='late'){slimeComp.disconnect();slimeComp.connect(tapeDry);slimeComp.connect(tapeDrive);}
  const n=AC.createBufferSource(),B=AC.createBuffer(1,AC.sampleRate*4,AC.sampleRate),d=B.getChannelData(0);for(let i=0;i<d.length;i++)d[i]=(Math.random()*2-1)*.02;n.buffer=B;n.loop=true;
  const tap=x=>{const a=AC.createAnalyser();a.fftSize=8192;a.smoothingTimeConstant=0;x.connect(a);return a;};n.connect(slimeComp);n.start();const src=tap(slimeComp),out=tap(tapeTone);
  const res=[];for(const w of [0,.5,1]){const t=AC.currentTime;const set=()=>{const t=AC.currentTime;for(const [g,v] of [[tapeWet.gain,.12+w*.9],[tapeDry.gain,1-w*.55],[tapeDrive.gain,1]]){g.cancelScheduledValues(t);g.setValueAtTime(v,t);}tapeTone.frequency.cancelScheduledValues(t);tapeTone.frequency.setValueAtTime(18000,t);};
   const F=[63,80,100,125,160,200,250,315,375,400,500,630,1000,2000,4000],S=F.map(()=>0),O=F.map(()=>0),x=new Float32Array(4096);
   for(let k=0;k<50;k++){set();await W(60);for(const [a,s] of [[src,S],[out,O]]){a.getFloatFrequencyData(x);const h=AC.sampleRate/8192;F.forEach((f,i)=>{for(let j=Math.round(f/1.06/h);j<=Math.round(f*1.06/h);j++)s[i]+=10**(x[j]/10);});}}
   const g=F.map((_,i)=>10*Math.log10(O[i]/S[i])),mid=[...g].sort((a,b)=>a-b)[7];res.push([w,g.map(v=>v-mid),F]);}
  return res;},SAB);
 for(const [w,g,F] of r){const worst=g.map((v,i)=>[Math.abs(v),F[i],v]).sort((a,b)=>b[0]-a[0])[0];ok(worst[0]<2,'tape '+w*100+'%: worst '+worst[2].toFixed(1)+' dB at '+worst[1]+' Hz  ('+g.map(v=>v.toFixed(1)).join(' ')+')');}
 await b.close();console.log(fail?'\n'+fail+' FAILED':'\nALL PASS');process.exit(fail?1:0);})().catch(e=>{console.log('  FAIL  '+String(e).slice(0,300));process.exit(1);});
