// A seaman in a knitted cap. The lens of a lighthouse is his face: its clear belt is the visor, and the rings of glass below it hang like a beard.
// After photos: a watch cap with its roll, the lens of a lighthouse, each ring a little smaller than the one before. Materials as in ../story.mjs, 5 a pale edge that falls to shade and not to the tone of the sky, 16 always lit
const {hypot,abs,max,min,sin,cos,atan2,PI,floor,pow}=Math;
export const solid=({sm,el,cap,cylX,cylY,add})=>{
const NECK=-.95,c01=v=>max(0,min(1,v)),saw=(v,n)=>((v/n)%1+1)%1;
// into the head, which turns, nods and leans on its neck, and out of it again
const J=(x,y,z,s)=>{if(!s||!(s.yaw||s.nod||s.roll))return[x,y,z];y-=NECK;const p=s.yaw||0,q=s.nod||0,r=s.roll||0,X=x*cos(p)-z*sin(p),Z=x*sin(p)+z*cos(p),Y=y*cos(q)+Z*sin(q),W=-y*sin(q)+Z*cos(q);return[X*cos(r)+Y*sin(r),-X*sin(r)+Y*cos(r)+NECK,W]};
const F=([x,y,z],s)=>{const p=s?.yaw||0,q=s?.nod||0,r=s?.roll||0;y-=NECK;[x,y]=[x*cos(r)-y*sin(r),x*sin(r)+y*cos(r)];const Y=y*cos(q)-z*sin(q),Z=y*sin(q)+z*cos(q);return[x*cos(p)+Z*sin(p),Y+NECK,-x*sin(p)+Z*cos(p)]};
// how far it is to the next of n marks around the middle, r away from it
const mark=(a,n,r)=>abs(saw(a*n/(2*PI)+.5,1)-.5)*(2*PI/n)*r;
// a part that is farther away than its shadow reaches is only the room it stands in
const far=(s,d)=>d>.3&&(add(s,d,0),true);
function body(s,x,y,z){if(far(s,y+.95))return;const X=abs(x),r=hypot(x,z*1.05),a=atan2(x,z);
  let t=cap(X,y,z,[.15,-1.72,-.10],[1.08,-1.97,-.10],.34,.36);t=sm(t,el(x,y+2.90,z+.02,1.20,1.30,.72),.3);add(s,t,3);
  // a thick roll-neck: two rolls, ribbed
  for(const[h,R,w]of[[-1.29,.52,.12],[-1.48,.60,.15]]){const d=hypot(r-R,(y-h)*1.05)-w;add(s,d,1);add(s,max(d-.012,mark(a,26,R)-.018),4)}
  // the collar of the jacket stands open in front, with a pale edge
  const open=.55-abs(a)-.6*(y+1.6);add(s,max(abs(r-.86-.30*(y+1.6))-.045,abs(y+1.60)-.25,open)*.8,3);add(s,max(abs(r-.935)-.06,abs(y+1.35)-.03,open)*.8,5);
  for(const k of[0,1,2])for(const q of[-.27,.21])add(s,max(t-.05,hypot(x-q,y+1.89+k*.19)-.055,-z),1);add(s,max(t-.03,abs(x-.36)-.016,-z),7);}
// the lens: a belt, and six rings below it that swell and draw in to the chin. Only in front, and a frame at both ends
function lens(s,x,y,z){const r=hypot(x,z),side=(abs(atan2(x,z))-1.38)*.7;add(s,max(r-.80,abs(y)-.28,side),2);
  for(const e of[-1,1])add(s,max(r-.85,abs(y-e*.30)-.028,side-.03),1);
  const u=-y-.33,n=floor(u/.125),q=u/.125-n;add(s,max(r-.85-.14*sin(c01(u/.75)*PI)+.02*n*(n+1)+.07*q,-u,u-.75,side)*.6,q<.24?7:16)}
function hat(s,x,y,z){const r=hypot(x,z),a=atan2(x,z);add(s,max(el(x,y-.50,z+.02,.88,.74,.93),.42-y)+.012*cos(a*30)*c01(r*3),13);
  const d=hypot(max(abs(y-.48)-.10,0),r-.86)-.10;add(s,d,1);add(s,max(d-.012,mark(a,30,.96)-.020),4)}
return{yaw:.40,pit:.05,K:33,CX:48,CY:47,waves:[{half:18,amp:10,seed:3,on:'glass'}],
 mid:st=>[F([-.3,0,.8],st),F([.3,0,.8],st)],
 w3:p=>{const u=atan2(p[0],p[2])*.8*33;return abs(u)<19&&abs(p[1]*33)<=10*(1-abs(u)/19)**.7*abs(sin((Math.round(u)+3)*.9+1.3)*sin((Math.round(u)+3)*.31+.4))*1.3+.6},
 f(x,y,z,st){const s={d:9,m:0};body(s,x,y,z);[x,y,z]=J(x,y,z,st);
  add(s,cylY(x,y+1.10,z,.40,.34,.02),7);const up=st?.up||0;hat(s,x,y-up,z);
  add(s,max(el(x,y-.02,z+.10,.84,1.0,.92),z-.12),13);lens(s,x,y-.02,z-.02);const X=abs(x);
  add(s,cylX(X-.84,y-.02,z+.02,.24,.10,.03),4);add(s,cylX(X-.94,y-.02,z+.02,.15,.04,.01),1);add(s,cylX(X-.97,y-.02,z+.02,.06,.03,.01),7);
  return s}}};
// not yet looked at in its moods
const five=(k,o)=>[-2,-1,0,1,2].map(y=>({yaw:y*k,...o})),m=(i,loop)=>({in:i,loop});
// he looks up when he speaks, and bows again over what he reads
export const calm=[0,.06,.12].flatMap(nod=>five(.07,{nod}));
export const moods={
 glad:m({nod:-.06,up:.03},[-.10,-.05,0,.05,.10].map(roll=>({nod:-.12,roll,up:.05}))),
 low:m({nod:.14},[{nod:.28,yaw:-.05},{nod:.30},{nod:.28,yaw:.05}]),
 think:m({roll:.06,yaw:-.07},[{roll:.14,yaw:-.20,nod:-.03},{roll:.12,yaw:-.17,nod:-.03},{roll:.14,yaw:-.14,nod:-.02}]),
 surprise:m({nod:-.07,up:.10},[{nod:-.16,up:.24},{nod:-.14,up:.18}]),
 worry:m({nod:.05,yaw:-.05},[{nod:.12,yaw:-.14,roll:-.06,up:-.02},{nod:.12,yaw:-.11,roll:-.05,up:-.02}]),
 angry:m({nod:.08},[{nod:.17,yaw:-.04,up:-.03},{nod:.20,up:-.03},{nod:.17,yaw:.04,up:-.03}]),
 alarm:m({up:.03},[-2,-1,0,1,2].map(y=>({yaw:y*.10,nod:-.04,up:.04})))};
