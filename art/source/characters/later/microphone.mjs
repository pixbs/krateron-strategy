// A microphone of an old studio on the shoulders of a coat with a soft scarf: ribs of chrome over the crown, a dark belt around the middle, and the voice stands in that.
// After photos: a head of ribs with a thick one in the middle, a joint with two nuts, a stand. Materials as in ../story.mjs
const {hypot,abs,max,min,sin,cos,atan2,PI,round}=Math;
const NECK=-.95,BELT=.26,saw=(v,n)=>((v/n)%1+1)%1,mark=(a,n,r)=>abs(saw(a*n/(2*PI)+.5,1)-.5)*(2*PI/n)*r;
// into the head, which turns, nods and leans on its neck, and out of it again
const J=(x,y,z,s)=>{if(!s||!(s.yaw||s.nod||s.roll))return[x,y,z];y-=NECK;const p=s.yaw||0,q=s.nod||0,r=s.roll||0,X=x*cos(p)-z*sin(p),Z=x*sin(p)+z*cos(p),Y=y*cos(q)+Z*sin(q),W=-y*sin(q)+Z*cos(q);return[X*cos(r)+Y*sin(r),-X*sin(r)+Y*cos(r)+NECK,W]};
const F=([x,y,z],s)=>{const p=s?.yaw||0,q=s?.nod||0,r=s?.roll||0;y-=NECK;[x,y]=[x*cos(r)-y*sin(r),x*sin(r)+y*cos(r)];const Y=y*cos(q)-z*sin(q),Z=y*sin(q)+z*cos(q);return[x*cos(p)+Z*sin(p),Y+NECK,-x*sin(p)+Z*cos(p)]};
export const solid=({sm,el,cap,box,cylX,cylY,add})=>{
// a part that is farther away than its shadow reaches is only the room it stands in
const far=(s,d)=>d>.3&&(add(s,d,0),true);
function body(s,x,y,z){if(far(s,y+1.05))return;const X=abs(x),r=hypot(x,z*1.05),a=atan2(x,z);
  let t=cap(X,y,z,[.15,-1.76,-.10],[1.06,-2.00,-.10],.34,.36);t=sm(t,el(x,y+2.92,z+.02,1.18,1.30,.72),.3);add(s,t,3);
  // the scarf: one turn around the neck, one end with its stripes hangs down
  {const d=hypot(r-.56,y+1.42-.05*sin(a*2+.6))-.15;add(s,d,15);add(s,max(d-.012,mark(a+y*1.6,11,.6)-.016),4)}
  {const d=box(x-.16-.10*(-1.5-y),y+1.95,z-.66-.10*(-1.6-y),.17,.46,.06,.05);add(s,d,15);add(s,max(d-.012,abs(saw(y,.13)-.5)*.13-.014),4)}
  const b=(x+.05)*.72+(y+2.12)*.69;add(s,max(t-.045,abs(b)-.075),1);add(s,max(t-.03,abs(abs(b)-.105)-.025),7)}
return{yaw:.42,pit:.06,K:32,CX:50,CY:51,waves:[{half:19,amp:9,seed:3,on:'glass'}],
 mid:st=>[F([-.3,BELT,.6],st),F([.3,BELT,.6],st)],
 w3:p=>{const i=round(p[0]*32);return p[2]>0&&abs((p[1]-BELT)*32)<=9*max(0,1-abs(i)/20)**.7*abs(sin((i+3)*.9+1.3)*sin((i+3)*.31+.4))*1.3+.6},
 f(x,y,z,st){const s={d:9,m:0};body(s,x,y,z);[x,y,z]=J(x,y,z,st);const X=abs(x),h=y-BELT;
  // the stand, and a joint with two nuts
  add(s,cylY(x,y+1.18,z,.20,.20,.02),12);add(s,cylY(x,y+1.22,z,.34,.05,.02),1);add(s,cylX(x,y+.86,z,.17,.30,.03),12);add(s,cylX(X-.34,y+.86,z,.12,.05,.02),1);add(s,cylX(X-.42,y+.86,z,.05,.05,.01),7);add(s,cap(x,y,z,[0,-1.1,0],[0,-.78,-.02],.14),12);
  // the head: ribs, a belt, a thick rib in the middle
  const e=sm(el(x,y-.28,z,.74,1.02,.62),box(x,y-.24,z,.52,.72,.40,.26),.22),u=x-round(x/.155)*.155,slot=max(abs(u)-.040,-(abs(h)-.40),X-.72);
  add(s,max(e,-max(slot,-(e+.09))*.9),12);add(s,e+.10,10);add(s,max(e-.05,abs(h)-.40),12);add(s,max(e-.07,abs(abs(h)-.40)-.035),1);add(s,max(e-.06,abs(h)-.30,-z),2);add(s,max(e-.08,abs(abs(h)-.31)-.022,-z,X-.68),7);
  add(s,max(e-.05,X-.10,abs(abs(h)-.72)-.30),1);add(s,max(e-.06,X-.02,abs(abs(h)-.72)-.28),7);return s}}};
const five=(k,o)=>[-2,-1,0,1,2].map(y=>({yaw:y*k,...o})),m=(i,loop)=>({in:i,loop});
export const calm=[0,.05].flatMap(nod=>five(.07,{nod}));
export const moods={
 glad:m({nod:-.05},[-.10,-.05,0,.05,.10].map(roll=>({nod:-.10,roll}))),
 low:m({nod:.13},[{nod:.26,yaw:-.05},{nod:.28},{nod:.26,yaw:.05}]),
 think:m({roll:.06,yaw:-.07},[{roll:.14,yaw:-.20},{roll:.12,yaw:-.17},{roll:.14,yaw:-.14}]),
 surprise:m({nod:-.07},[{nod:-.18},{nod:-.15}]),
 worry:m({nod:.05,yaw:-.05},[{nod:.12,yaw:-.14,roll:-.06},{nod:.12,yaw:-.11,roll:-.05}]),
 angry:m({nod:.08},[{nod:.17,yaw:-.05},{nod:.20},{nod:.17,yaw:.05}]),
 alarm:m({},[-2,-1,0,1,2].map(y=>({yaw:y*.11,nod:-.04})))};
