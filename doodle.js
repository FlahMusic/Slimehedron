// ============================================================================================
//  DRAW ANYTHING AND IT RINGS (ADR 0021). A drawing becomes the tank, and its sound is worked out from its shape.
//    1. outline(strokes)  the scribble, thick as a crayon, filled in: its outer edge is a closed shape of 8 to 26 walls
//    2. solve(poly)       that shape as a drum skin held at its edge: the wave equation's own modes (how it can shake) and
//                         how fast each one shakes. Mark Kac 1966, "Can one hear the shape of a drum?" (Amer. Math. Monthly 73:1).
//                         Five-point Laplacian; the edge between two grid points by Gibou et al. 2002 (J. Comput. Phys. 176:205),
//                         which stays symmetric; the lowest modes by subspace iteration on a banded Cholesky factor.
//    3. ring(i)           what you hear when wall i is hit: every mode, as loud as it moves there, dying away
//  No page, no canvas and no sound in this part: node reads it too (_dev/dev-doodle.js).
// ============================================================================================
(function(root){'use strict';
const NG=40,NM=16,LINE=0.05;
const inside=(x,y,v)=>{let c=false;for(let i=0,j=v.length-1;i<v.length;j=i++){const a=v[i],b=v[j];if((a[1]>y)!==(b[1]>y)&&x<(b[0]-a[0])*(y-a[1])/(b[1]-a[1])+a[0])c=!c;}return c;};
const segD=(x,y,a,b)=>{const ex=b[0]-a[0],ey=b[1]-a[1],L=ex*ex+ey*ey||1e-12,t=Math.max(0,Math.min(1,((x-a[0])*ex+(y-a[1])*ey)/L));return Math.hypot(x-a[0]-t*ex,y-a[1]-t*ey);};
const area=v=>{let s=0;for(let i=0;i<v.length;i++){const a=v[i],b=v[(i+1)%v.length];s+=a[0]*b[1]-b[0]*a[1];}return s/2;};
const cross=(a,b,c)=>(b[0]-a[0])*(c[1]-a[1])-(b[1]-a[1])*(c[0]-a[0]);
function simple(v){const n=v.length;for(let i=0;i<n;i++)for(let j=i+2;j<n;j++){if(i===0&&j===n-1)continue;const a=v[i],b=v[i+1],c=v[j],d=v[(j+1)%n];
  if(cross(a,b,c)*cross(a,b,d)<0&&cross(c,d,a)*cross(c,d,b)<0)return false;}return true;}
function rdp(p,tol){if(p.length<3)return p.slice();let k=0,m=0;const a=p[0],b=p[p.length-1];for(let i=1;i<p.length-1;i++){const d=segD(p[i][0],p[i][1],a,b);if(d>m){m=d;k=i;}}
  return m<=tol?[a,b]:rdp(p.slice(0,k+1),tol).slice(0,-1).concat(rdp(p.slice(k),tol));}
// strokes: [[[x,y],...],...] in any units, y down. Returns {poly, map}: the walls' corners within -1..1, and the map a drawn point goes through
function outline(strokes){
  const all=strokes.flat();if(all.length<2)return null;
  let x0=1e9,y0=1e9,x1=-1e9,y1=-1e9;for(const p of all){x0=Math.min(x0,p[0]);x1=Math.max(x1,p[0]);y0=Math.min(y0,p[1]);y1=Math.max(y1,p[1]);}
  const span=Math.max(x1-x0,y1-y0);if(!(span>0))return null;
  const G=132,PAD=18,k=(G-2*PAD)/span,mx=(x0+x1)/2,my=(y0+y1)/2,q=strokes.map(s=>s.map(p=>[(p[0]-mx)*k+G/2,(p[1]-my)*k+G/2]));
  let best=null;
  for(const w of [LINE,0.1]){   // a line that closes nothing (an S, a zigzag) is drawn fatter, so there is room inside it
    const r=w*(G-2*PAD),M=new Uint8Array(G*G);
    const put=(a,b)=>{const X0=Math.max(1,Math.floor(Math.min(a[0],b[0])-r)),X1=Math.min(G-2,Math.ceil(Math.max(a[0],b[0])+r)),Y0=Math.max(1,Math.floor(Math.min(a[1],b[1])-r)),Y1=Math.min(G-2,Math.ceil(Math.max(a[1],b[1])+r));
      for(let y=Y0;y<=Y1;y++)for(let x=X0;x<=X1;x++)if(segD(x,y,a,b)<=r)M[y*G+x]=1;};
    for(const s of q){for(let i=0;i<Math.max(1,s.length-1);i++)put(s[i],s[Math.min(i+1,s.length-1)]);
      const a=s[0],b=s[s.length-1];if(s.length>2&&Math.hypot(a[0]-b[0],a[1]-b[1])<0.22*(G-2*PAD))put(b,a);}   // nearly closed is closed
    let ink=0;for(const v of M)ink+=v;
    const out=new Uint8Array(G*G),st=[0];out[0]=1;while(st.length){const c=st.pop(),x=c%G,y=(c/G)|0;for(const [dx,dy] of [[1,0],[-1,0],[0,1],[0,-1]]){const X=x+dx,Y=y+dy;if(X<0||Y<0||X>=G||Y>=G)continue;const d=Y*G+X;if(!out[d]&&!M[d]){out[d]=1;st.push(d);}}}
    // the biggest piece is the tank (a dot beside it is only a drawing)
    const id=new Int32Array(G*G);let n=0,bn=0,bs=0;for(let c=0;c<G*G;c++)if(!out[c]&&!id[c]){n++;let sz=0;const s2=[c];id[c]=n;while(s2.length){const e=s2.pop();sz++;for(const d of [e+1,e-1,e+G,e-G])if(!out[d]&&!id[d]){id[d]=n;s2.push(d);}}if(sz>bs){bs=sz;bn=n;}}
    const F=(x,y)=>x>=0&&y>=0&&x<G&&y<G&&id[y*G+x]===bn;
    // walk its edge along the cell borders, solid on the right
    let sx=0,sy=0;find:for(sy=0;sy<G;sy++)for(sx=0;sx<G;sx++)if(F(sx,sy))break find;
    const P=[];let x=sx,y=sy,d=0;const D=[[1,0],[0,1],[-1,0],[0,-1]],R=[[0,0],[-1,0],[-1,-1],[0,-1]],L=[[0,-1],[0,0],[-1,0],[-1,-1]];
    for(let it=0;it<G*G*2;it++){P.push([x,y]);if(F(x+L[d][0],y+L[d][1]))d=(d+3)%4;else if(!F(x+R[d][0],y+R[d][1]))d=(d+1)%4;x+=D[d][0];y+=D[d][1];if(x===sx&&y===sy)break;}
    // round the cells off, then the fewest corners that still follow it
    const N=P.length,S=P.map((_,i)=>{let a=0,b=0;for(let j=-3;j<=3;j++){const e=P[(i+j+N)%N];a+=e[0];b+=e[1];}return [a/7,b/7];});
    let far=0,fd=-1;for(let i=0;i<N;i++){const e=Math.hypot(S[i][0]-S[0][0],S[i][1]-S[0][1]);if(e>fd){fd=e;far=i;}}
    let V=null;for(let tol=1.1;tol<14;tol*=1.22){const a=rdp(S.slice(0,far+1),tol),b=rdp(S.slice(far).concat([S[0]]),tol);V=a.slice(0,-1).concat(b.slice(0,-1));if(V.length<=26&&simple(V))break;}
    if(!V||V.length<3||!simple(V))continue;
    best={V,share:bs/((x1-x0+span*0.1)*k*((y1-y0+span*0.1)*k)),hollow:bs>ink*1.25};if(best.hollow)break;}
  if(!best)return null;
  let V=best.V,a0=1e9,a1=-1e9,b0=1e9,b1=-1e9;for(const p of V){a0=Math.min(a0,p[0]);a1=Math.max(a1,p[0]);b0=Math.min(b0,p[1]);b1=Math.max(b1,p[1]);}
  const s=2/Math.max(a1-a0,b1-b0),cx=(a0+a1)/2,cy=(b0+b1)/2;V=V.map(p=>[(p[0]-cx)*s,(p[1]-cy)*s]);if(area(V)<0)V.reverse();
  while(V.length<8){let j=0,m=0;for(let i=0;i<V.length;i++){const a=V[i],b=V[(i+1)%V.length],l=Math.hypot(b[0]-a[0],b[1]-a[1]);if(l>m){m=l;j=i;}}const a=V[j],b=V[(j+1)%V.length];V.splice(j+1,0,[(a[0]+b[0])/2,(a[1]+b[1])/2]);}   // enough walls for a tune
  return {poly:V,map:p=>[(((p[0]-mx)*k+G/2)-cx)*s,(((p[1]-my)*k+G/2)-cy)*s]};}
// ---- the drum ----
function jacobi(A,n){const V=new Float64Array(n*n);for(let i=0;i<n;i++)V[i*n+i]=1;
  for(let sw=0;sw<30;sw++){let off=0;for(let p=0;p<n;p++)for(let q=p+1;q<n;q++)off+=A[p*n+q]**2;if(off<1e-20)break;
    for(let p=0;p<n;p++)for(let q=p+1;q<n;q++){const g=A[p*n+q];if(Math.abs(g)<1e-14)continue;const th=(A[q*n+q]-A[p*n+p])/(2*g),t=Math.sign(th||1)/(Math.abs(th)+Math.sqrt(th*th+1)),c=1/Math.sqrt(t*t+1),s=t*c;
      for(let k=0;k<n;k++){const a=A[k*n+p],b=A[k*n+q];A[k*n+p]=c*a-s*b;A[k*n+q]=s*a+c*b;}
      for(let k=0;k<n;k++){const a=A[p*n+k],b=A[q*n+k];A[p*n+k]=c*a-s*b;A[q*n+k]=s*a+c*b;}
      for(let k=0;k<n;k++){const a=V[k*n+p],b=V[k*n+q];V[k*n+p]=c*a-s*b;V[k*n+q]=s*a+c*b;}}}
  return {w:Array.from({length:n},(_,i)=>A[i*n+i]),V};}
function solve(poly,ng,nm){const N=ng||NG,M0=nm||NM,h=2/N,g=N+1,id=new Int32Array(g*g).fill(-1),pt=[];
  for(let j=0;j<g;j++)for(let i=0;i<g;i++){const x=-1+i*h+1e-7,y=-1+j*h+1.3e-7;if(inside(x,y,poly)){id[j*g+i]=pt.length;pt.push([x,y,i,j]);}}
  const n=pt.length,M=Math.min(M0,Math.floor(n/3));if(n<24)return null;
  const cut=(x,y,dx,dy)=>{let t=1;for(let i=0;i<poly.length;i++){const a=poly[i],b=poly[(i+1)%poly.length],ex=b[0]-a[0],ey=b[1]-a[1],den=dx*ey-dy*ex;if(Math.abs(den)<1e-12)continue;
    const u=((a[0]-x)*ey-(a[1]-y)*ex)/den,v=((a[0]-x)*dy-(a[1]-y)*dx)/den;if(u>=0&&u<t&&v>=-1e-9&&v<=1+1e-9)t=u;}return Math.max(0.03,t);};
  let bw=1;const dia=new Float64Array(n),nb=[];pt.forEach((p,k)=>{let d=0;for(const [a,b] of [[1,0],[-1,0],[0,1],[0,-1]]){const I=p[2]+a,J=p[3]+b,q=I<0||J<0||I>=g||J>=g?-1:id[J*g+I];
      if(q<0)d+=1/cut(p[0],p[1],a*h,b*h);else{d+=1;if(q<k){nb.push([k,q]);bw=Math.max(bw,k-q);}}}dia[k]=d;});
  const w=bw+1,C=new Float64Array(n*w);for(let k=0;k<n;k++)C[k*w+bw]=dia[k];for(const [a,b] of nb)C[a*w+bw-(a-b)]=-1;
  for(let i=0;i<n;i++)for(let j=Math.max(0,i-bw);j<=i;j++){let s=C[i*w+bw-(i-j)];const lo=Math.max(0,i-bw,j-bw);const ci=i*w+bw-i,cj=j*w+bw-j;for(let k=lo;k<j;k++)s-=C[ci+k]*C[cj+k];C[ci+j]=i===j?Math.sqrt(Math.max(1e-12,s)):s/C[cj+j];}
  const m=Math.min(n,M+8);let sd=7,X=[];for(let c=0;c<m;c++){const v=new Float64Array(n);for(let i=0;i<n;i++){sd=(sd*16807)%2147483647;v[i]=sd/2147483647-0.5;}X.push(v);}
  let lam=[];const dot=(a,b)=>{let s=0;for(let i=0;i<n;i++)s+=a[i]*b[i];return s;};
  for(let it=0;it<14;it++){
    for(const v of X){for(let i=0;i<n;i++){let s=v[i];const c=i*w+bw-i;for(let k=Math.max(0,i-bw);k<i;k++)s-=C[c+k]*v[k];v[i]=s/C[c+i];}
      for(let i=n-1;i>=0;i--){const c=i*w+bw-i,t=v[i]/=C[c+i];for(let k=Math.max(0,i-bw);k<i;k++)v[k]-=C[c+k]*t;}}
    for(let r=0;r<2;r++)for(let a=0;a<m;a++){for(let b=0;b<a;b++){const s=dot(X[a],X[b]);for(let i=0;i<n;i++)X[a][i]-=s*X[b][i];}const l=1/Math.sqrt(dot(X[a],X[a])||1);for(let i=0;i<n;i++)X[a][i]*=l;}
    const AX=X.map(v=>{const o=new Float64Array(n);for(let i=0;i<n;i++)o[i]=dia[i]*v[i];for(const [a,b] of nb){o[a]-=v[b];o[b]-=v[a];}return o;}),A=new Float64Array(m*m);
    for(let a=0;a<m;a++)for(let b=a;b<m;b++)A[a*m+b]=A[b*m+a]=dot(X[a],AX[b]);
    const E=jacobi(A,m),or=E.w.map((_,i)=>i).sort((a,b)=>E.w[a]-E.w[b]),was=lam;lam=or.map(i=>E.w[i]);
    X=or.map(c=>{const o=new Float64Array(n);for(let a=0;a<m;a++){const s=E.V[a*m+c],v=X[a];for(let i=0;i<n;i++)o[i]+=s*v[i];}return o;});
    if(it>3&&was.length&&lam.slice(0,M).every((l,i)=>Math.abs(l-was[i])<1e-4*l))break;}
  const phi=[],ratio=[],lift=[];for(let c=0;c<M;c++){const f=new Float32Array(g*g);let s=0,mx=0;for(let i=0;i<n;i++){const e=X[c][i];s+=e;if(Math.abs(e)>Math.abs(mx))mx=e;}
    const sg=mx<0?-1:1,sc=sg*Math.sqrt(n);for(let i=0;i<n;i++)f[pt[i][3]*g+pt[i][2]]=X[c][i]*sc;phi.push(f);lift.push(Math.abs(s)/Math.sqrt(n));ratio.push(Math.sqrt(lam[c]/lam[0]));}
  return {n:N,g,h,phi,ratio,lift,k0:Math.sqrt(lam[0])/h,id};}
function at(D,m,x,y){const u=Math.max(0,Math.min(D.n-1e-6,(x+1)/D.h)),v=Math.max(0,Math.min(D.n-1e-6,(y+1)/D.h)),i=u|0,j=v|0,a=u-i,b=v-j,f=D.phi[m],g=D.g;
  return (f[j*g+i]*(1-a)+f[j*g+i+1]*a)*(1-b)+(f[(j+1)*g+i]*(1-a)+f[(j+1)*g+i+1]*a)*b;}
// how loud each mode is when the skin is hit at (x, y): as far as it moves there; the ones that push air as a whole carry
// furthest; quick ones a little less. The lowest is never under the rest: it is the note the band is in tune with.
function mix(D,x,y){const L=Math.max(...D.lift),a=D.ratio.map((r,m)=>Math.abs(at(D,m,x,y))*(0.35+0.65*D.lift[m]/L)/Math.pow(r,0.7));let mx=0;for(let i=1;i<a.length;i++)mx=Math.max(mx,a[i]);
  a[0]=Math.max(a[0],mx*1.15,1e-6);const s=a[0];return a.map((v,m)=>v/s*(m&&at(D,m,x,y)<0?-1:1));}
const BASE=261.6256;   // the note ring() is made at
function ring(D,x,y,sr){const A=mix(D,x,y),n=Math.round(sr*1.5),o=new Float32Array(n);
  A.forEach((a,m)=>{const w=2*Math.PI*BASE*D.ratio[m]/sr;if(Math.abs(a)<0.012||w>1.4)return;const T=1.25/Math.pow(D.ratio[m],1.15),k=Math.exp(-6.9078/(T*sr)),c=2*k*Math.cos(w),k2=k*k;let y1=-Math.sin(w)*a/k,y2=-Math.sin(2*w)*a/k2;
    for(let i=0;i<n;i++){const y0=c*y1-k2*y2;o[i]+=y0;y2=y1;y1=y0;}});
  const f=Math.round(sr*0.02);for(let i=0;i<f;i++)o[n-1-i]*=i/f;
  let e=0,p=0;const q=Math.round(sr*0.15);for(let i=0;i<n;i++){if(i<q)e+=o[i]*o[i];p=Math.max(p,Math.abs(o[i]));}
  const s=Math.min(0.577/Math.sqrt(e/q||1),2/(p||1));for(let i=0;i<n;i++)o[i]*=s;return o;}   // as loud as the triangle wave it stands in for
// THE DRAWING'S OWN SCALE: the pitches it rings at, folded into one octave. A sound made of odd partials is smooth in the
// scale made of the same partials (Sethares 1993, J. Acoust. Soc. Am. 94:1218). 5 to 7 notes, none nearer than 90 cents.
function scale(D){const c=[0];for(let m=1;m<D.ratio.length&&c.length<7;m++){const x=((1200*Math.log2(D.ratio[m]))%1200+1200)%1200;if(c.every(q=>{const d=Math.abs(q-x);return Math.min(d,1200-d)>=90;}))c.push(Math.round(x));}
  for(const x of [700,500,300,900,200])if(c.length<5&&c.every(q=>{const d=Math.abs(q-x);return Math.min(d,1200-d)>=90;}))c.push(x);return c.sort((a,b)=>a-b);}
// where each wall is hit: just inside its middle
const spots=p=>p.map((a,i)=>{const b=p[(i+1)%p.length],l=Math.hypot(b[0]-a[0],b[1]-a[1])||1;return [(a[0]+b[0])/2-(b[1]-a[1])/l*.06,(a[1]+b[1])/2+(b[0]-a[0])/l*.06];});
const thin=(p,tol)=>{if(p.length<3)return p;let k=0,d=0;p.forEach((q,i)=>{const e=Math.hypot(q[0]-p[0][0],q[1]-p[0][1]);if(e>d){d=e;k=i;}});return k<1||k===p.length-1?rdp(p,tol):rdp(p.slice(0,k+1),tol).slice(0,-1).concat(rdp(p.slice(k),tol));};
const API={outline,spots,thin,solve,at,mix,ring,scale,inside,simple,area,segD,BASE};
if(typeof module!=='undefined'&&module.exports)module.exports=API;else{root.DOODLE=API;root.DOOD={poly:null,K:1,wall:-1,wait:[],buf:[]};}
// the same file is its own worker: the sums (up to half a second) never hold up a frame
if(typeof importScripts==='function')root.onmessage=e=>{const m=e.data;let D=null;let rings=null;try{D=solve(m.poly);if(D)rings=spots(m.poly).map(p=>ring(D,p[0],p[1],44100));}catch(x){}root.postMessage({D,rings},rings?rings.map(r=>r.buffer):[]);};
})(typeof self!=='undefined'?self:this);
