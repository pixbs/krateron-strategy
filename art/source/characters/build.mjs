// The pages: index.html with the first five, story.html with the figures of the stories, from template.html, the poses and the letters of the game. The 3D tab needs turn/, see README.md
import fs from 'fs';import {FIRST,STORY} from './moods.mjs';
const F={};let cur;for(const l of fs.readFileSync('../../../crates/kit/sprites/letters.txt','utf8').split(/\r?\n/)){const m=l.match(/^(\S+) (\d+) (\d+)$/);if(m){cur=m[1]==='space'?' ':m[1];F[cur]=[+m[2],[]]}else if(l&&cur)F[cur][1].push([...l].reduce((a,c,i)=>a|(c!=='.')<<i,0))}
const h=fs.readFileSync('template.html','utf8'),poses=JSON.parse(fs.readFileSync('poses.json','utf8')),use={};for(const c of h)if(F[c])use[c]=F[c];
const scene=n=>'data:image/png;base64,'+fs.readFileSync('scene-'+n+'.png').toString('base64');
for(const[file,set]of[['index.html',FIRST],['story.html',STORY]]){let page=h;for(const[k,v]of[['/*FONT*/',JSON.stringify(use)],['/*SCENE*/',JSON.stringify(['talk','win','loss'].map(scene))],['/*MOVE*/',JSON.stringify(Object.fromEntries(set.map(n=>[n,poses[n]])))],['/*GAP*/','1']])page=page.replace(k,()=>v);fs.writeFileSync(file,page)}
