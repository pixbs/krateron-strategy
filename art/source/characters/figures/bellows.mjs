// The smith: under an iron hat his face is the leather of a bellows, in folds down to a board that is his jaw, on shoulders of heavy plate. One fold is wide and dark, it opens as he breathes, and there the voice stands.
// After photos: an iron hat with its comb, its rivets and its wide brim; the folds of a bellows with a pale edge on each. Materials as in ../story.mjs
const {hypot,abs,max,min,sin,cos,atan2,PI,pow,round}=Math;
export const solid=({sm,el,cap,box,cylY,rot,add})=>{
const NECK=-.95,MOUTH=-.10,OPEN=.29,c01=v=>max(0,min(1,v)),saw=(v,n)=>((v/n)%1+1)%1;
// into the head, which turns, nods and leans on its neck, and out of it again
const J=(x,y,z,s)=>{if(!s||!(s.yaw||s.nod||s.roll))return[x,y,z];y-=NECK;const p=s.yaw||0,q=s.nod||0,r=s.roll||0,X=x*cos(p)-z*sin(p),Z=x*sin(p)+z*cos(p),Y=y*cos(q)+Z*sin(q),W=-y*sin(q)+Z*cos(q);return[X*cos(r)+Y*sin(r),-X*sin(r)+Y*cos(r)+NECK,W]};
const F=([x,y,z],s)=>{const p=s?.yaw||0,q=s?.nod||0,r=s?.roll||0;y-=NECK;[x,y]=[x*cos(r)-y*sin(r),x*sin(r)+y*cos(r)];const Y=y*cos(q)-z*sin(q),Z=y*sin(q)+z*cos(q);return[x*cos(p)+Z*sin(p),Y+NECK,-x*sin(p)+Z*cos(p)]};
// how far it is to the next of n marks around the middle, r away from it
const mark=(a,n,r)=>abs(saw(a*n/(2*PI)+.5,1)-.5)*(2*PI/n)*r;
// plate armour, too much of it: a gorget of rings, on each shoulder three caps that lie over each other
function body(s,x,y,z){const X=abs(x),r=hypot(x,z*1.05),a=atan2(x,z);
  const t=sm(cap(X,y,z,[.15,-1.84,-.10],[1.0,-2.10,-.10],.32,.34),el(x,y+2.74,z+.02,1.10,1.25,.74)+.05*min(1,X*3),.3);add(s,t,13);add(s,max(t-.02,abs(x-.02)-.014,-z),7);
  for(const[h,R]of[[-1.20,.50],[-1.38,.60],[-1.57,.72]]){add(s,max(r-R-.30*(h-y),abs(y-h)-.085)*.85,13);add(s,max(abs(r-R+.01)-.035,abs(y-h-.07)-.022)*.85,1);add(s,hypot(mark(a,14,R),y-h+.015,r-R-.02)-.030,a>.45?7:1)}
  const[p,q]=rot(X-.96,y+1.74,.30),w=z+.08;
  for(const k of[2,1,0]){const u=p-.05*k,v=q+.17*k,A=.44+.07*k,C=.50+.06*k,e=el(u,v,w,A,.30+.02*k,C),f=atan2(u/A,w/C);add(s,max(e,-v)*.85,1);add(s,max(e-.03,abs(v+.005)-.026)*.85,7);add(s,max(hypot(mark(f,12,A),v-.085,e)*.9-.030,-.72*A-u),7)}}
// a skull with a comb, a band with rivets, a brim that falls a little
function hat(s,x,y,z,r,a){const e=el(x,y-.44,z,.84,.74,.88),t=r-.82,h=y-.50+.42*t+.25*t*t;add(s,max(e,.46-y),13);add(s,max(e-.07,abs(x)-.05,.5-y),1);
  add(s,max(abs(h)-.035,-t-.04,t-.50)*.75,15);add(s,max(abs(h+.05)-.02,-t-.04,t-.47)*.75,10);add(s,max(abs(h)-.055,abs(t-.50)-.035)*.75,1);
  add(s,max(e-.03,abs(y-.56)-.06),1);add(s,hypot(mark(a,18,.86),y-.56,r-.87)-.030,7);add(s,hypot(mark(a,22,1.2),t-.38,h-.03)-.030,7)}
return{yaw:.38,pit:.06,K:32,CX:49,CY:50,waves:[{half:24,amp:9,seed:4,on:'glass'}],
 // bowed, the brim hides the upper half of the fold
 mid:st=>[-.3,.3].map(x=>F([x,MOUTH-.4*max(0,st?.nod||0),.72],st)),
 w3:p=>{const i=round(atan2(p[0],p[2])*.76*32);return abs(i)<25&&abs((p[1]-MOUTH)*32)<=9*(1-abs(i)/25)**.7*abs(sin((i+4)*.9+1.3)*sin((i+4)*.31+.4))*1.3+.6},
 f(x,y,z,st){const s={d:9,m:0};if(y>-.60)add(s,y+.92,0);else body(s,x,y,z);[x,y,z]=J(x,y,z,st);const X=abs(x),r=hypot(x,z*.97),a=atan2(x,z),o=st?.open??OPEN,h=y-MOUTH;
  add(s,cylY(x,y+1.05,z,.44,.24,.02),7);
  // the hat goes up as the mouth opens, the jaw goes down
  hat(s,x,y-(o-OPEN)*.8-(st?.up||0),z,r,a);const low=-.84-(o-OPEN)*.8;
  // the wide fold, and under it three narrow ones, each lit from above. One more shows under the hat
  add(s,max(r-.76,abs(h)-o-.02,-.2-z)*.8,2);
  {const top=MOUTH-o,p=(top-low)/3,b=.80-.16*pow(c01((top-y)/(top-low)),1.4),k=h>0?saw(h-o,.15):saw(y-low,p);add(s,max(r-b+.02-.10*(1-k),o-abs(h),low-y,y-.46)*.55,k<.2?7:1);add(s,max(r-.83,abs(abs(h)-o-.02)-.03)*.6,1)}
  add(s,max(hypot(x,z)-.84,abs(h)-.55,z+.05)*.9,13);
  // the board that is his jaw, and a strap of iron at both sides
  add(s,cylY(x,y-low+.06,z,.70,.07,.02),1);add(s,hypot(mark(a,14,.70),y-low+.06,r-.71)-.030,7);add(s,cylY(x,y-low+.15,z,.60,.03,.01),7);
  add(s,box(X-.84,y+.20,z+.02,.045,.68,.10,.02),15);for(const q of[.32,-.72])add(s,hypot(X-.90,y-q,z+.02)-.045,7);
  return s}}};
