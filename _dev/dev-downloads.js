// downloads/ is the one folder Flah takes builds from (2026-12-23): is everything in it the newest? No browser. Run after the commit.
const {execFileSync}=require('child_process'),fs=require('fs'),path=require('path'),crypto=require('crypto');
const R=path.join(__dirname,'..'),git=(...a)=>execFileSync('git',a,{cwd:R,encoding:'utf8'}).trim();
let bad=0;const ok=(c,t)=>{console.log((c?'  PASS  ':'  FAIL  ')+t);if(!c)bad++;};
const fresh=(what,file,src)=>{   /* no source commit after the build's own, and nothing edited since */
  const built=git('log','-1','--format=%H','--',file),later=built?git('log','--oneline',built+'..HEAD','--',...src):'never committed',open=git('status','--porcelain','--',...src);
  ok(!later&&!open,what+' is built from the newest source'+(later?' (since then: '+later.split('\n')[0].slice(0,70)+')':'')+(open?' (not committed: '+open.split('\n')[0]+')':''));};
fresh('the plugin zip','downloads/Slimehedron-VST3.zip',['vst/slimehedron-core/src','vst/slimehedron-plugin/src','vst/slimehedron-plugin/ui','vst/vst3','vst/installer']);
fresh('the plugin installer','downloads/Slimehedron-Setup.exe',['vst/slimehedron-core/src','vst/slimehedron-plugin/src','vst/slimehedron-plugin/ui','vst/vst3','vst/installer']);
/* the FM-1 builds: a change can leave a file byte for byte the same (git would not record it), so the build script writes the
   sources' hash and each file's into fm1/BUILT.txt, compared here */
const hash=b=>crypto.createHash('sha256').update(b).digest('hex'),F=n=>path.join(R,'fm1',n),pick=(d,re)=>fs.readdirSync(F(d)).filter(n=>re.test(n)).map(n=>d+'/'+n);
const built=fs.existsSync(F('BUILT.txt'))?fs.readFileSync(F('BUILT.txt'),'utf8'):'';const shaOf=n=>hash(fs.readFileSync(path.join(R,'downloads/FM-1',n+'.fwsc')));
/* the two on the old base are frozen since 2026-12-29 (all work goes to fm1/app): the file must be the one that was recorded, not newer */
for(const n of ['slimehedron-fm1','slimehedron-fm1-WILD'])ok(built.split(/\r?\n/).some(l=>l.startsWith(n+' ')&&l.endsWith(' '+shaOf(n))),n+'.fwsc is the frozen build BUILT.txt names'),ok(!git('status','--porcelain','--','downloads/FM-1/'+n+'.fwsc'),n+'.fwsc is committed');
/* the rebuilt firmware (fm1/app, a base we may sell on): the same, with build.sh's own list of sources */
const nsrc=[...pick('core',/\.[ch]$/),...pick('app',/\.[ch]$/),...pick('app/inc',/\.h$/),'app/VERSION','app/fm1.toml','app/words.tsv','app/build.sh','firmware/floatify.py'].sort((a,b)=>a<b?-1:1),nh=hash(Buffer.concat(nsrc.map(n=>Buffer.concat([Buffer.from(n+'\n'),Buffer.from(fs.readFileSync(F(n)).filter(c=>c!==13))]))));
for(const n of ['slimehedron-fm1-NEW','slimehedron-fm1-NEW-WILD'])ok(built.split(/\r?\n/).includes([n,nh,shaOf(n)].join(' ')),n+'.fwsc is built from the newest source'),ok(!git('status','--porcelain','--','downloads/FM-1/'+n+'.fwsc'),n+'.fwsc is committed'),
  ok(fs.readFileSync(path.join(R,'downloads/FM-1/VERSIONS.txt'),'utf8').includes(shaOf(n)),n+'.fwsc is in VERSIONS.txt');
const sha=shaOf('slimehedron-fm1'),wild=shaOf('slimehedron-fm1-WILD');
const reg=JSON.parse(fs.readFileSync(path.join(R,'fm1-lab/firmwares.json'),'utf8')),def=reg.firmwares.find(f=>f.id===reg.default);
ok(def.sha256===sha,'the FM-1 file is the build the FM-1 LAB starts with ('+def.id+')');
ok((fs.readFileSync(path.join(R,'downloads/FM-1/VERSIONS.txt'),'utf8').match(/sha256 ([0-9a-f]{64})/)||[])[1]===sha,'the top entry of VERSIONS.txt is this file');
ok(fs.readFileSync(path.join(R,'downloads/FM-1/VERSIONS.txt'),'utf8').includes(wild)&&reg.firmwares.some(f=>f.sha256===wild),'the WILD file is in VERSIONS.txt and in the FM-1 LAB');
console.log(bad?bad+' FAILURE(S)':'downloads/ is up to date');process.exit(bad?1:0);
