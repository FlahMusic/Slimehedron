// ============================================================================================
//  THE SLIME ON THE GRAPHICS CARD (ADR 0024). One canvas under the tank's. Every drop adds two soft dots to a small field, a
//  tight one (where the slime is) and a wide one (how deep it is); the second pass cuts the field and lights it as wet jelly:
//  the crayon page bends through it, a rim of soap colours, a gloss, rings where a note hits, a glow round each ball.
//  No WebGL2, or only a software one: `on` is false and the page paints the slime itself (gooSkin).
// ============================================================================================
const GOO=(()=>{
  const cv=document.getElementById('goo'),MAX=2048,SHRINK=3;let how='';try{how=localStorage.getItem('slime-gl')||'';}catch(e){}   // (for the tests: 'any' takes a software one, 'off' none)
  const G={on:false,draw(){},clear(){},hit(){}};
  const gl=cv&&how!=='off'&&cv.getContext('webgl2',{alpha:true,premultipliedAlpha:true,antialias:false,depth:false,failIfMajorPerformanceCaveat:how!=='any'});
  if(!gl)return G;
  const calm=matchMedia('(prefers-reduced-motion:reduce)');
  const VS=`#version 300 es
in vec3 a;uniform vec2 res;uniform float wide;out float k;
void main(){gl_Position=vec4(a.x/res.x*2.-1.,1.-a.y/res.y*2.,0,1);gl_PointSize=a.z*2.*wide;k=wide;}`;
  const FS=`#version 300 es
precision highp float;in float k;out vec4 o;
void main(){vec2 p=gl_PointCoord*2.-1.;float d=dot(p,p);if(d>1.)discard;float n=max(0.,1.-d*k*k),w=1.-d;o=vec4(n*n*.2,w*w*.05,0,1);}`;
  const VQ=`#version 300 es
in vec2 q;out vec2 u;void main(){u=q*.5+.5;gl_Position=vec4(q,0,1);}`;
  const FQ=`#version 300 es
precision highp float;in vec2 u;out vec4 o;
uniform sampler2D f,bg;uniform vec2 px,res,at,win,art;uniform vec3 c,c2;uniform float t,s;uniform vec4 hit[6];uniform vec3 ball[10];uniform int nb;
vec4 F(vec2 p){return texture(f,p);}
vec3 page(vec2 p){float k=max(win.x/art.x,win.y/art.y);vec2 w=(p-win*.5)/(art*k)+.5;return mix(texture(bg,w).rgb,vec3(1),.1);}
void main(){vec2 d=px;
  float a=(F(u).r*4.+(F(u+vec2(d.x,0)).r+F(u-vec2(d.x,0)).r+F(u+vec2(0,d.y)).r+F(u-vec2(0,d.y)).r)*2.)/12.;
  float al=smoothstep(.10,.16,a);if(al<=0.){o=vec4(0);return;}
  vec2 d2=px*1.5;
  // the height: round at the rim (the tight field), a dome inside (the wide one)
  vec2 g1=vec2(F(u+vec2(d2.x,0)).r-F(u-vec2(d2.x,0)).r,F(u+vec2(0,d2.y)).r-F(u-vec2(0,d2.y)).r)*exp(-a*2.2);
  vec2 g2=vec2(F(u+vec2(d2.x*2.,0)).g-F(u-vec2(d2.x*2.,0)).g,F(u+vec2(0,d2.y*2.)).g-F(u-vec2(0,d2.y*2.)).g);
  vec2 g=g1*2.6+g2*1.5/(1.+F(u).g*.5);vec2 P=vec2(u.x,1.-u.y)*res;
  float ring=0.;
  for(int i=0;i<6;i++){float age=hit[i].z;if(age>1.2)continue;vec2 v=(P-hit[i].xy)/s;float r=length(v)+.001,w=age*330.,e=exp(-pow((r-w)/34.,2.))*exp(-age*2.6)*hit[i].w;ring+=e;g+=vec2(v.x,-v.y)/r*sin((r-w)*.13)*e*.55;}
  g+=vec2(sin(P.y/s*.031+t*1.1),cos(P.x/s*.027+t*.9))*.018;   // it is never quite still
  vec3 n=normalize(vec3(-g*1.5,1.));float rim=1.-n.z,deep=clamp(F(u).g*.55,0.,1.);
  vec3 back=page(at+P+vec2(n.x,-n.y)*s*(26.+30.*rim));
  float li=max(0.,dot(n,normalize(vec3(-.42,.58,.7))));
  vec3 body=mix(c,c2,clamp(.25-.45*n.y-.2*deep,0.,.8)),deepc=pow(c,vec3(1.7));
  float grain=dot(back,vec3(.3,.59,.11));                                          // the crayon's grain comes through, not its green
  vec3 col=mix(body*(.55+.52*grain),body,.35+.25*deep);col=mix(col,vec3(1),.20*li*(1.-rim));
  col=mix(col,deepc,smoothstep(.10,.7,rim)*(.50-.32*n.y));                         // the edge: the same colour, deeper
  col+=c2*.34*smoothstep(.12,.55,rim)*max(0.,-n.y);                                // light that came through, held at the foot
  vec3 soap=.5+.5*cos(6.2831*(rim*1.6+u.y*.7+t*.05+vec3(0.,.33,.67)));col+=(soap-.5)*smoothstep(.12,.6,rim)*.22;
  float sp=pow(max(0.,dot(n,normalize(vec3(-.27,.42,.87)))),38.)*.9+pow(max(0.,dot(n,normalize(vec3(.35,-.5,.79)))),22.)*.16;
  for(int i=0;i<nb;i++){vec2 v=(P-ball[i].xy)/s;col+=(c*.5+.4)*exp(-dot(v,v)/900.)*.45*ball[i].z;}
  col=col+(1.-col)*min(1.,sp*smoothstep(.12,.4,a))+c*ring*.22;
  al*=.92+.07*deep;o=vec4(clamp(col,0.,1.)*al,al);}`;
  const prog=(v,f)=>{const p=gl.createProgram();for(const [t,s] of [[gl.VERTEX_SHADER,v],[gl.FRAGMENT_SHADER,f]]){const h=gl.createShader(t);gl.shaderSource(h,s);gl.compileShader(h);if(!gl.getShaderParameter(h,gl.COMPILE_STATUS))console.error('goo: '+gl.getShaderInfoLog(h));gl.attachShader(p,h);}
    gl.linkProgram(p);if(!gl.getProgramParameter(p,gl.LINK_STATUS))return null;const u={};for(let i=0,n=gl.getProgramParameter(p,gl.ACTIVE_UNIFORMS);i<n;i++){const q=gl.getActiveUniform(p,i).name.replace('[0]','');u[q]=gl.getUniformLocation(p,q);}return {p,u};};
  let A,B,vb,qb,tex,fb,bg,art=null,fw=0,fh=0,dirty=false;const pts=new Float32Array(MAX*3),hits=[],hv=new Float32Array(24),bv=new Float32Array(30);
  function setup(){if(!gl.getExtension('EXT_color_buffer_float'))return false;   /* (asked for again after a lost context) */A=prog(VS,FS);B=prog(VQ,FQ);if(!A||!B)return false;vb=gl.createBuffer();qb=gl.createBuffer();gl.bindBuffer(gl.ARRAY_BUFFER,qb);gl.bufferData(gl.ARRAY_BUFFER,new Float32Array([-1,-1,3,-1,-1,3]),gl.STATIC_DRAW);
    tex=gl.createTexture();fb=gl.createFramebuffer();bg=gl.createTexture();fw=fh=0;gl.bindTexture(gl.TEXTURE_2D,bg);gl.texImage2D(gl.TEXTURE_2D,0,gl.RGBA,1,1,0,gl.RGBA,gl.UNSIGNED_BYTE,new Uint8Array([200,240,225,255]));if(art)page(art);return true;}
  function page(im){art=im;gl.bindTexture(gl.TEXTURE_2D,bg);gl.texImage2D(gl.TEXTURE_2D,0,gl.RGBA,gl.RGBA,gl.UNSIGNED_BYTE,im);for(const [k,v] of [[gl.TEXTURE_WRAP_S,gl.CLAMP_TO_EDGE],[gl.TEXTURE_WRAP_T,gl.CLAMP_TO_EDGE],[gl.TEXTURE_MIN_FILTER,gl.LINEAR]])gl.texParameteri(gl.TEXTURE_2D,k,v);}
  function field(){fw=Math.max(1,Math.ceil(cv.width/SHRINK));fh=Math.max(1,Math.ceil(cv.height/SHRINK));gl.bindTexture(gl.TEXTURE_2D,tex);gl.texImage2D(gl.TEXTURE_2D,0,gl.RGBA16F,fw,fh,0,gl.RGBA,gl.HALF_FLOAT,null);
    for(const [k,v] of [[gl.TEXTURE_WRAP_S,gl.CLAMP_TO_EDGE],[gl.TEXTURE_WRAP_T,gl.CLAMP_TO_EDGE],[gl.TEXTURE_MIN_FILTER,gl.LINEAR],[gl.TEXTURE_MAG_FILTER,gl.LINEAR]])gl.texParameteri(gl.TEXTURE_2D,k,v);
    gl.bindFramebuffer(gl.FRAMEBUFFER,fb);gl.framebufferTexture2D(gl.FRAMEBUFFER,gl.COLOR_ATTACHMENT0,gl.TEXTURE_2D,tex,0);return gl.checkFramebufferStatus(gl.FRAMEBUFFER)===gl.FRAMEBUFFER_COMPLETE;}
  G.on=setup()&&field();if(!G.on)return G;
  cv.addEventListener('webglcontextlost',e=>{e.preventDefault();G.on=false;});cv.addEventListener('webglcontextrestored',()=>{G.on=setup()&&field();});
  const im=new Image();im.onload=()=>{if(!gl.isContextLost())page(im);};im.src='/bg.webp';
  // a note hit the wall here (canvas pixels), this hard (0..1)
  G.hit=(x,y,f)=>{if(calm.matches)return;hits.unshift([x,y,performance.now(),f]);if(hits.length>6)hits.pop();};
  G.clear=()=>{if(!dirty)return;dirty=false;gl.bindFramebuffer(gl.FRAMEBUFFER,null);gl.clearColor(0,0,0,0);gl.clear(gl.COLOR_BUFFER_BIT);};
  // drops [x,y,z] put on the page by P, the tank's scale s, the two colours, the balls [x,y,glow] in canvas pixels
  G.draw=(drops,P,s,c,c2,balls)=>{if(!drops.length){G.clear();return;}
    if(Math.ceil(cv.width/SHRINK)!==fw||Math.ceil(cv.height/SHRINK)!==fh)field();
    const n=Math.min(MAX,drops.length),R=30*s/SHRINK;for(let i=0;i<n;i++){const d=drops[i],p=P(d[0],d[1],d[2]);pts[3*i]=p[0]/SHRINK;pts[3*i+1]=p[1]/SHRINK;pts[3*i+2]=R*(1-0.26*d[2]);}
    dirty=true;gl.bindFramebuffer(gl.FRAMEBUFFER,fb);gl.viewport(0,0,fw,fh);gl.clearColor(0,0,0,0);gl.clear(gl.COLOR_BUFFER_BIT);gl.enable(gl.BLEND);gl.blendFunc(gl.ONE,gl.ONE);
    gl.useProgram(A.p);gl.uniform2f(A.u.res,fw,fh);gl.uniform1f(A.u.wide,2.4);gl.bindBuffer(gl.ARRAY_BUFFER,vb);gl.bufferData(gl.ARRAY_BUFFER,pts.subarray(0,3*n),gl.DYNAMIC_DRAW);
    const a=gl.getAttribLocation(A.p,'a');gl.enableVertexAttribArray(a);gl.vertexAttribPointer(a,3,gl.FLOAT,false,0,0);gl.drawArrays(gl.POINTS,0,n);gl.disableVertexAttribArray(a);
    gl.bindFramebuffer(gl.FRAMEBUFFER,null);gl.viewport(0,0,cv.width,cv.height);gl.clear(gl.COLOR_BUFFER_BIT);gl.disable(gl.BLEND);gl.useProgram(B.p);
    gl.activeTexture(gl.TEXTURE1);gl.bindTexture(gl.TEXTURE_2D,bg);gl.activeTexture(gl.TEXTURE0);gl.bindTexture(gl.TEXTURE_2D,tex);gl.uniform1i(B.u.f,0);gl.uniform1i(B.u.bg,1);
    const now=performance.now(),dpr=devicePixelRatio||1,r=G.at||(G.at=cv.getBoundingClientRect());
    gl.uniform2f(B.u.px,1/fw,1/fh);gl.uniform2f(B.u.res,cv.width,cv.height);gl.uniform2f(B.u.at,r.left*dpr,r.top*dpr);gl.uniform2f(B.u.win,innerWidth*dpr,innerHeight*dpr);gl.uniform2f(B.u.art,art?art.naturalWidth:1,art?art.naturalHeight:1);
    gl.uniform3f(B.u.c,...c);gl.uniform3f(B.u.c2,...c2);gl.uniform1f(B.u.t,calm.matches?0:now/1000%1000);gl.uniform1f(B.u.s,s);
    for(let i=0;i<6;i++){const h=hits[i];hv.set(h?[h[0],h[1],(now-h[2])/1000,h[3]]:[0,0,9,0],4*i);}gl.uniform4fv(B.u.hit,hv);
    const m=Math.min(10,balls.length);for(let i=0;i<m;i++)bv.set(balls[i],3*i);gl.uniform3fv(B.u.ball,bv);gl.uniform1i(B.u.nb,m);
    gl.bindBuffer(gl.ARRAY_BUFFER,qb);const q=gl.getAttribLocation(B.p,'q');gl.enableVertexAttribArray(q);gl.vertexAttribPointer(q,2,gl.FLOAT,false,0,0);gl.drawArrays(gl.TRIANGLES,0,3);gl.disableVertexAttribArray(q);};
  return G;})();