const five=(k,o)=>[-2,-1,0,1,2].map(y=>({yaw:y*k,...o})),m=(i,loop)=>({in:i,loop});
export const calm=[.24,.29,.34].flatMap(open=>five(.07,{open}));
export const moods={
 glad:m({nod:-.05,open:.32},[-.10,-.05,0,.05,.10].map((roll,i)=>({nod:-.10,roll,open:i%2?.38:.32}))),
 low:m({nod:.09,open:.27},[{nod:.17,yaw:-.05,open:.24},{nod:.19,open:.26},{nod:.17,yaw:.05,open:.28}]),
 think:m({roll:.06,yaw:-.07,open:.27},[{roll:.13,yaw:-.19,open:.26},{roll:.11,yaw:-.16,open:.29},{roll:.13,yaw:-.13,open:.32}]),
 surprise:m({nod:-.07,open:.36,up:.05},[{nod:-.15,open:.44,up:.14},{nod:-.13,open:.40,up:.10}]),
 worry:m({nod:.05,yaw:-.05,open:.26},[{nod:.07,yaw:-.14,roll:-.06,open:.25},{nod:.07,yaw:-.11,roll:-.05,open:.29}]),
 angry:m({nod:.06,open:.32},[{nod:.11,yaw:-.04,open:.37},{nod:.14,open:.33},{nod:.11,yaw:.04,open:.29}]),
 alarm:m({open:.35},[-2,-1,0,1,2].map((y,i)=>({yaw:y*.10,nod:-.04,open:i%2?.30:.40})))};
