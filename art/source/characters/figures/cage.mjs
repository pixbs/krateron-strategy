// The cage, a keeper whose bird is gone, as a solid after an old brass one with a dome. The voice sits on the perch of its swing, where the bird sat
// Materials as in ../story.mjs
import {J,F} from './kettle.mjs';
const {hypot,abs,max,min,sin,cos,atan2,PI,round}=Math;
// it is seen from VIEW. The cage turns on its stem, the swing hangs from the dome
const VIEW=.42,STEM=[0,-1.15,0],HANG=[0,1.16,0],PERCH=.08,WIDE=.66,LOW=-.84,DOME=.45,BELT=-.26,DOOR=.55;
const swing=st=>({roll:st?.swing||0});
export const air='everywhere';
// three turns, in each the swing goes from one side to the other
export const calm=[-.11,0,.11].flatMap(yaw=>[-.09,0,.09].map(swing=>({yaw,swing})));
// swing: how far the perch is to one side. door: 0 is shut, 2.6 thrown back
const m=(i,loop)=>({in:i,loop});
export const moods={
 glad:m({nod:-.03,swing:-.10},[-.25,-.13,0,.13,.25].map((swing,i)=>({swing,nod:-.06,yaw:(i-2)*.04,door:2.4,key:-swing}))),
 low:m({nod:.07,door:1.5},[{nod:.15,roll:.04,door:.9,yaw:-.03},{nod:.17,roll:.05,door:.8},{nod:.15,roll:.04,door:.9,yaw:.03}]),
 think:m({yaw:-.07,roll:.03,swing:.05},[{yaw:-.18,roll:.08,swing:.12},{yaw:-.15,roll:.07,swing:.04},{yaw:-.12,roll:.08,swing:-.04}]),
 surprise:m({nod:-.05,door:2.2},[{nod:-.13,door:2.7,swing:-.16},{nod:-.11,door:2.5,swing:-.08}]),
 worry:m({nod:.03,yaw:-.05,door:1.4},[{nod:.07,yaw:-.12,roll:-.05,door:1.0,swing:.05},{nod:.07,yaw:-.09,roll:-.04,door:1.2,swing:-.05}]),
 angry:m({nod:.05,door:1.0},[{nod:.11,yaw:-.03,door:.15,swing:-.10},{nod:.13,door:1.3,swing:.02},{nod:.11,yaw:.03,door:.15,swing:.12}]),
 alarm:m({swing:.08},[-2,-1,0,1,2].map((k,i)=>({yaw:k*.09,nod:-.03,swing:-k*.11,door:i%2?2.5:1.5})))};
