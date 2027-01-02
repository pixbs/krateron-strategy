// The keeper of a lighthouse: a lantern room on a seaman's jumper. Its lamp shines inwards, on the book he reads, and the voice stands in that beam.
// After photos: a six-sided lantern with its vent and ball, and in it a lens of glass rings. Materials as in ../story.mjs, 5 a pale edge that falls to shade and not to the tone of the sky, 16 always lit
const {hypot,abs,max,min,sin,cos,atan2,PI,sqrt}=Math;
export const solid=({sm,el,cap,cylY,box,rot,add})=>{
const NECK=-.95,TURN=-.20;let now;
// into the head, which turns, nods and leans on its neck, and out of it again
const J=(x,y,z,s)=>{if(!s||!(s.yaw||s.nod||s.roll))return[x,y,z];y-=NECK;const p=s.yaw||0,q=s.nod||0,r=s.roll||0,X=x*cos(p)-z*sin(p),Z=x*sin(p)+z*cos(p),Y=y*cos(q)+Z*sin(q),W=-y*sin(q)+Z*cos(q);return[X*cos(r)+Y*sin(r),-X*sin(r)+Y*cos(r)+NECK,W]};
const F=([x,y,z],s)=>{const p=s?.yaw||0,q=s?.nod||0,r=s?.roll||0;y-=NECK;[x,y]=[x*cos(r)-y*sin(r),x*sin(r)+y*cos(r)];const Y=y*cos(q)-z*sin(q),Z=y*sin(q)+z*cos(q);return[x*cos(p)+Z*sin(p),Y+NECK,-x*sin(p)+Z*cos(p)]};
// distance to six walls, one of them in front
const six=(x,z)=>{x=abs(x);z=abs(z);return max(z,x*.866+z*.5)};
// how far it is to the next of n marks around the middle, r away from it
const mark=(a,n,r)=>abs(((a*n/(2*PI)+.5)%1+1.5)%1-.5)*(2*PI/n)*r;
function body(s,x,y,z){const X=abs(x),r=hypot(x,z*1.05),a=atan2(x,z);
  let t=cap(X,y,z,[.15,-1.72,-.10],[1.08,-1.97,-.10],.34,.36);t=sm(t,el(x,y+2.90,z+.02,1.20,1.30,.72),.3);add(s,t,3);
  // a thick roll-neck: two rolls, ribbed
  for(const[h,R,w]of[[-1.29,.52,.12],[-1.48,.60,.15]]){const d=hypot(r-R,(y-h)*1.05)-w;add(s,d,1);add(s,max(d-.012,mark(a,26,R)-.018),4)}
  // the collar of the jacket stands open in front, with a pale edge
  const open=.55-abs(a)-.6*(y+1.6);add(s,max(abs(r-.86-.30*(y+1.6))-.045,abs(y+1.60)-.25,open)*.8,3);add(s,max(abs(r-.935)-.06,abs(y+1.35)-.03,open)*.8,5);
  for(const k of[0,1,2])for(const q of[-.27,.21])add(s,max(t-.05,hypot(x-q,y+1.89+k*.19)-.055,-z),1);add(s,max(t-.03,abs(x-.36)-.016,-z),7)}
// a dome with ribs on its eave, above it the vent and the ball
function roof(s,x,y,z){const r=hypot(x,z),a=atan2(x,z),h=six(x,z),d=max(el(x,y-.95,z,.90,.42,.90),-(y-.95));
  add(s,max(h-1.0,abs(y-.87)-.055),5);add(s,max(h-.93,abs(y-.94)-.03),7);
  add(s,d,15);add(s,max(d-.02,mark(a,6,r)-.02),4);add(s,max(d-.012,abs(r-.56)-.014),4);
  add(s,cylY(x,y-1.37,z,.20,.09,.02),7);add(s,cylY(x,y-1.46,z,.27,.03,.01),1);add(s,el(x,y-1.59,z,.16,.14,.16),15);add(s,cap(x,y,z,[0,1.7,0],[0,2.2,0],.018),7)}
function book(s,x,y,z,leaf){const X=abs(x),[b,c]=rot(y+.66,z-.30,-.95),H=.09*sin(min(1,X/.52)*PI*.9)+.02,d=max(abs(b-H)-.045,abs(c)-.25,X-.52);
  add(s,d*.8,16);add(s,max(abs(b-H+.07)-.03,abs(c)-.29,X-.57)*.8,7);add(s,max(d-.012,X-.016),7);
  // lines of print
  add(s,max(d-.012,abs(((c/.11)%1+1)%1-.5)*.11-.011,abs(X-.28)-.16,abs(c)-.19),4);
  if(leaf!==undefined){const[u,v]=rot(x,b-.05,-leaf);add(s,box(u-.25,v,c,.25,.012,.25,.01)*.8,16)}}
return{yaw:.34,pit:.06,K:33,CX:50,CY:60,waves:[{half:18,amp:9,seed:3,on:'glass'}],
 mid:st=>[F([-.26,.03,0],st),F([.40,.03,0],st)],
 w3:p=>{const u=(p[0]-.07)*33;return abs(u)<19&&p[2]>-.2&&abs((p[1]-.03)*33)<=9*(1-abs(u)/19)**.7*abs(sin((Math.round(u)+3)*.9+1.3))*1.3+.6},
 // the beam: from the lens, a little wider down to the book
 glint:p=>{const[x,y,z]=J(...p,now),b=now?.beam??1;return y<.47&&abs(x*cos(TURN)-z*sin(TURN)-.05)<(.44+(.47-y)*.14)*b},
 f(x,y,z,st){now=st;const s={d:9,m:0};body(s,x,y,z);[x,y,z]=J(x,y,z,st);[x,z]=[x*cos(TURN)-z*sin(TURN),x*sin(TURN)+z*cos(TURN)];const h=six(x,z);
  roof(s,x,y-(st?.up||0),z);
  // the gallery, and what it stands on
  add(s,max(h-1.06,abs(y+.85)-.055),5);add(s,cylY(x,y+.97,z,.78,.07,.02),7);add(s,cylY(x,y+1.06,z,.60,.03,.01),1);add(s,cylY(x,y+1.24,z,.42,.20,.02),7);
  // the room: dark behind, the beam in its middle, a post at each corner
  add(s,max(abs(h-.86)-.02,abs(y)-.83,z+.05),2);add(s,max(abs(z)-.01,abs(x)-.84,abs(y)-.83),2);add(s,max(h-.84,abs(y+.80)-.015),2);
  for(let k=0;k<6;k++){const t=k*PI/3+PI/6,p=[sin(t),0,cos(t)];add(s,cap(x,y,z,[p[0],-.82,p[2]],[p[0],.82,p[2]],.026),5)}
  x-=.05;const r=hypot(x,z),a=atan2(x,z);
  // the lens, its open end down: bright rings, a dark joint under each, and a frame that turns
  {const v=y-.47,q=((v/.10)%1+1)%1,R=.28+.18*sqrt(max(0,1-(v/.60)**2)),d=max(r-R-.06*(1-q),-v,v-.38)*.6;add(s,d,q<.22?7:a<-.55?4:16);add(s,max(d-.025,mark(a+(st?.spin||0),9,R)-.018),7)}
  add(s,cylY(x,y-.455,z,.52,.026,.01),1);
  book(s,x,y,z,st?.leaf);
  return s}}};
