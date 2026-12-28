// The page: index.html from template.html, the poses and the letters of the game. The 3D tab needs turn/, see README.md
import fs from 'fs';
const F={};let cur;for(const l of fs.readFileSync('../../../crates/kit/sprites/letters.txt','utf8').split(/\r?\n/)){const m=l.match(/^(\S+) (\d+) (\d+)$/);if(m){cur=m[1]==='space'?' ':m[1];F[cur]=[+m[2],[]]}else if(l&&cur)F[cur][1].push([...l].reduce((a,c,i)=>a|(c!=='.')<<i,0))}
let h=fs.readFileSync('template.html','utf8');const use={};for(const m of h.matchAll(/text:'([^']+)'/g))for(const c of m[1])use[c]=F[c];
const scene=n=>'data:image/png;base64,'+fs.readFileSync('scene-'+n+'.png').toString('base64');
for(const[k,v]of[['/*FONT*/',JSON.stringify(use)],['/*SCENE*/',JSON.stringify(['talk','win','loss'].map(scene))],['/*MOVE*/',fs.readFileSync('poses.json','utf8')],['/*GAP*/','1']])h=h.replace(k,()=>v);
fs.writeFileSync('index.html',h);
