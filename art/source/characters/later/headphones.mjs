// Headphones on a head whose face is a record, and the voice stands in its widest groove. Another record is the collar, it turns on a cabinet, and the arm of a gramophone lies on it.
// After photos: headphones with a wide band, a sound box with holes like keys on its bent arm, the grooves and the light of vinyl. Materials as in ../story.mjs
const {hypot,abs,max,min,sin,cos,atan2,PI,round,floor}=Math;
const NECK=-.95,TURN=PI*2/9,TOP=-1.24,FAR=1.34,LABEL=.52,YAW=.42,FACE=.02;
const hash=k=>{const v=sin(k*12.9898)*43758.5453;return v-floor(v)},wrap=a=>a-2*PI*round(a/(2*PI)),saw=(v,n)=>((v/n)%1+1)%1;
// into the head, which turns, nods and leans on its neck, and out of it again
const J=(x,y,z,s)=>{if(!s||!(s.yaw||s.nod||s.roll))return[x,y,z];y-=NECK;const p=s.yaw||0,q=s.nod||0,r=s.roll||0,X=x*cos(p)-z*sin(p),Z=x*sin(p)+z*cos(p),Y=y*cos(q)+Z*sin(q),W=-y*sin(q)+Z*cos(q);return[X*cos(r)+Y*sin(r),-X*sin(r)+Y*cos(r)+NECK,W]};
const F=([x,y,z],s)=>{const p=s?.yaw||0,q=s?.nod||0,r=s?.roll||0;y-=NECK;[x,y]=[x*cos(r)-y*sin(r),x*sin(r)+y*cos(r)];const Y=y*cos(q)-z*sin(q),Z=y*sin(q)+z*cos(q);return[x*cos(p)+Z*sin(p),Y+NECK,-x*sin(p)+Z*cos(p)]};
// how far out a place of the face is: 1 at its rim
const face=(x,y)=>hypot(x/.66,(y-FACE)/.80);
// what is shade on the record: the gaps between the tracks, two wedges of light, the label and its print. A gap that lies across the view is drawn wider, or it breaks
const vinyl=(x,z,spin)=>{const r=hypot(x,z),a=atan2(x,z);
  if(r<LABEL)return!(abs(r-.40)<.05&&saw(a+spin,PI*2/3)<.62);
  if([.35,.70].some(k=>abs(r-LABEL-(FAR-LABEL)*k)<.008+.011*abs(cos(a+YAW))))return true;
  const w=.13+.13*hash(floor(r*26)*1.7);return r<FAR-.06&&r>LABEL+.05&&(abs(wrap(a-1.15))<w||abs(wrap(a+1.7))<w)};
// a soft curve through points, and the room it takes
const curve=P=>{const at=[P[0]];for(let i=0;i+1<P.length;i++){const[a,b,c,d]=[-1,0,1,2].map(k=>P[max(0,min(P.length-1,i+k))]);for(let k=1;k<=4;k++){const t=k/4;at.push([0,1,2].map(q=>.5*(2*b[q]+(c[q]-a[q])*t+(2*a[q]-5*b[q]+4*c[q]-d[q])*t*t+(3*b[q]-a[q]-3*c[q]+d[q])*t**3)))}}
  return{at,lo:[0,1,2].map(q=>min(...at.map(p=>p[q]))),hi:[0,1,2].map(q=>max(...at.map(p=>p[q])))}};
