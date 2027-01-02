// Still pictures of the characters: modelled as solids, set into the game's four tones. node carve.mjs out.png scale a,b,c
import {Worker,isMainThread,workerData,parentPort} from 'worker_threads';import fs from 'fs';import {read,write} from './png.mjs';import {ROBOTS} from './robots.mjs';import {STORY} from './story.mjs';import {FIGURES} from './figures.mjs';
// Twice as large as the solids are measured, 208 x 256. No picture is ever stretched.
export const BIG=+process.env.BIG||2,W=104*BIG,H=128*BIG;
const {hypot,abs,max,min,sin,cos,atan2,sqrt,PI,round,floor}=Math;
const sm=(a,b,k)=>{const h=max(k-abs(a-b),0)/k;return min(a,b)-h*h*k*.25};
const el=(x,y,z,a,b,c)=>{const p=x/a,q=y/b,r=z/c,k=sqrt(p*p+q*q+r*r);if(k<1e-6)return-min(a,b,c);const s=p/a,t=q/b,u=r/c;return k*(k-1)/sqrt(s*s+t*t+u*u)};
const cap=(x,y,z,a,b,r,r2=r)=>{const d=[b[0]-a[0],b[1]-a[1],b[2]-a[2]],p=[x-a[0],y-a[1],z-a[2]];const h=max(0,min(1,(p[0]*d[0]+p[1]*d[1]+p[2]*d[2])/(d[0]**2+d[1]**2+d[2]**2)));return hypot(p[0]-d[0]*h,p[1]-d[1]*h,p[2]-d[2]*h)-r-(r2-r)*h};
const box=(x,y,z,a,b,c,r)=>{const p=abs(x)-a+r,q=abs(y)-b+r,s=abs(z)-c+r;return hypot(max(p,0),max(q,0),max(s,0))+min(max(p,q,s),0)-r};
const cylX=(x,y,z,r,h,e=.03)=>{const p=hypot(y,z)-r+e,q=abs(x)-h+e;return hypot(max(p,0),max(q,0))+min(max(p,q),0)-e};
const cylY=(x,y,z,r,h,e=.03)=>cylX(y,x,z,r,h,e);
const rot=(a,b,t)=>[a*cos(t)-b*sin(t),a*sin(t)+b*cos(t)];
// materials: 1 white shell, 2 glass, 3 dark cloth, 4 grey plate, 7 black, 8 light; more in story.mjs
let M=0;const add=(s,d,m)=>{if(d<s.d){s.d=d;s.m=m}};
const hose=(x,y,z,pts,r,n)=>{let b=9,t=0;for(let i=0;i+1<pts.length;i++){const d=cap(x,y,z,pts[i],pts[i+1],r);if(d<b)b=d}return b-.018*sin(n*(y*1.0+x*.4)*PI)};
function suit(s,x,y,z,o={}){const X=abs(x);
  let t=cap(X,y,z,[.15,-1.72,-.35],[1.18,-2.05,-.30],.34,.36);t=sm(t,el(x,y+2.75,z+.15,1.25,1.05,.72),.3);add(s,t,3);
  // shoulder plates
  const [a,b]=rot(X-1.16,y+1.78,.32);let p=box(a,b,z+.28,.42,.13,.46,.08);p=max(p,-(abs(a+.02)-.012-.0),-9);add(s,p,o.plate||1);add(s,box(a-.04,b+.20,z+.28,.40,.10,.42,.06),4);
  // straps, buckles
  const st=el(x,y+2.75,z+.15,1.30,1.10,.78);add(s,max(st,abs(X-.50)-.11),7);add(s,max(st-.05,abs(X-.50)-.13,abs(y+2.18)-.06),1);
  // console
  if(o.box!==0){add(s,box(x,y+2.45,z-.62,.30,.24,.14,.04),4);add(s,box(x-.09,y+2.38,z-.76,.13,.07,.03,.01),7);add(s,box(x+.16,y+2.38,z-.76,.04,.04,.03,.01),8)}
  // pack
  if(o.pack!==0){add(s,box(X-.62,y+1.55,z+1.02,.24,.62,.22,.06),4);add(s,box(X-.62,y+.98,z+1.02,.16,.08,.16,.04),1)}}