export const solid=({sm,cap,box,cylY,rot,add,el})=>{
const cage=(s,x,y,z,st)=>{const r=hypot(x,z),a=atan2(x,z)+VIEW;
  // how far it is from the skin of the cage, in a plane through its middle
  const skin=u=>y>DOME?abs(hypot(u,y-DOME)-1):hypot(u-1,min(0,y-LOW));
  // the nearest of n bars, and its angle
  const bar=(k,n)=>{const g=2*PI/n,at=round((a-k)/g)*g+k;return[abs(r*sin(at-a)),skin(r*cos(at-a)),at]};
  // wires: those in front dark and strong, those behind thin. None where the door is
  const A=atan2(sin(a-DOOR),cos(a-DOOR)),hole=abs(A)<.27&&y>-.80&&y<BELT;
  const[w,v,at]=bar(0,22),front=cos(at)>.05;if(r>.2&&!hole)add(s,max(hypot(w,v)-(front?.020:.014),y-1.38),front?7:10);
  // broad ribs in front, hoops: light in front, dark behind
  const[b,c,rib]=bar(-.62,3);if(cos(rib)>0)add(s,max(hypot(max(0,b-.040),c)-.030),1);
  const hoop=(h,R,e)=>{const d=hypot(r-R,y-h);cos(a)>-.05?add(s,d-e,1):add(s,d-e*.6,10)};hoop(DOME,1.01,.042);hoop(BELT,1.01,.028);
  // crown: a cap, a turned knob, the ring to hang it by
  const X=x*cos(VIEW)+z*sin(VIEW),Z=z*cos(VIEW)-x*sin(VIEW);
  add(s,max(abs(hypot(r,y-DOME)-1.02)-.035,r-.27,DOME-y),1);add(s,cylY(x,y-1.50,z,.12,.04,.02),7);add(s,el(x,y-1.58,z,.14,.08,.14),1);add(s,hypot(hypot(X,y-1.745)-.105,Z)-.030,1);
  // the tray, with a turned belly below
  add(s,cylY(x,y+.86,z,1.07,.045,.03),1);add(s,cylY(x,y+.805,z,.97,.012,.005),7);add(s,cylY(x,y+.955,z,1.00,.06,.02),12);add(s,cylY(x,y+1.03,z,1.09,.040,.03),1);add(s,max(el(x,y+1.03,z,.92,.17,.92),y+1.05),12);
  // the door: a frame, and the leaf that stands open
  const h=(y+.53),u=A*1.01,d=abs(r-1.01);if(cos(A)>0)add(s,max(box(u,h,0,.285,.275,9,.04),-box(u,h,0,.225,.215,9,.03),d-.040),1);
  {const t=DOOR+.27,o=t-PI/2+(st?.door??2.1),p=X-1.02*sin(t),q=Z-1.02*cos(t),l=p*sin(o)+q*cos(o)-.26,n=p*cos(o)-q*sin(o);
   add(s,max(box(l,h,n,.265,.255,.026,.03),-box(l,h,0,.205,.195,9,.02)),1);add(s,max(min(...[-.10,0,.10].map(k=>hypot(l-k,n)))-.014,abs(h)-.22),7);add(s,max(abs(h)-.014-.0,abs(n)-.014,abs(l)-.22),7)}
  // the swing: two wires from the dome, a knob at each end of the perch
  const[g,i,j]=J(x,y,z,swing(st),HANG),U=g*cos(VIEW)+j*sin(VIEW),V=j*cos(VIEW)-g*sin(VIEW);
  add(s,cap(abs(U),i,V,[.05,HANG[1]+.2,0],[WIDE,PERCH,0],.013),7);add(s,hypot(abs(U)-WIDE,i-PERCH,V)-.045,1);
  return s};
// the key nobody needs hangs from a hook of the tray, straight down however the cage leans
const key=(s,x,y,z,st)=>{const[u,v,w]=F([-.50*cos(VIEW)-.92*sin(VIEW),-1.04,.92*cos(VIEW)-.50*sin(VIEW)],st,STEM),X=(x-u)*cos(VIEW)+(z-w)*sin(VIEW),q=(z-w)*cos(VIEW)-(x-u)*sin(VIEW),[c,k]=rot(X,y-v,-(st?.key||0));
  add(s,cap(c,k,q,[0,.02,0],[0,-.10,0],.014),7);add(s,max(min(abs(hypot(c,k+.19)-.075)-.030,max(abs(c)-.026,abs(k+.43)-.17),max(abs(c-.065)-.065,min(abs(k+.56)-.026,abs(k+.47)-.022))),abs(q)-.03),1)};
// a keeper: a stand-up collar with a piping, a cape, and on one shoulder the pad where the bird sat
const keeper=(s,x,y,z)=>{const X=abs(x);
  let t=cap(X,y,z,[.10,-1.56,-.05],[1.14,-1.90,-.05],.27,.38);t=sm(t,el(x,y+2.85,z,1.34,1.25,.82),.3);add(s,t,3);
  add(s,cylY(x,y+1.24,z,.15,.10,.03),1);add(s,cylY(x,y+1.27,z,.27,.03,.02),1);
  const r=hypot(x,z);add(s,max(abs(r-.42-.20*(-y-1.35))-.045,abs(y+1.49)-.15),3);add(s,max(abs(r-.42)-.06,abs(y+1.34)-.032),1);
  // the cape is closed in front, its hem lies over the arms
  add(s,max(t-.03,abs(x)-.022,-z),7);for(const k of[0,1,2])add(s,max(t-.06,hypot(x-.13,y+1.80+k*.17)-.045,-z),1);
  // the pad: pale leather over dark felt, a seam, a strap across the chest that holds it
  const[u,v]=rot(-x-1.06,y+1.60,.30);add(s,box(u,v,z+.04,.40,.115,.42,.09),1);add(s,box(u+.01,v+.12,z+.04,.43,.05,.46,.04),7);add(s,max(box(u,v,z+.04,.408,.123,.428,.09),abs(box(u,0,z+.04,.30,1,.32,.05))-.014,-v),7);
  add(s,max(t-.035,abs((x+.30)*.70+(y+1.86)*.71)-.055,-z),4);
  return s};
return{cage,yaw:VIEW,pit:.07,K:31,CX:49,CY:60,waves:[{half:19,amp:15,on:'strings',seed:4}],
 mid:st=>[-1,1].map(k=>{const p=F([k*.5*cos(VIEW),PERCH,k*.5*sin(VIEW)],swing(st),HANG);return F(p,st,STEM)}),
 f(x,y,z,st){const s=keeper({d:9,m:0},x,y,z),[a,b,c]=J(x,y,z,st,STEM);key(s,x,y,z,st);return cage(s,a,b,c,st)}}};
