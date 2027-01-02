// An operator: an old telephone that stands like a candlestick, on the shoulders of a uniform. The stem is its neck, the black cup one speaks into is its face, and there the voice stands. The cords of an exchange lie over its chest like braid, a plug at each end.
// After photos: a foot, a stem with rings, a cup on a housing of brass that tilts, the receiver on its hook with a cord in its braid. Materials as in ../story.mjs
const {hypot,abs,max,min,sin,cos,atan2,PI,round,pow}=Math;
const NECK=-.95,JOINT=.42,MOUTH=.52,c01=v=>max(0,min(1,v)),mix=(a,b,t)=>a+(b-a)*c01(t);
// the stem turns and leans on its foot, and the cup nods at the top of it
const turn=(x,y,z,s)=>{const p=s?.yaw||0,r=s?.roll||0,X=x*cos(p)-z*sin(p);y-=NECK;return[X*cos(r)+y*sin(r),-X*sin(r)+y*cos(r)+NECK,x*sin(p)+z*cos(p)]};
const nods=(x,y,z,s)=>{const q=s?.nod||0;y-=JOINT;return[x,y*cos(q)+z*sin(q)+JOINT,-y*sin(q)+z*cos(q)]};
const out=([x,y,z],s)=>{const p=s?.yaw||0,q=s?.nod||0,r=s?.roll||0;y-=JOINT;[y,z]=[y*cos(q)-z*sin(q)+JOINT-NECK,y*sin(q)+z*cos(q)];[x,y]=[x*cos(r)-y*sin(r),x*sin(r)+y*cos(r)];return[x*cos(p)+z*sin(p),y+NECK,-x*sin(p)+z*cos(p)]};
// a soft curve through points, with how far along it each is, in pieces with the room that each takes
const curve=P=>{const at=[P[0]],far=[0];for(let i=0;i+1<P.length;i++){const[a,b,c,d]=[-1,0,1,2].map(k=>P[max(0,min(P.length-1,i+k))]);for(let k=1;k<=4;k++){const t=k/4;at.push([0,1,2].map(q=>.5*(2*b[q]+(c[q]-a[q])*t+(2*a[q]-5*b[q]+4*c[q]-d[q])*t*t+(3*b[q]-a[q]-3*c[q]+d[q])*t**3)));const[e,f]=at.slice(-2);far.push(far.at(-1)+hypot(f[0]-e[0],f[1]-e[1],f[2]-e[2]))}}
  const room=l=>({lo:[0,1,2].map(q=>min(...l.map(p=>p[q]))),hi:[0,1,2].map(q=>max(...l.map(p=>p[q])))});return{at,far,...room(at),parts:P.slice(1).map((_,i)=>room(at.slice(i*4,i*4+5)))}};