const ARM=curve([[-1.0,-1.42,-.55],[-1.0,-1.12,-.50],[-.80,-.96,-.10],[-.48,-1.0,.50]]);
export const solid=({sm,el,cap,box,cylX,cylY,rot,add})=>{
const cylZ=(x,y,z,r,h,e)=>cylX(z,x,y,r,h,e);let now;
// a part that is farther away than its shadow reaches is only the room it stands in
const far=(s,d)=>d>.3&&(add(s,d,0),true);
function body(s,x,y,z){if(far(s,y+1.10))return;const[p,o]=rot(x,z,-.10),r=hypot(x,z);
  // the record, its plate, the cabinet with its louvres
  add(s,cylY(x,y-TOP,z,FAR,.035,.02),2);add(s,max(abs(r-LABEL)-.022,abs(y-TOP)-.045),1);add(s,cylY(x,y+1.34,z,1.08,.06,.02),4);
  add(s,box(p,y+1.50,o,1.30,.08,1.02,.03),15);add(s,box(p,y+1.63,o,1.22,.06,.95,.02),7);add(s,box(p,y+1.73,o,1.26,.05,.98,.02),1);
  add(s,box(p,y+2.8,o,1.20,1.05,.90,.03),13);add(s,box(p,y+2.42,o-.90,.90,.50,.02,.01),10);for(let k=0;k<4;k++){const[v,w]=rot(y+2.04+k*.24,o-.92,.6);add(s,box(p,v,w,.88,.03,.10,.01),4)}
  add(s,max(abs(o-.90)-.04,abs(max(abs(p)-.92,abs(y+2.42)-.52)-.03)-.03),4);arm(s,x,y,z)}
function arm(s,x,y,z){const{at,lo,hi}=ARM,out=(v,q)=>max(lo[q]-v,0,v-hi[q]);if(far(s,hypot(out(x,0),out(y,1),out(z,2))-.36))return;
  for(let i=0;i+1<at.length;i++)add(s,cap(x,y,z,at[i],at[i+1],.085),12);add(s,cylY(x+1.0,y+1.40,z+.55,.17,.05,.02),1);
  // its sound box: a rim, a cover with holes like keys, the needle under it
  const[u,b]=rot(x+.42,z-.62,-.5),[v,w]=rot(y+1.02,b,-.35),k=.27,U=u/k,V=v/k,W=w/k,r=hypot(U,V),q=atan2(U,V),put=(d,m)=>add(s,d*k,m);put(cylZ(U,V,W+.02,.74,.17,.05),1);put(max(abs(r-.60)-.030,abs(W-.16)-.03),7);
  const dome=max(el(U,V,W-.10,.58,.58,.16),-(W-.05)),t=(saw(q/(PI/3)+.5,1)-.5)*(PI/3),e=abs(sin(t)*r),o=cos(t)*r;put(dome,15);put(max(dome-.02,min(hypot(e,o-.40)-.095,max(e-.045,abs(o-.28)-.13))),10);put(hypot(U,V,W-.26)-.08,7);
  add(s,cap(u,y+1.02,b,[0,-.18,0],[0,-.24,.03],.03),7)}
function head(s,x,y,z){const X=abs(x),e=sm(el(x,y-.16,z+.10,.78,.94,.92),el(x,y+.30,z-.10,.56,.60,.70),.25),g=face(x,y);
  add(s,e,15);add(s,max(e-.05,abs(g-1.03)-.07,-(z-.05))*.8,1);add(s,max(e-.03,g-1,-(z-.05))*.8,2);add(s,max(e-.02,X-.016,-(y-.80)),7);add(s,max(e-.02,abs(z+.10)-.016,y-.9),7);
  // the cups and the band that holds them
  add(s,cylX(X-.82,y-.04,z+.06,.44,.12,.08),7);add(s,cylX(X-.98,y-.04,z+.06,.42,.08,.03),15);add(s,max(abs(X-1.065)-.012,abs(hypot(y-.04,z+.06)-.30)-.025),7);add(s,cylX(X-1.09,y-.04,z+.06,.15,.04,.02),1);add(s,cylX(X-1.13,y-.04,z+.06,.05,.02,.01),7);
  const r=hypot(x,(y-.10)*.98);add(s,max(abs(r-1.13)-.040,abs(z+.06)-.15,-(y-.06)),15);add(s,max(abs(r-1.06)-.045,abs(z+.06)-.19,-(y-.78)),7);add(s,box(X-1.13,y-.38,z+.06,.055,.12,.10,.02),1)}
return{yaw:YAW,pit:.16,K:33,CX:50,CY:46,waves:[{half:23,amp:10,seed:3,on:'glass'}],
 glint:p=>{if(p[1]<-1)return vinyl(p[0],p[2],now?.spin||0);const[x,y]=J(...p,now),g=face(x,y);return abs(y-FACE)>.30&&[.60,.74,.88].some(k=>abs(g-k)<.022)},
 mid:st=>[F([-.3,FACE,.84],st),F([.3,FACE,.84],st)],
 w3:p=>{const i=round(p[0]*33);return abs((p[1]-FACE)*33)<=10*max(0,1-abs(i)/24)**.7*abs(sin((i+3)*.9+1.3)*sin((i+3)*.31+.4))*1.3+.6},
 f(x,y,z,st){now=st;const s={d:9,m:0};body(s,x,y,z);[x,y,z]=J(x,y,z,st);
  add(s,cylY(x,y+1.02,z,.20,.24,.02),7);for(const k of[0,1,2])add(s,cylY(x,y+.96+k*.09,z,.27,.025,.01),4);add(s,cylY(x,y+1.19,z,.13,.04,.01),1);head(s,x,y,z);return s}}};
// spin: the record
const spin=(o,n=3)=>Array.from({length:n},(_,s)=>({...o,spin:s*TURN})),turns=l=>l.map((o,i)=>({...o,spin:i*TURN})),m=(i,loop)=>({in:i,loop});
export const calm=[-2,-1,0,1,2].flatMap(t=>spin({yaw:t*.07,roll:t*.03}));
export const moods={
 glad:m({nod:-.05},[...spin({nod:-.10,roll:-.11}),...spin({nod:-.10,roll:.11})]),
 low:m({nod:.13,roll:.03},turns([{nod:.26,roll:.06},{nod:.28,roll:.07},{nod:.26,roll:.08}])),
 think:m({roll:.08,yaw:-.08},spin({roll:.17,yaw:-.20,nod:-.03})),
 surprise:m({nod:-.07},turns([{nod:-.18},{nod:-.15}])),
 worry:m({nod:.05,yaw:-.05},turns([{nod:.12,yaw:-.14,roll:-.06},{nod:.12,yaw:-.10,roll:-.05}])),
 angry:m({nod:.08},turns([{nod:.17,yaw:-.05},{nod:.20},{nod:.17,yaw:.05}])),
 alarm:m({},turns([-2,-1,0,1,2].map(y=>({yaw:y*.11,nod:-.04,roll:y*.03}))))};
