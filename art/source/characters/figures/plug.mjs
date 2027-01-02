// An operator: a plug that looks around on its braided cord, over the exchange it was pulled out of. Between two ferrules the wire is bare, and the voice runs in it.
// After photos of old exchanges: a brass plug with its rings and a dark barrel, a desk with plugs that wait in brass eyes, rows of sockets, cords from one to another. Materials as in ../story.mjs, 16 is always lit
const {hypot,abs,max,min,sin,cos,atan2,sqrt,PI,round}=Math;
export const solid=({cap,box,cylX,cylY,add})=>{
const c01=v=>max(0,min(1,v)),K=31,TOP=[-.06,.84,0],NECK=[-.62,-.98,.10];
// the plug lies along u, its cord behind it at 0. Out of its own room and into it: x and y move it, roll lifts its tip, yaw turns it
const out=([x,y,z],s)=>{const p=s?.yaw||0,r=s?.roll||0;[x,y]=[x*cos(r)-y*sin(r),x*sin(r)+y*cos(r)];return[x*cos(p)+z*sin(p)+TOP[0]+(s?.x||0),y+TOP[1]+(s?.y||0),-x*sin(p)+z*cos(p)+TOP[2]]};
const into=(x,y,z,s)=>{const p=s?.yaw||0,r=s?.roll||0;x-=TOP[0]+(s?.x||0);y-=TOP[1]+(s?.y||0);z-=TOP[2];const X=x*cos(p)-z*sin(p),Z=x*sin(p)+z*cos(p);return[X*cos(r)+y*sin(r),-X*sin(r)+y*cos(r),Z]};
// a soft curve through points, with how far along it each is, and the room it takes
const curve=P=>{const at=[P[0]],far=[0];for(let i=0;i+1<P.length;i++){const[a,b,c,d]=[-1,0,1,2].map(k=>P[max(0,min(P.length-1,i+k))]);for(let k=1;k<=4;k++){const t=k/4;at.push([0,1,2].map(q=>.5*(2*b[q]+(c[q]-a[q])*t+(2*a[q]-5*b[q]+4*c[q]-d[q])*t*t+(3*b[q]-a[q]-3*c[q]+d[q])*t**3)));const[e,f]=at.slice(-2);far.push(far.at(-1)+hypot(f[0]-e[0],f[1]-e[1],f[2]-e[2]))}}
  return{at,far,lo:[0,1,2].map(q=>min(...at.map(p=>p[q]))),hi:[0,1,2].map(q=>max(...at.map(p=>p[q])))}};
// a part that is farther away than its shadow reaches is only the box it stands in
const away=(s,d)=>d>.3&&(add(s,d,0),true);
// counted once for each pose
const kept=new Map(),once=(key,make)=>{if(!kept.has(key))kept.set(key,make());return kept.get(key)};
// a cord in its braid: one dark thread runs around it
const cord=(s,x,y,z,{at,far,lo,hi},r)=>{const o=(v,q)=>max(lo[q]-v,0,v-hi[q]);if(away(s,hypot(o(x,0),o(y,1),o(z,2))-r))return;let d=9,n=0;for(let i=0;i+1<at.length;i++){const q=cap(x,y,z,at[i],at[i+1],r);if(q<d){d=q;n=i}}
  if(d>=s.d)return;if(d>.03)return add(s,d,1);const a=at[n],e=[0,1,2].map(q=>at[n+1][q]-a[q]),L=hypot(...e),h=c01(((x-a[0])*e[0]+(y-a[1])*e[1]+(z-a[2])*e[2])/L/L),v=((x-a[0]-e[0]*h)*e[1]-(y-a[1]-e[1]*h)*e[0])/L;
  add(s,d,(((far[n]+L*h)/(r*3.2)+atan2(v,z-a[2]-e[2]*h)/(2*PI))%1+1)%1<.26?4:1)};
const socket=(s,x,y,z,r)=>{const q=hypot(x,y);add(s,max(abs(q-r*.78)-r*.30,abs(z)-.035),1);add(s,max(q-r*.5,abs(z)-.02),10)};
// a plug from its boot at 0 to its tip at 1.56: a barrel with grooves, a flange, sleeve, ring and tip, dark between them
function pin(s,u,v,w){const q=hypot(v,w);add(s,max(q-.10-.14*c01((u+.02)/.20),abs(u-.08)-.10)*.85,4);
  add(s,cylX(u-.46,v,w,.345,.29,.07),12);for(const k of[.25,.32,.60,.67])add(s,cylX(u-k,v,w,.352,.015,.004),7);
  add(s,cylX(u-.79,v,w,.29,.045,.02),15);add(s,cylX(u-.85,v,w,.19,.03,.01),7);
  add(s,cylX(u-.99,v,w,.20,.12,.015),15);add(s,cylX(u-1.135,v,w,.18,.03,.005),7);add(s,cylX(u-1.215,v,w,.20,.05,.015),15);add(s,cylX(u-1.29,v,w,.155,.03,.005),7);
  const t=u-1.30,R=t<.10?.12+.08*sin(c01(t/.10)*PI/2):.20*sqrt(max(0,1-((t-.10)/.18)**2));add(s,max(q-R,-t,t-.28)*.7,15)}
function plug(s,u,v,w){if(away(s,hypot(max(abs(u-.12)-1.48,0),max(hypot(v,w)-.36,0))))return;pin(s,u,v,w);
  // two ferrules. The bare wire between them is the wave
  add(s,cylX(u+.02,v,w,.15,.045,.02),1);add(s,cylX(u+1.28,v,w,.15,.06,.02),1)}
function desk(s,x,y,z){if(away(s,box(x,y+.66,z-.05,1.63,.62,.58,0)))return;add(s,cylY(x-NECK[0],y+1.0,z-NECK[2],.21,.05,.02),15);add(s,cylY(x-NECK[0],y+.96,z-NECK[2],.15,.05,.01),7);
  // two that wait, sunk in their eyes up to the barrel
  for(const[k,h]of[[.60,.06],[1.14,-.06]]){const B=1.9;{const e={d:9,m:0};pin(e,(y+1.06-h)*B,(x-k)*B,(z+.28)*B);add(s,e.d/B,e.m)}add(s,cylY(x-k,y+1.01,z+.28,.24,.035,.01),15)}
  // one lamp: the line is busy
  add(s,cylY(x+1.22,y+1.0,z-.20,.12,.05,.02),7);add(s,hypot(x+1.22,y+.95,z-.20)-.095,8);
  add(s,box(x,y+1.10,z-.06,1.60,.055,.56,.02),1);add(s,box(x,y+1.19,z-.03,1.52,.04,.50,.01),7)}
function board(s,x,y,z){if(away(s,box(x,y+2.2,z-.1,1.50,1.0,.78,0)))return;
  add(s,box(x,y+2.2,z,1.48,1.0,.46,.03),13);for(const sx of[-1,1])add(s,box(x-sx*1.40,y+2.2,z-.45,.08,.98,.035,.01),1);
  add(s,box(x,y+1.34,z-.455,1.28,.045,.02,.005),1);const k=max(-3,min(3,round(x/.38)));add(s,max(abs(x-k*.38)-.05,abs(y+1.34)-.014,abs(z-.475)-.01),7);socket(s,x-k*.38,y+1.58,z-.46,.14);
  // cords from a socket to another, never to the right one
  for(const{a,b,c}of once('board',()=>[[-3,1,.50],[-1,3,.38]].map(([i,j,d])=>({a:i*.38,b:j*.38,c:curve([[i*.38,-1.58,.64],[i*.38+.03,-1.58-d*.62,.72],[(i+j)*.19,-1.58-d*1.12,.74],[j*.38-.03,-1.58-d*.62,.72],[j*.38,-1.58,.64]])}))))
   {cord(s,x,y,z,c,.058);for(const e of[a,b]){add(s,cap(x,y,z,[e,-1.58,.5],[e,-1.58,.66],.11),15);add(s,max(hypot(x-e,y+1.58)-.118,abs(z-.56)-.02),7)}}}
return{yaw:.36,pit:.07,K,CX:54,CY:57,plane:0,waves:[{half:19,amp:17,seed:3,on:'air'}],
 mid:st=>[out([-.95,0,0],st),out([-.33,0,0],st)],
 w3:p=>{const i=round((p[0]-TOP[0]+.64)*K);return abs(i)<20&&abs((p[1]-TOP[1])*K)<=17*(1-abs(i)/20)**.7*abs(sin((i+3)*.9+1.3)*sin((i+3)*.31+.4))*1.3+.6},
 f(x,y,z,st){const s={d:9,m:0};plug(s,...into(x,y,z,st));
  cord(s,x,y,z,once(JSON.stringify(st),()=>{const b=out([-1.50,-.05,0],st);return curve([out([-1.30,0,0],st),b,[b[0]-.10+(NECK[0]-b[0])*.06,b[1]*.62+NECK[1]*.38,.02],[NECK[0]-.30,NECK[1]+.58,.12],[NECK[0]-.02,NECK[1]+.20,NECK[2]-.02],NECK])}),.112);
  desk(s,x,y,z);board(s,x,y,z);return s}}};