const outside=(x,y,z,{lo,hi})=>hypot(max(lo[0]-x,0,x-hi[0]),max(lo[1]-y,0,y-hi[1]),max(lo[2]-z,0,z-hi[2]));
const BRAID=[[[-1.02,-1.62,.10],[-.72,-2.02,.50],[-.22,-2.10,.72],[.12,-1.72,.66]],[[-1.06,-1.68,.06],[-.80,-2.28,.46],[-.16,-2.42,.74],[.30,-1.86,.66]]].map(curve);
// the cord hangs from the foot of the receiver: counted once for each height of it
const kept=new Map(),tail=h=>{if(!kept.has(h))kept.set(h,curve([[-.62,-.56+h,.0],[-.80,-.84+h*.5,.10],[-.56,-1.02,.26],[-.30,-1.04,.30]]));return kept.get(h)};
export const solid=({sm,el,cap,box,cylX,cylY,rot,add})=>{
const cylZ=(x,y,z,r,h,e)=>cylX(z,x,y,r,h,e);
// a part that is farther away than its shadow reaches is only the room it stands in
const far=(s,d)=>d>.3&&(add(s,d,0),true);
// a cord in its braid: one dark thread runs around it
const cord=(s,x,y,z,c,r,m,t)=>{if(far(s,outside(x,y,z,c)-r))return;const{at,far:along,parts}=c;let d=9,n=0;
  parts.forEach((p,j)=>{if(outside(x,y,z,p)-r<d)for(let i=j*4;i<j*4+4;i++){const q=cap(x,y,z,at[i],at[i+1],r);if(q<d){d=q;n=i}}});
  if(d>=s.d)return;if(d>.03||!t)return add(s,d,m);const a=at[n],e=[0,1,2].map(q=>at[n+1][q]-a[q]),L=hypot(...e),h=c01(((x-a[0])*e[0]+(y-a[1])*e[1]+(z-a[2])*e[2])/L/L),v=((x-a[0]-e[0]*h)*e[1]-(y-a[1]-e[1]*h)*e[0])/L;
  add(s,d,(((along[n]+L*h)/(r*3.2)+atan2(v,z-a[2]-e[2]*h)/(2*PI))%1+1)%1<.26?t:m)};
// a uniform: a stand collar, buttons, a piece on each shoulder, the cords with their plugs
function body(s,x,y,z){if(far(s,y+1.05))return;const X=abs(x),r=hypot(x,z*1.05);
  let t=cap(X,y,z,[.15,-1.72,-.10],[1.06,-1.97,-.10],.34,.36);t=sm(t,el(x,y+2.90,z+.02,1.18,1.30,.72),.3);add(s,t,3);
  add(s,max(abs(r-.52-.16*(-1.25-y))-.05,abs(y+1.42)-.17),3);add(s,max(abs(r-.50)-.065,abs(y+1.25)-.032),1);
  for(let k=0;k<4;k++)add(s,max(t-.05,hypot(x-.20,y+1.78+k*.19)-.05,-z),1);add(s,max(t-.03,abs(x-.34)-.016,-z),7);
  {const[a,b]=rot(X-1.0,y+1.60,.26);add(s,box(a,b,z+.08,.32,.05,.20,.03),1);add(s,cylX(a+.16,b-.05,z+.08,.05,.02,.01),7)}
  for(const c of BRAID){cord(s,x,y,z,c,.058,1,4);const e=c.at.at(-1);if(hypot(x-e[0],y-e[1],z-e[2])>.8)continue;add(s,cap(x,y,z,e,[e[0]+.05,e[1]+.20,e[2]-.03],.085),15);add(s,cap(x,y,z,[e[0]+.05,e[1]+.20,e[2]-.03],[e[0]+.075,e[1]+.33,e[2]-.06],.045),1);add(s,max(hypot(x-e[0]-.02,y-e[1]-.09,z-e[2])-.095,abs(y-e[1]-.09)-.016),7)}}
// the foot and the stem with its rings
function stand(s,x,y,z){const r=hypot(x,z),k=c01((-.62-y)/.42);if(far(s,hypot(max(r-.62,0),max(abs(y+.40)-.86,0))))return;
  add(s,cylY(x,y+1.16,z,.62,.07,.03),13);add(s,cylY(x,y+1.06,z,.56,.03,.01),1);add(s,max(r-.145-.34*k*k,abs(y+.48)-.58)*.8,13);add(s,cylY(x,y-.18,z,.145,.24,.02),13);for(const h of[-.62,-.02,.05])add(s,cylY(x,y-h,z,.20,.03,.01),1)}
// the cup: a housing of brass, a black funnel with a pale lip
function cup(s,x,y,z){const[v,w]=rot(y-MOUTH,z-.06,.06),q=hypot(x,v),t=c01((w-.16)/.42),R=.34+.36*pow(t,1.3);
  add(s,el(x,v,w+.16,.44,.44,.34),12);add(s,cylZ(x,v,w-.06,.50,.07,.02),1);add(s,cylZ(x,v,w-.15,.40,.04,.01),7);add(s,max(abs(q-R)*.72-.03,w-.60,.16-w),13);add(s,hypot(q-.70,w-.59)-.045,1);add(s,max(q-.64,abs(w-.50)-.02),2)}
// the hook at its side, and the receiver: up is how far it has hopped, tip how askew
function receiver(s,x,y,z,up,tip){add(s,cap(x,y,z,[-.10,.16,0],[-.50,.20,0],.045),1);add(s,cap(x,y,z,[-.50,.20,-.12],[-.50,.20,.14],.045),1);cord(s,x,y,z,tail(up),.05,1,4);
  const[u,h]=rot(x+.62,y-up,tip),q=hypot(u,z),t=c01((h+.62)/.96),k=c01((h-.24)/.24);if(far(s,hypot(max(q-.3,0),max(abs(h+.07)-.60,0))))return;
  add(s,max(q-mix(.13,.10,t),abs(h+.10)-.52)*.9,13);add(s,max(q-.10-.17*pow(k,1.4),abs(h-.34)-.13)*.85,13);add(s,cylY(u,h-.48,z,.29,.045,.02),13);add(s,cylY(u,h-.43,z,.295,.016,.005),1);add(s,cylY(u,h+.60,z,.16,.05,.02),1);add(s,cylY(u,h+.20,z,.135,.016,.005),1)}
return{yaw:.42,pit:.06,K:32,CX:53,CY:51,waves:[{half:19,amp:13,seed:3,on:'glass'}],
 mid:st=>[out([-.3,MOUTH,.58],st),out([.3,MOUTH,.58],st)],
 w3:p=>{const i=round(p[0]*32);return abs((p[1]-MOUTH)*32)<=13*max(0,1-abs(i)/20)**.7*abs(sin((i+3)*.9+1.3)*sin((i+3)*.31+.4))*1.3+.6},
 f(x,y,z,st){const s={d:9,m:0};body(s,x,y,z);[x,y,z]=turn(x,y,z,st);stand(s,x,y,z);receiver(s,x,y,z,st?.up||0,st?.tip||0);cup(s,...nods(x,y,z,st));return s}}};