function helm(s,x,y,z,open){const X=abs(x);
  let e=el(x,y-.20,z+.10,.98,1.02,1.14);e=max(e,X-.90);
  let ch=box(x,y+.66,z-.40,.47,.27,.52,.16);{const[q,w]=rot(y+.66,z-.40,-.12);ch=box(x,q,w,.47-.10*max(0,w),.26,.54,.15)}
  let sh=open?max(sm(e,el(X-.62,y+.42,z+.05,.32,.46,.46),.2),-(max(y+.10,-(z-.30-.25*max(0,-y-.3)))),-(y+.86)):sm(e,ch,.22);if(open)add(s,el(x,y+.30,z-.02,.62,.80,.80),7);
  const cut=max(abs(y-.16+X*.10)-.335-.05*(z-.6),-(z-.02-.0),X-1.2);const c2=max(cut,-(z-.12));
  sh=max(sh,-c2);add(s,sh,1);
  add(s,max(el(x,y-.20,z+.10,.915,.96,1.07),X-.86),2);
  // frame of the visor
  const fr=max(abs(e+.005)-.028,abs(c2)-.045);add(s,fr,7);
  // brow plate and crest
  add(s,max(e-.055,-(y-.56+X*.10),y-.80+X*.10,-(z-.1)),4);add(s,max(e-.075,X-.13,-(y-.60)),1);add(s,max(e-.085,X-.035,-(y-.62)),7);
  // pods at the ears
  add(s,cylX(X-.94,y+.02,z+.12,.34,.12,.05),4);add(s,cylX(X-1.05,y+.02,z+.12,.22,.05,.02),1);add(s,cylX(X-1.09,y+.02,z+.12,.09,.04,.01),7);
  add(s,cap(x,y,z,[-1.0,.2,-.25],[-1.0,1.62,-.42],.03,.018),7);add(s,cap(x,y,z,[-1.0,1.60,-.42],[-1.0,1.68,-.43],.04),8);add(s,cap(x,y,z,[-1.02,.2,-.05],[-1.02,1.0,-.12],.022),7);
  // filter in the chin, slots
  if(!open)for(const k of[0,1,2])add(s,box(x,y+.60+k*.105,z-.93+k*.02,.17-k*.025,.026,.07,.01),7);
  if(!open){const[u,w]=rot(X-.44,z-.62,-.9);add(s,cylX(u,y+.70,w,.17,.10,.03),1);add(s,cylX(u-.09,y+.70,w,.09,.04,.01),7)}
  // neck
  add(s,cylY(x,y+1.02,z+.18,.62,.16,.05),7);add(s,cylY(x,y+1.22,z+.20,.80,.075,.03),1);add(s,cylY(x,y+1.36,z+.20,.86,.07,.03),4);
  if(!open)add(s,hose(x,y,z,[[-.52,-.72,.70],[-.74,-1.02,.74],[-.82,-1.45,.66],[-.66,-2.0,.62]],.10,7),7)}
const TOOLS={sm,el,cap,box,cylX,cylY,rot,add,hose,suit,helm},DESIGN={};export const VIEW={};for(const[k,v]of Object.entries({...ROBOTS(TOOLS),...STORY(TOOLS),...Object.fromEntries(Object.entries(FIGURES).map(([n,own])=>[n,own.solid(TOOLS)]))}))DESIGN[k]=v.f,VIEW[k]=v;
const norm=a=>{const l=hypot(...a);return a.map(v=>v/l)},dot=(a,b)=>a[0]*b[0]+a[1]*b[1]+a[2]*b[2];
const RAMP={17:[[.34,2],[.93,4],[9,7]],16:[[9,7]],12:[[.20,0],[.60,2],[.78,4],[9,7]],13:[[.30,0],[.86,2],[9,7]],14:[[9,7]],15:[[.14,0],[.36,2],[.52,4],[9,7]],9:[[.17,0],[.50,2],[.62,4],[9,7]],1:[[.17,2],[.27,4],[9,7]],3:[[.36,0],[.985,2],[9,7]],4:[[.18,0],[.72,2],[9,4]],5:[[.045,0],[.36,2],[.43,4],[9,7]],6:[[.40,0],[.74,2],[9,7]],7:[[.62,0],[9,2]],8:[[9,7]],10:[[9,0]]};
const brush=(o,mat,dep,dx=0,warp=null)=>{const put=(t,x,y)=>{x=round(x+dx);y=round(y);if(x>=0&&y>=0&&x<W&&y<H){o[y*W+x]=t;mat[y*W+x]=3}};
  let put2=put;
  // a soft curve through points; "!" after a point keeps it sharp
  const curve=(s,closed)=>{const p=s.trim().split(/\s+/).map(q=>{const k=q.endsWith('!');let[x,y]=q.replace('!','').split(',').map(Number);if(warp)[x,y]=warp(x,y);return{x:x*BIG,y:y*BIG,k}}),n=p.length,out=[];
    for(let i=0;i<(closed?n:n-1);i++){const g=j=>closed?p[(j+n)%n]:p[max(0,min(n-1,j))],a=g(i),b=g(i+1),z0=a.k?a:g(i-1),z1=b.k?b:g(i+2);
      for(let k=0;k<10;k++){const t=k/10,t2=t*t,t3=t2*t,f=(q0,q1,q2,q3)=>.5*(2*q1+(q2-q0)*t+(2*q0-5*q1+4*q2-q3)*t2+(3*q1-q0-3*q2+q3)*t3);out.push([f(z0.x,a.x,b.x,z1.x),f(z0.y,a.y,b.y,z1.y)])}}
    if(!closed)out.push([p[n-1].x,p[n-1].y]);return out};
  const fill=(t,s)=>{const q=curve(s,true);for(let y=0;y<H;y++){const X=[],c=y+.5;q.forEach((a,i)=>{const e=q[(i+1)%q.length];if((a[1]<=c)!==(e[1]<=c))X.push(a[0]+(c-a[1])*(e[0]-a[0])/(e[1]-a[1]))});X.sort((a,b)=>a-b);for(let i=0;i+1<X.length;i+=2)for(let x=Math.ceil(X[i]-.5);x+.5<X[i+1];x++)put2(t,x,y)}};
  // only where nothing stands yet
  const back=(t,s)=>{const k=put2;put2=(v,x,y)=>{if(o[round(y)*W+round(x+dx)]===255)put(v,x,y)};fill(t,s);put2=k}; // back(t,s)
  const line=(t,s)=>{const q=curve(s,false);for(let i=0;i+1<q.length;i++){const[x,y]=q[i],[u,v]=q[i+1],n=max(1,Math.ceil(max(abs(u-x),abs(v-y))));for(let k=0;k<=n;k++)put(t,x+(u-x)*k/n,y+(v-y)*k/n)}};
  return{fill,line,back,put}};
