// A surveyor: a theodolite on the shoulders of a vest with pale bands. It has a handle like a kettle, a telescope with its cap on between two standards, keys, and a screen: there the voice stands.
// After photos of the instruments that stand at every building site. Materials as in ../story.mjs, 5 a pale edge that falls to shade and not to the tone of the sky
const {hypot,abs,max,min,sin,cos,atan2,PI,round}=Math;
const NECK=-.95,SCREEN=.16,AXIS=.86,c01=v=>max(0,min(1,v)),saw=(v,n)=>((v/n)%1+1)%1;
const mark=(a,n,r)=>abs(saw(a*n/(2*PI)+.5,1)-.5)*(2*PI/n)*r;
// into the head, which turns, nods and leans on its neck, and out of it again
const J=(x,y,z,s)=>{if(!s||!(s.yaw||s.nod||s.roll))return[x,y,z];y-=NECK;const p=s.yaw||0,q=s.nod||0,r=s.roll||0,X=x*cos(p)-z*sin(p),Z=x*sin(p)+z*cos(p),Y=y*cos(q)+Z*sin(q),W=-y*sin(q)+Z*cos(q);return[X*cos(r)+Y*sin(r),-X*sin(r)+Y*cos(r)+NECK,W]};
const F=([x,y,z],s)=>{const p=s?.yaw||0,q=s?.nod||0,r=s?.roll||0;y-=NECK;[x,y]=[x*cos(r)-y*sin(r),x*sin(r)+y*cos(r)];const Y=y*cos(q)-z*sin(q),Z=y*sin(q)+z*cos(q);return[x*cos(p)+Z*sin(p),Y+NECK,-x*sin(p)+Z*cos(p)]};
export const solid=({sm,el,cap,box,cylX,cylY,rot,add})=>{
const cylZ=(x,y,z,r,h,e)=>cylX(z,x,y,r,h,e);
// a part that is farther away than its shadow reaches is only the room it stands in
const far=(s,d)=>d>.3&&(add(s,d,0),true);
function body(s,x,y,z){if(far(s,y+1.05))return;const X=abs(x),r=hypot(x,z*1.05);
  let t=cap(X,y,z,[.15,-1.74,-.10],[1.08,-1.99,-.10],.34,.36);t=sm(t,el(x,y+2.92,z+.02,1.20,1.30,.72),.3);add(s,t,3);
  add(s,max(t-.055,abs(X-.66)-.12),1);add(s,max(t-.055,abs(y+2.04)-.065,-z),1);add(s,max(t-.03,abs(x-.02)-.014,-z),7);
  add(s,max(abs(r-.50-.25*(-1.3-y))-.05,abs(y+1.44)-.17),3);add(s,max(abs(r-.48)-.065,abs(y+1.27)-.03),5)}
// a plate with three screws, and the circle it turns on with its degrees
function foot(s,x,y,z){if(far(s,hypot(max(hypot(x,z)-.7,0),max(abs(y+1.05)-.22,0))))return;add(s,cylY(x,y+1.18,z,.62,.06,.02),1);
  for(const a of[.5,2.6,4.7]){const u=x-.46*sin(a),v=z-.46*cos(a);add(s,max(hypot(u,v)-.15-.012*cos(atan2(u,v)*16),abs(y+1.03)-.07),4)}add(s,cylY(x,y+1.03,z,.24,.12,.02),7);
  add(s,cylY(x,y+.90,z,.66,.055,.02),5);add(s,max(abs(hypot(x,z)-.66)-.012,abs(y+.90)-.04,mark(atan2(x,z),36,.66)-.022),7)}
// tele: how far the telescope looks up
function head(s,x,y,z,tele){const X=abs(x);
  add(s,box(x,y+.50,z,.90,.34,.50,.12),15);add(s,box(X-.74,y-.22,z,.17,.92,.40,.11),15);add(s,box(X-.74,y-.22,z,.172,.70,.30,.06),13);
  {const[v,w]=rot(y-SCREEN,z-.44,.10);add(s,box(x,v,w,.57,.45,.16,.06),13);add(s,box(x,v,w-.10,.56,.38,.07,.05),1);add(s,box(x,v,w-.13,.52,.335,.06,.03),2)}
  {const k=max(-2,min(2,round(x/.17))),j=y>-.47?0:1;add(s,box(x-k*.17,y+.41+j*.14,z-.50,.058,.042,.03,.01),7);add(s,box(x-.62,y+.48,z-.50,.10,.11,.03,.01),7)}
  {const[v,w]=rot(y-AXIS,z,tele);add(s,cylZ(x,v,w,.28,.56,.04),13);add(s,cylZ(x,v,w-.50,.32,.09,.02),1);add(s,cylZ(x,v,w-.60,.27,.03,.01),5);add(s,cylZ(x,v,w+.58,.20,.08,.02),7)}
  add(s,cylX(x,y-AXIS,z,.14,.62,.02),7);add(s,cylX(X-.94,y-AXIS,z,.20,.05,.02),1);add(s,cylX(X-1.0,y-AXIS,z,.13,.04,.01),7);add(s,cylX(X-.95,y+.14,z-.06,.15,.07,.02),4);add(s,cylX(X-1.03,y+.14,z-.06,.09,.02,.01),7);
  add(s,cap(X,y,z,[.74,1.1,0],[.66,1.44,0],.085),1);add(s,cap(X,y,z,[.66,1.44,0],[0,1.46,0],.085),1);add(s,cylX(x,y-1.46,z,.115,.42,.03),7);const k=max(-2,min(2,round(x/.14)));add(s,cylX(x-k*.14,y-1.46,z,.122,.012,.004),4)}
return{yaw:.42,pit:.08,K:32,CX:50,CY:52,waves:[{half:16,amp:8,seed:0,on:'glass'}],
 mid:st=>[F([-.3,SCREEN,.63],st),F([.3,SCREEN,.63],st)],
 w3:p=>{const i=round(p[0]*32);return abs((p[1]-SCREEN)*32)<=8*max(0,1-abs(i)/17)**.7*abs(sin(i*.9+1.3)*sin(i*.31+.4))*1.3+.6},
 f(x,y,z,st){const s={d:9,m:0};body(s,x,y,z);[x,y,z]=J(x,y,z,st);foot(s,x,y,z);head(s,x,y,z,st?.tele||0);return s}}};
