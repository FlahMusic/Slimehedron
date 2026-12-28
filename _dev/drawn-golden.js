// Writes vst/slimehedron-core/src/tank/drawn_golden.txt: a cat's head and a squiggle worked out by the site's doodle.js, as the
// plugin's window hands them over, and a few samples of each wall's ring, for the core's test. Run after changing doodle.js.
const D=require('../doodle.js'),fs=require('fs'),path=require('path');
const cat=[[0,-600,-300],[-520,-900],[-260,-560],[0,-600],[260,-560],[520,-900],[600,-300],[560,300],[250,650],[-250,650],[-560,300],[-600,-300]];cat[0]=[-600,-300];
const S=[];for(let i=0;i<=40;i++)S.push([Math.round(420*Math.cos(i*0.23)*(1+i/60)),Math.round(-900+45*i)]);
const out=[];
for(const [name,c,p] of [['cat',1,cat],['squiggle',4,S]]){const G=D.outline([p]),M=D.solve(G.poly);
  const amps=D.spots(G.poly).map(q=>D.mix(M,q[0],q[1]).map(a=>a.toFixed(4)).join(',')).join(';');
  const text=[G.poly.map(q=>q[0].toFixed(5)+','+q[1].toFixed(5)).join(','),M.ratio.map(r=>r.toFixed(5)).join(','),amps,D.scale(M).join(','),c+','+p.flat().join(',')].join('/');
  out.push(name,text);
  D.spots(G.poly).forEach(q=>{const r=D.ring(M,q[0],q[1],44100);out.push([100,1000,5000,20000,60000].map(i=>r[i].toFixed(5)).join(' '));});out.push('');}
fs.writeFileSync(path.join(__dirname,'../vst/slimehedron-core/src/tank/drawn_golden.txt'),out.join('\n'));console.log('drawn_golden.txt written');