const five=(k,o)=>[-2,-1,0,1,2].map(y=>({yaw:y*k,...o})),m=(i,loop)=>({in:i,loop});
// five turns, the receiver on its hook and a hop higher
export const calm=[...five(.08),...five(.08,{nod:-.05,up:.07,tip:.05})];
export const moods={
 glad:m({nod:-.12,up:.05},[-.10,-.05,0,.05,.10].map((roll,i)=>({nod:-.24,roll,up:i%2?.16:.06,tip:i%2?-.12:.08}))),
 low:m({nod:.18},[{nod:.40,yaw:-.05,roll:.02},{nod:.44,roll:.02},{nod:.40,yaw:.05,roll:.02}]),
 think:m({roll:.06,yaw:-.08},[{roll:.13,yaw:-.22,nod:-.10},{roll:.11,yaw:-.18,nod:-.10},{roll:.13,yaw:-.14,nod:-.06}]),
 surprise:m({nod:-.14,up:.12},[{nod:-.30,up:.30,tip:-.30},{nod:-.26,up:.24,tip:-.20}]),
 worry:m({nod:.10,yaw:-.06},[{nod:.20,yaw:-.16,roll:-.06,tip:.06},{nod:.20,yaw:-.12,roll:-.05,tip:-.06}]),
 angry:m({nod:.12,roll:-.02},[{nod:.26,yaw:-.05,roll:-.05,up:.04},{nod:.30,roll:-.05},{nod:.26,yaw:.05,roll:-.05,up:.04}]),
 alarm:m({nod:-.05,up:.06},[-2,-1,0,1,2].map((y,i)=>({yaw:y*.13,nod:-.08,up:i%2?.14:.04,tip:i%2?-.16:.16})))};