const five=(k,o)=>[-2,-1,0,1,2].map(y=>({yaw:y*k,...o})),m=(i,loop)=>({in:i,loop});
// five turns, the telescope level and raised a little
export const calm=[...five(.08),...five(.08,{tele:.14})];
export const moods={
 glad:m({nod:-.04,tele:.20},[-.08,-.04,0,.04,.08].map((roll,i)=>({nod:-.07,roll,tele:i%2?.50:.36}))),
 low:m({nod:.08,tele:-.25},[{nod:.15,yaw:-.04,tele:-.55},{nod:.17,tele:-.60},{nod:.15,yaw:.04,tele:-.55}]),
 think:m({yaw:-.08,roll:.04},[{yaw:-.20,roll:.09,tele:.10},{yaw:-.17,roll:.08,tele:.22},{yaw:-.14,roll:.09,tele:.34}]),
 surprise:m({nod:-.05,tele:.30},[{nod:-.11,tele:.75},{nod:-.09,tele:.62}]),
 worry:m({nod:.04,yaw:-.05,tele:-.10},[{nod:.08,yaw:-.14,roll:-.05,tele:-.22},{nod:.08,yaw:-.11,roll:-.04,tele:-.12}]),
 angry:m({nod:.06},[{nod:.12,yaw:-.04,tele:-.20},{nod:.14,tele:-.28},{nod:.12,yaw:.04,tele:-.20}]),
 alarm:m({tele:.06},[-2,-1,0,1,2].map((y,i)=>({yaw:y*.11,nod:-.03,tele:i%2?.25:-.10})))};