// the wave as part of the model, for the views from all sides
const w3=(name,p)=>{const h=(u,n,a,s)=>{const i=round(u),e=max(0,1-abs(i)/(n+1));return a*Math.pow(e,.7)*abs(sin((i+s)*.9+1.3)*sin((i+s)*.31+.4))*1.3+.6};
  const k=33;if(name==='ring'){const x=p[0]*k,y=(p[1]-.30)*k;return hypot(x,y)<25&&abs(y)<=h(x,25,16,3)}if(name==='siren')return abs((p[1]-.42)*k)<=h(p[0]*k,30,15,7);if(name==='knight')return abs(p[0]*k)<=h(-(p[1]-.02)*k,31,7,4);if(name==='pilot')return abs((p[1]-.17)*k)<=h(atan2(p[0],p[2]+.1)*.97*k,33,13,5);return abs((p[1]-.10)*k)<=h((p[0]-.02)*k,18,6,2)};
export function render(name,opt={}){const st=opt.st;const at={...VIEW[name],...opt.frame},K=(at.K??33.5)*BIG,CX=(at.CX??49)*BIG,CY=(at.CY??55)*BIG;const vw=opt.view?{...VIEW[name],...opt.view}:VIEW[name]||{},G=vw.f||DESIGN[name],F=(x,y,z)=>G(x,y,z,st),yaw=opt.yaw??vw.yaw??.50,pit=opt.pit??vw.pit??.05,cy=cos(yaw),sy=sin(yaw),cp=cos(pit),sp=sin(pit);
  const R=(x,y,z)=>{const y1=y*cp+z*sp,z1=-y*sp+z*cp;return[x*cy-z1*sy,y1,x*sy+z1*cy]},L=R(...norm([.62,.62,.50])),RIM=R(...norm([-.9,.35,-.35])),f=(p)=>F(p[0],p[1],p[2]).d;
  const shoot=(u,v)=>{const O=R(u,v,5),d=R(0,0,-1);let t=2.5,h=9;for(let i=0;i<110;i++){h=f([O[0]+d[0]*t,O[1]+d[1]*t,O[2]+d[2]*t]);if(h<.003)break;t+=h*.72;if(t>8)return null}if(h>.02)return null;
    const p=[O[0]+d[0]*t,O[1]+d[1]*t,O[2]+d[2]*t],m=F(...p).m,e=.012,b=f(p);const n=norm([f([p[0]+e,p[1],p[2]])-b,f([p[0],p[1]+e,p[2]])-b,f([p[0],p[1],p[2]+e])-b]);
    let dif=max(0,dot(n,L)),sh=1;if(dif>0){let s=.06;for(let i=0;i<26;i++){const g=f([p[0]+n[0]*.02+L[0]*s,p[1]+n[1]*.02+L[1]*s,p[2]+n[2]*.02+L[2]*s]);sh=min(sh,12*g/s);if(g<.003){sh=0;break}s+=max(.03,g);if(s>2.6)break}sh=max(.12,sh)}
    let ao=1;for(const s of[.06,.18])ao-=(s-f([p[0]+n[0]*s,p[1]+n[1]*s,p[2]+n[2]*s]))*(.8/(s*4+.5));ao=max(.2,min(1,ao));
    return{p,m,t,n,l:(dif*sh*.92+.08+max(0,n[1])*.08)*(.45+.55*ao)+max(0,dot(n,RIM))*.22*ao}};
  const N=W*H,out=new Uint8Array(N).fill(255),dep=new Float32Array(N).fill(99),mat=new Uint8Array(N);
  for(let y=0;y<H;y++)for(let x=0;x<W;x++){const c=shoot((x+.5-CX)/K,(CY-y-.5)/K);if(!c)continue;const i=y*W+x;dep[i]=c.t;mat[i]=c.m;
    if(c.m===2&&vw.f){out[i]=(vw.glint?vw.glint(c.p,st):0)?2:0;if(opt.turn&&(vw.w3||(p=>w3(name,p)))(c.p))out[i]=7;continue}
    if(c.m===14&&opt.turn&&vw.w3?.(c.p)){out[i]=0;continue}
    if(c.m===2){ // glass: night, a blue sweep, and the wave
      const th=atan2(c.p[0],c.p[2]+.1),q=name==='pilot'?.17:name==='hood'?.10:.06,dy=abs(c.p[1]-q)*K,e=max(0,1-abs(th-.12)/1.05),a=(name==='pilot'?9.5:5.2)*Math.pow(e,.8)*abs(sin(x*.9+1.3)*sin(x*.31+.4))*1.25+.55;
      out[i]=dy<=a?7:(c.p[1]-q+th*.55>.30&&c.p[1]-q+th*.55<.46)||(c.p[1]-q+th*.55>.54&&c.p[1]-q+th*.55<.60)?2:0;continue}
    let l=c.l,k=1;for(const[a,b]of[[.25,.25],[.75,.75]]){const s=shoot((x+a-CX)/K,(CY-y-b)/K);if(s&&s.m===c.m){l+=s.l;k++}}l/=k;
    if(c.m===3&&(vw.dull||c.p[1]<-.6))l=min(l,.9);for(const[t,v]of RAMP[c.m])if(l<t){out[i]=v;break}}
  // glacier is the sky: never at the outer edge
  for(let i=0;i<N;i++)if(out[i]===4){const x=i%W;if([x?i-1:i,x<W-1?i+1:i,i-W,i+W].some(j=>j>=0&&j<N&&out[j]===255))out[i]=mat[i]===4?2:7}
  // a dark joint where one thing stands before another
  const o2=out.slice();for(let y=1;y<H-1;y++)for(let x=1;x<W-1;x++){const i=y*W+x;if(out[i]===255||mat[i]===2||mat[i]===8)continue;for(const j of[i-1,i+1,i-W,i+W])if(out[j]!==255&&dep[i]-dep[j]>.16&&mat[j]!==7&&!(mat[i]===5&&mat[j]===5)){o2[i]=out[i]===7||out[i]===4?2:0}}
  if(opt.turn&&(name==='ring'||vw.plane!==undefined))for(let y=0;y<H;y++)for(let x=0;x<W;x++){const i=y*W+x;if(o2[i]!==255)continue;const O=R((x+.5-CX)/K,(CY-y-.5)/K,5),d=R(0,0,-1);if(abs(d[2])<.12)continue;const t=-O[2]/d[2];if((vw.w3||(p=>w3('ring',p)))([O[0]+d[0]*t,O[1]+d[1]*t,0]))o2[i]=7}
  if(vw.paint&&!opt.turn)vw.paint(brush(o2,mat,dep,(vw.dx||0)*BIG,vw.warp?vw.warp(st):null));
  // the wave, laid over glass or open air
  const proj=([X,Y,Z])=>{const x=X*cy+Z*sy,z=-X*sy+Z*cy;return[CX+x*K,CY-(Y*cp-z*sp)*K]};
  // the middle of a wave that lies on a joint, and its slope
  const mid=up=>{const[a,b]=vw.mid(st).map(proj),x=b[0]-a[0],y=b[1]-a[1];return[round((a[0]+b[0])/2),round((a[1]+b[1])/2),+(up?x/y:y/x).toFixed(3)]};
  const lay=[];for(const v of vw.waves||[]){const w={...v,half:v.half*BIG,amp:v.amp*BIG};const[mx,my,sl]=vw.mid?mid(w.up):[...proj(w.at).map(round),0],n=round(w.half);for(let i=-n;i<=n;i++){const e=max(0,1-abs(i)/(n+1)),s=i/BIG+(w.seed||0),h=round(w.amp*Math.pow(e,.7)*abs(sin(s*.9+1.3)*sin(s*.31+.4))*1.3);
    for(let k=-h;k<=h;k++){const o=round(i*sl),x=w.up?mx+k+o:mx+i,y=w.up?my+i:my+k+o,j=y*W+x;if(x<0||y<0||x>=W||y>=H)continue;if(w.on==='paper'?mat[j]===14:w.on==='strings'?out[j]===255||mat[j]===10:w.on==='glass'?mat[j]===2:w.on==='air'?out[j]===255:w.on==='all'||out[j]===255||mat[j]===2)lay.push(j)}}}
  // no crumbs
  const seen=new Uint8Array(N);for(let s=0;s<N;s++){if(seen[s]||o2[s]===255||mat[s]===2||mat[s]===8)continue;const v=o2[s],q=[s];seen[s]=1;for(let k=0;k<q.length;k++){const x=q[k]%W,y=q[k]/W|0;for(let a=-1;a<2;a++)for(let b=-1;b<2;b++){const X=x+a,Y=y+b,j=Y*W+X;if(X<0||Y<0||X>=W||Y>=H||seen[j]||o2[j]!==v)continue;seen[j]=1;q.push(j)}}
    if(q.length>(BIG>1?5:3))continue;const w={};for(const i of q)for(const d of[1,-1,W,-W]){const t=o2[i+d];if(t!==v&&t!==255&&t!==undefined)w[t]=(w[t]||0)+1}const e=Object.entries(w).sort((a,b)=>b[1]-a[1])[0];if(e)for(const i of q)o2[i]=+e[0]}
  if(opt.bake){const place=(at,sw)=>{let[x,y,z]=at;if(st?.yaw||st?.nod||st?.roll){const a=st.yaw||0,b=st.nod||0,r=st.roll||0;y+=.9;z+=.1;[x,y]=[x*cos(r)-y*sin(r),x*sin(r)+y*cos(r)];const Y=y*cos(b)-z*sin(b),Z=y*sin(b)+z*cos(b);[x,y,z]=[x*cos(a)+Z*sin(a),Y-.9,-x*sin(a)+Z*cos(a)-.1]}if(sw){if(st?.sw)x+=.4*sin(.10*st.sw);if(st?.pt)y+=.85*sin(st.pt)}return proj([x,y,z])};const an=vw.mid?[mid(vw.waves[0].up)]:(vw.waves||[]).map(w=>{const[x,y,z]=w.at,d=.3,p=place(w.at,1),q=w.up?[place([x,y-d,z]),place([x,y+d,z])]:[place([x-d,y,z]),place([x+d,y,z])],dx=q[1][0]-q[0][0],dy=q[1][1]-q[0][1];return[round(p[0]),round(p[1]),+(w.up?-(dx/-dy):dy/dx).toFixed(3)]});const r=new Uint8Array(N);for(let i=0;i<N;i++)r[i]=(o2[i]===255?15:o2[i])|(mat[i]===2||mat[i]===14||vw.waves?.[0].on==='strings'&&mat[i]===10?16:0)|(mat[i]===8?32:0);return{r,an}}
  if(!opt.turn)for(const j of lay)o2[j]=mat[j]===14?0:7;return o2}
if(isMainThread&&process.argv[1].endsWith('carve.mjs')){const names=(process.argv[4]||'ring,siren,knight,pilot,hood').split(','),B=await Promise.all(names.map(n=>new Promise((r,j)=>{const w=new Worker(new URL(import.meta.url),{workerData:n});w.on('message',r);w.on('error',j)})));
  const hex=['0c0a1e','211f50','363a82','4a6896','5f98a8','8fbac4','c3dcdf','eff9f7'].map(h=>[0,2,4].map(i=>parseInt(h.substr(i,2),16))),S=+process.argv[3]||5,a=read('scene-talk.png'),n=names.length;
  
  const cols=min(4,n+1),rowsN=Math.ceil((n+1)/cols);write(process.argv[2],W*S*cols,H*S*rowsN,(x,y)=>{const c=(x/S/W|0)+cols*(y/S/H|0),X=(x/S|0)%W,Y=(y/S|0)%H;if(c>n)return hex[4];if(c===n)return a.at(85+X,180+Y);const v=B[c][Y*W+X];return hex[v<8?v:4]})}
else if(!isMainThread&&typeof workerData==='string')parentPort.postMessage(render(workerData));
