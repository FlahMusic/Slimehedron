// A static file server for the suites: node _dev/serve.js [port] (default 8765), serving the project folder.
// Python's http.server wedged twice on 2026-12-07 (Windows): after one browser context, the next one's index.html
// never loaded (the previous commit too, so not the app). This one has not, and loads the page in ~0.4 s, not ~4.5 s.
const http=require('http'),fs=require('fs'),path=require('path');
const root=path.resolve(__dirname,'..'),port=+(process.argv[2]||8765);
const T={'.html':'text/html','.js':'text/javascript','.mjs':'text/javascript','.css':'text/css','.json':'application/json',
  '.png':'image/png','.jpg':'image/jpeg','.webp':'image/webp','.svg':'image/svg+xml','.woff2':'font/woff2','.woff':'font/woff',
  '.wasm':'application/wasm','.mp3':'audio/mpeg','.wav':'audio/wav','.ogg':'audio/ogg','.txt':'text/plain','.fwsc':'application/octet-stream'};
http.createServer((q,r)=>{let p;try{p=decodeURIComponent(q.url.split('?')[0]);}catch(e){r.writeHead(400);return r.end();}
  if(p.endsWith('/'))p+='index.html';const f=path.join(root,p);
  if(!f.startsWith(root)){r.writeHead(403);return r.end();}
  fs.readFile(f,(e,d)=>{if(e){r.writeHead(404);return r.end();}r.writeHead(200,{'Content-Type':T[path.extname(f).toLowerCase()]||'application/octet-stream'});r.end(d);});
}).listen(port,'127.0.0.1',()=>console.log('serving '+root+' on http://127.0.0.1:'+port));