const five=(k,o)=>[-2,-1,0,1,2].map(y=>({yaw:y*k,...o})),spin=(o,n=3)=>[...Array(n)].map((_,s)=>({...o,spin:s*2*PI/27})),m=(i,loop)=>({in:i,loop});
export const calm=[0,1,2].flatMap(s=>five(.07,{spin:s*2*PI/27}));
export const moods={
 glad:m({nod:-.05,up:.03},[-.10,-.05,0,.05,.10].map((roll,i)=>({nod:-.09,roll,up:.05,beam:1.35,spin:i%3*2*PI/27}))),
 low:m({nod:.08,beam:.85},[{nod:.19,beam:.6,yaw:-.05},{nod:.21,beam:.6},{nod:.19,beam:.6,yaw:.05}]),
 think:m({roll:.05,leaf:.5},[{roll:.11,yaw:-.12,leaf:.9},{roll:.10,yaw:-.10,leaf:1.5},{roll:.11,yaw:-.08,leaf:2.1}]),
 surprise:m({nod:-.06,up:.12},[{nod:-.13,up:.34,beam:1.35},{nod:-.11,up:.26,beam:1.35}]),
 worry:m({nod:.04,yaw:-.04,beam:.9},[{nod:.09,yaw:-.12,roll:-.06,beam:.75},{nod:.09,yaw:-.09,roll:-.05,beam:.85}]),
 angry:m({nod:.07},[{nod:.15,yaw:-.04,up:-.02},{nod:.18,up:-.02},{nod:.15,yaw:.04,up:-.02}]),
 alarm:m({up:.03},[-2,-1,0,1,2].map((y,i)=>({yaw:y*.10,nod:-.03,up:.04,beam:i===2?0:1.35,spin:i%3*2*PI/27})))};
