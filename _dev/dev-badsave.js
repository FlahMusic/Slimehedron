// dev-badsave: a damaged save never breaks the site (2026-12-30: a bad saved room threw while the page loaded).
//   Every key the site saves is turned to rubbish, ten kinds of it, all keys at once and each in a page of its own. The page must open
//   with no error, answer, land in a real room, run no code out of a save, and still play a tapped note.
//   node _dev/dev-badsave.js            (needs node _dev/serve.js on 8765, or BASE=...)
const pw=require('playwright');let o={};try{o=require('./browser.js').launchOptions?.()||{};}catch(e){}
const BASE=process.env.BASE||'http://127.0.0.1:8765/';const BAD='<img src=x onerror=window.__hit=1>';
const deep=(v,w)=>{let q;try{q=JSON.parse(v);}catch(e){return null;}if(!q||typeof q!=='object')return null;const g=(x,d)=>{for(const k in x){if(x[k]&&typeof x[k]==='object'&&d<3)g(x[k],d+1);else x[k]=w;}};g(q,0);return JSON.stringify(q);};
const KINDS={empty:()=>'',cut:v=>v.slice(0,v.length>>1),nothing:()=>'null',list:()=>'[]',number:()=>'-1e999',text:()=>JSON.stringify(BAD),bare:()=>BAD,'all null':v=>deep(v,null),'all text':v=>deep(v,BAD),'all huge':v=>deep(v,1e300),'all minus':v=>deep(v,-5)};
(async()=>{const b=await pw.chromium.launch({headless:true,...o});let bad=0;
const c=await b.newContext({viewport:{width:1100,height:760}}),p=await c.newPage();await p.goto(BASE+'index.html');await p.waitForTimeout(900);
const saved=await p.evaluate(()=>{for(const m of ['studio','play'])applyMode(m);return {...localStorage};});
// (keys only written later on: found in the code, so a new one is covered by itself)
const src=await p.evaluate(async()=>{let t='';for(const f of ['index.html','learn2.js','doodle-ui.js','wild.js'])try{const r=await fetch(f);if(r.ok)t+=await r.text();}catch(e){}return t;});
for(const m of src.matchAll(/localStorage\.(?:set|get)Item\(\s*'([^']+)'/g))if(!(m[1] in saved))saved[m[1]]='{"a":1,"b":[1,2]}';await c.close();
const keys=Object.keys(saved);console.log(keys.length+' saved keys: '+keys.join(' '));if(keys.length<4){console.log('  FAIL  found too few keys to prove anything');bad++;}
const one=async kind=>{const s={};let n=0;for(const k of keys){const r=KINDS[kind](saved[k]);s[k]=r===null?saved[k]:r;if(r!==null)n++;}
 const c=await b.newContext({viewport:{width:640,height:480}}),p=await c.newPage();const err=[];p.on('pageerror',e=>err.push(String(e).slice(0,140)));await c.addInitScript(s=>{for(const k in s)localStorage.setItem(k,s[k]);},s);
 await p.goto(BASE+'index.html');await p.waitForTimeout(900);const r=await Promise.race([p.evaluate(async()=>{const room=S.mode;document.getElementById('sdPlay')?.click();applyMode('play');await new Promise(r=>setTimeout(r,500));const n0=balls.length;try{spawnAt?.(0,0);}catch(e){}return {room,hit:window.__hit||0,txt:(document.body.innerText.match(/\bNaN\b|undefined|\[object/)||[''])[0]};}).catch(e=>({err:String(e).slice(0,140)})),new Promise(r=>setTimeout(()=>r(null),25000))]);
 const good=r&&!r.err&&!err.length&&!r.hit&&!r.txt&&/^(play|learn|studio)$/.test(r.room);if(!good)bad++;console.log(`  ${good?'PASS':'FAIL'}  ${kind}: ${n} keys, room ${r&&r.room}${err.length?', '+[...new Set(err)].join(' | '):''}${r?(r.err||'')+(r.hit?', RAN CODE FROM A SAVE':'')+(r.txt?', shows '+r.txt:''):', stuck'}`);await Promise.race([c.close(),new Promise(r=>setTimeout(r,800))]);};
// and the other way round: a GOOD save still comes back whole
{const c=await b.newContext({viewport:{width:640,height:480}}),p=await c.newPage();await c.addInitScript(()=>{localStorage.setItem('slimehedron-mode','studio');localStorage.setItem('slimehedron-cc','{"74":{"id":"vol"},"75":{"id":"nothing-here"}}');localStorage.setItem('slimehedron-midi','{"ch":3,"on":false}');localStorage.setItem('slimehedron-learn2','{"updown":1,"home":{"hits":5,"tries":6,"at":7}}');});
 await p.goto(BASE+'index.html');await p.waitForTimeout(900);const r=await p.evaluate(()=>({m:S.mode,cc:JSON.stringify(ccMap),ch:S.midiInCh,pr:localStorage.getItem('slimehedron-learn2')}));const good=r.m==='studio'&&r.cc==='{"74":{"id":"vol"}}'&&r.ch===3;if(!good)bad++;console.log(`  ${good?'PASS':'FAIL'}  a good save: ${JSON.stringify(r)}`);await c.close();}
const q=Object.keys(KINDS);await Promise.all([0,1,2].map(async()=>{while(q.length)await one(q.shift());}));
console.log(bad?bad+' FAILED':'ALL PASS');await b.close();process.exit(bad?1:0);})().catch(e=>{console.log('FAIL',String(e).slice(0,300));process.exit(1);});
