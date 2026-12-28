// movement and all-round views. node bake.mjs poses | node bake.mjs turn <robot>
import {Worker,isMainThread,workerData,parentPort} from 'worker_threads';import fs from 'fs';import zlib from 'zlib';import os from 'os';
import {render,W,H} from './carve.mjs';import {MOODS,NAMES} from './moods.mjs';
if(!isMainThread){parentPort.on('message',j=>{const o=render(j.n,j.o);parentPort.postMessage(j.o.bake?o:{r:o.map(v=>v===255?15:v)})})}
else{
 const run=async(J,n)=>{const out=[];let q=0;await Promise.all([...Array(n)].map(()=>new Promise((ok,no)=>{const w=new Worker(new URL(import.meta.url));let i;const next=()=>{if(q>=J.length){w.terminate();return ok()}i=q++;w.postMessage(J[i])};w.on('message',m=>{out[i]=m;next()});w.on('error',no);next()})));return out};
 const pack=R=>zlib.deflateRawSync(Buffer.concat(R.map(r=>Buffer.from(r.r))),{level:9}).toString('base64'),cpu=max=>Math.max(1,Math.min(max,os.cpus().length-2));
 if(process.argv[2]==='poses'){
  const P={ring:[],siren:[],knight:[],pilot:[],hood:[]};
  for(const t of[-2,-1,0,1,2])for(let s=0;s<3;s++)P.ring.push({tilt:t*.075,spin:s*Math.PI/18});
  for(let k=-3;k<=3;k++)P.siren.push({sw:k});
  for(const n of['knight','pilot'])for(const b of[0,.06])for(const y of[-2,-1,0,1,2])P[n].push({yaw:y*.075,nod:b});
  for(const y of[-1,0,1])for(let w=0;w<8;w++)P.hood.push({yaw:y*.07,wind:w/8});
  const at={};for(const n in P){at[n]={};for(const m of NAMES){const M=MOODS[n][m],k=P[n].length;P[n].push(M.in,...M.loop);at[n][m]=[k,M.loop.length]}}
  const only=process.argv[3];if(only)for(const n in P)if(n!==only)delete P[n];const J=Object.entries(P).flatMap(([n,l])=>l.map(st=>({n,o:{st,bake:true}}))),R=await run(J,only?3:cpu(8)),out={};let i=0;
  for(const[n,l]of Object.entries(P)){const r=R.slice(i,i+l.length);i+=l.length;out[n]={z:pack(r),an:r.map(q=>q.an[0]),n:l.length,at:at[n]}}
  fs.writeFileSync(only?'poses-'+only+'.json':'poses.json',JSON.stringify(out));console.log(Object.entries(out).map(([k,v])=>k+' '+v.n+' '+v.z.length).join(', '))}
 else{const n=process.argv[3],m=n==='hood'?'hood3':n,base={ring:[.36,.05],siren:[.62,.02],knight:[.44,.05],pilot:[.5,.05],hood:[.46,.05]}[n],CX={ring:52,siren:50,knight:52,pilot:52,hood:52}[n],CY={siren:60}[n];
  const J=[];for(const p of[-.17,0,.35])for(let k=0;k<48;k++)J.push({n:m,o:{turn:true,yaw:base[0]+k*Math.PI/24,pit:base[1]+p,view:{CX,...(CY?{CY}:{})}}});
  const R=await run(J,cpu(6));fs.mkdirSync('turn',{recursive:true});fs.writeFileSync('turn/'+n+'.json',JSON.stringify({W,H,yaws:48,pits:3,z:pack(R)}));console.log(n,fs.statSync('turn/'+n+'.json').size)}
}
