// Is everything we ship ours to sell (ADR 0026)? No browser. Reads the files git tracks:
//  1. nothing says GPL outside the old FM-1 firmware's own paths (ALLOW) and the notes that tell the story
//  2. no borrowed pattern library: no _patterns/, no casio / muted.io / free-midi names in anything shipped
//  3. LICENSE.txt is all rights reserved, and the site, the plugin and the new FM-1 app do not claim another licence
//  4. the new FM-1 app (fm1/app) uses no name that only SLOOP has, and links no GPL part (Ableton Link stays off)
// Sabotage (each must go red): SAB=gpl, SAB=pat, SAB=lic, SAB=sloop (a line of each is added in memory).
const {execFileSync}=require('child_process'),fs=require('fs'),path=require('path');
const R=path.join(__dirname,'..'),SAB=process.env.SAB||'';let bad=0;
const ok=(c,t,why)=>{console.log((c?'  PASS  ':'  FAIL  ')+t+(c||!why?'':'\n          '+why));if(!c)bad++;};
const files=execFileSync('git',['ls-files','-z','--cached','--others','--exclude-standard'],{cwd:R,encoding:'utf8',maxBuffer:1<<26}).split('\0').filter(f=>f&&fs.existsSync(path.join(R,f)));
const text=f=>/\.(png|jpe?g|webp|ico|woff2?|ttf|zip|fwsc|wasm|mp4|mov|wav|elf|bin|gif|pdf|lock)$/i.test(f)?'':fs.readFileSync(path.join(R,f),'utf8');
const T=new Map(files.map(f=>[f,text(f)]));
if(SAB==='gpl')T.set('learn2.js',T.get('learn2.js')+'\n/* SPDX-License-Identifier: GPL-3.0-only */');
if(SAB==='pat')T.set('index.html',T.get('index.html')+'\n<!-- from the casio set -->');
if(SAB==='lic')T.set('LICENSE.txt','MIT License');
/* the old firmware on SLOOP, its LAB builds, our own notes, and the lists that name other people's licences */
const ALLOW=[/^fm1\/firmware\//,/^fm1\/README\.md$/,/^fm1-lab\//,/^downloads\/FM-1\//,/^_docs\//,/^_dev\/(dev-ours\.js|SUITES\.md)$/,/^\.claude\//,/^README\.txt$/,/^(LICENSE\.txt|NOTICE|THIRD-PARTY\.md)$/,/^vst\/(installer\/THIRD-PARTY-NOTICES\.txt|tools\/gen-notices\.py)$/,/^app\/package-lock\.json$/];
const gpl=[...T].filter(([f,s])=>!ALLOW.some(a=>a.test(f))&&/\bA?GPL|General Public Licen/i.test(s)).map(([f])=>f);
ok(!gpl.length,'nothing outside the old FM-1 firmware says GPL ('+files.length+' files read)',gpl.slice(0,8).join(', '));
const pat=[...T].filter(([f,s])=>/^_patterns\//.test(f)||(!/^(_docs|_dev|\.claude)\//.test(f)&&!/^THIRD-PARTY\.md$/.test(f)&&/\bcasio\b|muted\.io|free-midi-chords|omni-?84/i.test(s))).map(([f])=>f);
ok(!pat.length,'no borrowed pattern library, and nothing shipped names one',pat.slice(0,8).join(', '));
ok(/All rights reserved/i.test(T.get('LICENSE.txt')||''),'LICENSE.txt is all rights reserved');
ok(/license\s*=\s*"LicenseRef-FlahMusic"/.test(T.get('vst/Cargo.toml')||''),'the plugin says so too');
const app=[...T].filter(([f])=>/^fm1\/app\/.*\.(c|h|toml)$/.test(f));
if(SAB==='sloop')app.push(['fm1/app/x.c','trk[TRK_DRUM].p[P_PAN]']);
if(app.length){
  const only=/\bTRK_DRUM\b|\btrk\[|\bfm6_|\bsong\.g\[|\bfelucca_dbg\b|\bGP\[|\bcz_|\bpreset_t\b|\bP_DIST\b/,hit=app.filter(([,s])=>only.test(s)).map(([f,s])=>f+': '+s.match(only)[0]);
  ok(!hit.length,'the new FM-1 app stands on its own: none of SLOOP\'s names in it',hit.join(', '));
  ok(!app.some(([f,s])=>/\.toml$/.test(f)&&/^\s*link\s*=\s*true/m.test(s)),'Ableton Link (GPL) is off in the new FM-1 app');
}
console.log(bad?bad+' FAILURE(S)':'everything we ship is ours to sell, or listed');process.exit(bad?1:0);
