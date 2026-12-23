// downloads/ is the one folder Flah takes builds from (2026-12-23): is everything in it the newest? No browser. Run after the commit.
const {execFileSync}=require('child_process'),fs=require('fs'),path=require('path'),crypto=require('crypto');
const R=path.join(__dirname,'..'),git=(...a)=>execFileSync('git',a,{cwd:R,encoding:'utf8'}).trim();
let bad=0;const ok=(c,t)=>{console.log((c?'  PASS  ':'  FAIL  ')+t);if(!c)bad++;};
const fresh=(what,file,src)=>{   /* no source commit after the build's own, and nothing edited since */
  const built=git('log','-1','--format=%H','--',file),later=built?git('log','--oneline',built+'..HEAD','--',...src):'never committed',open=git('status','--porcelain','--',...src);
  ok(!later&&!open,what+' is built from the newest source'+(later?' (since then: '+later.split('\n')[0].slice(0,70)+')':'')+(open?' (not committed: '+open.split('\n')[0]+')':''));};
fresh('the plugin zip','downloads/Slimehedron-VST3.zip',['vst/slimehedron-core/src','vst/slimehedron-plugin/src','vst/slimehedron-plugin/ui','vst/vst3','vst/installer']);
fresh('the FM-1 firmware','downloads/FM-1/slimehedron-fm1.fwsc',['fm1/core','fm1/firmware/*.c','fm1/firmware/*.h','fm1/firmware/*.py','fm1/firmware/build-device.sh']);
const sha=crypto.createHash('sha256').update(fs.readFileSync(path.join(R,'downloads/FM-1/slimehedron-fm1.fwsc'))).digest('hex');
const reg=JSON.parse(fs.readFileSync(path.join(R,'fm1-lab/firmwares.json'),'utf8')),def=reg.firmwares.find(f=>f.id===reg.default);
ok(def.sha256===sha,'the FM-1 file is the build the FM-1 LAB starts with ('+def.id+')');
ok((fs.readFileSync(path.join(R,'downloads/FM-1/VERSIONS.txt'),'utf8').match(/sha256 ([0-9a-f]{64})/)||[])[1]===sha,'the top entry of VERSIONS.txt is this file');
console.log(bad?bad+' FAILURE(S)':'downloads/ is up to date');process.exit(bad?1:0);