const five=(k,o)=>[-2,-1,0,1,2].map(y=>({yaw:y*k,...o})),m=(i,loop)=>({in:i,loop});
export const air='everywhere';
export const calm=[...five(.08),...five(.08,{x:.08,roll:.06,y:.03})];
export const moods={
 glad:m({y:.08,roll:.12},[.16,.21,.26,.31,.36].map((roll,i)=>({y:.12,x:-.06,roll,yaw:-.16+i*.08}))),
 low:m({y:-.38,roll:-.14},[{y:-.72,roll:-.28,x:-.04,yaw:-.05},{y:-.76,roll:-.31,x:-.04},{y:-.72,roll:-.28,x:-.04,yaw:.05}]),
 think:m({roll:.14,yaw:-.12},[{y:.04,roll:.30,yaw:-.34},{y:.04,roll:.26,yaw:-.28},{y:.04,roll:.30,yaw:-.22}]),
 surprise:m({x:-.10,y:.12,roll:.08},[{x:-.12,y:.30,roll:.16},{x:-.10,y:.22,roll:.13}]),
 worry:m({x:-.06,y:-.18,yaw:-.10},[{x:-.12,y:-.36,roll:-.04,yaw:-.24},{x:-.07,y:-.33,roll:-.07,yaw:-.18}]),
 angry:m({y:-.20,roll:-.08},[{x:.10,y:-.42,roll:-.16,yaw:-.05},{x:.14,y:-.46,roll:-.19},{x:.10,y:-.42,roll:-.16,yaw:.05}]),
 alarm:m({y:.06},[-2,-1,0,1,2].map(y=>({y:.10-abs(y)*.03,yaw:y*.13,roll:y*.05})))};
