// look/: every character calm, in its eight moods, and from four sides; "-story" are the figures of the stories. node look.mjs
// One with files of its own: its eight moods in two rows, then its four sides. node look.mjs <name>
import {Worker,isMainThread,parentPort} from 'worker_threads';import fs from 'fs';import {write} from './png.mjs';import {render,W,H} from './carve.mjs';import {MOODS,NAMES,FIRST,STORY} from './moods.mjs';
const HEX=['0c0a1e','211f50','363a82','4a6896','5f98a8','8fbac4','c3dcdf','eff9f7'].map(h=>[0,2,4].map(i=>parseInt(h.substr(i,2),16)));
const pose=(n,m)=>m==='calm'?{n}:{n,o:{st:MOODS[n][m].loop[1]}},SIDES=[0,1.57,3.14,4.71],own=process.argv[2];
const sheets=(N,end)=>({
 ['calm'+end]:[2,N.map(n=>({n}))],
 ['moods'+end]:[1,['calm',...NAMES].flatMap(m=>N.map(n=>pose(n,m)))],
 ['sides'+end]:[1,SIDES.flatMap(yaw=>N.map(n=>({n:n==='hood'?'hood3':n,o:{turn:true,yaw}})))]});
if(isMainThread){fs.mkdirSync('look',{recursive:true});for(const[name,[S,J]]of Object.entries(own?{[own]:[1,[...['calm',...NAMES].map(m=>pose(own,m)),...SIDES.map(yaw=>({n:own,o:{turn:true,yaw}}))]]}:{...sheets(FIRST,''),...sheets(STORY,'-story')})){
 const B=[];let q=0;await Promise.all([...Array(3)].map(()=>new Promise((ok,no)=>{const w=new Worker(new URL(import.meta.url));let i;const next=()=>{if(q>=J.length){w.terminate();return ok()}i=q++;w.postMessage(J[i])};w.on('message',b=>{B[i]=b;next()});w.on('error',no);next()})));
 const wide=own?4:5;write('look/'+name+'.png',W*S*wide,H*S*J.length/wide,(x,y)=>{const v=B[(x/S/W|0)+wide*(y/S/H|0)][((y/S|0)%H)*W+(x/S|0)%W];return HEX[v<8?v:4]})}}
else parentPort.on('message',({n,o})=>parentPort.postMessage(render(n,o)));
