// look/: every character calm, in its eight moods, and from four sides; "-story" are the figures of the stories. node look.mjs
import {Worker,isMainThread,parentPort} from 'worker_threads';import fs from 'fs';import {write} from './png.mjs';import {render,W,H} from './carve.mjs';import {MOODS,NAMES,FIRST,STORY} from './moods.mjs';
const HEX=['0c0a1e','211f50','363a82','4a6896','5f98a8','8fbac4','c3dcdf','eff9f7'].map(h=>[0,2,4].map(i=>parseInt(h.substr(i,2),16)));
const sheets=(N,end)=>({
 ['calm'+end]:[3,N.map(n=>({n}))],
 ['moods'+end]:[2,['calm',...NAMES].flatMap(m=>N.map(n=>m==='calm'?{n}:{n,o:{st:MOODS[n][m].loop[1]}}))],
 ['sides'+end]:[2,[0,1.57,3.14,4.71].flatMap(yaw=>N.map(n=>({n:n==='hood'?'hood3':n,o:{turn:true,yaw}})))]});
if(isMainThread){fs.mkdirSync('look',{recursive:true});for(const[name,[S,J]]of Object.entries({...sheets(FIRST,''),...sheets(STORY,'-story')})){
 const B=[];let q=0;await Promise.all([...Array(6)].map(()=>new Promise((ok,no)=>{const w=new Worker(new URL(import.meta.url));let i;const next=()=>{if(q>=J.length){w.terminate();return ok()}i=q++;w.postMessage(J[i])};w.on('message',b=>{B[i]=b;next()});w.on('error',no);next()})));
 write('look/'+name+'.png',W*S*5,H*S*J.length/5,(x,y)=>{const v=B[(x/S/W|0)+5*(y/S/H|0)][((y/S|0)%H)*W+(x/S|0)%W];return HEX[v<8?v:4]})}}
else parentPort.on('message',({n,o})=>parentPort.postMessage(render(n,o)));
