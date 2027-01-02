// A collector of sounds: the horn of a gramophone on a neck of brass pipe, over a coat with a soft scarf. His records look out of the satchel on his back. The voice stands in the throat of the horn.
// After photos: a horn of eight leaves, each with its rib, on the bent pipe that carries the sound up from the needle. Materials as in ../story.mjs
const {hypot,abs,max,min,sin,cos,atan2,PI,round,floor,pow}=Math;
const NECK=-.86,MOUTH=.42,UP=.10,c01=v=>max(0,min(1,v)),saw=(v,n)=>((v/n)%1+1)%1;
const hash=k=>{const v=sin(k*12.9898)*43758.5453;return v-floor(v)},mark=(a,n,r)=>abs(saw(a*n/(2*PI)+.5,1)-.5)*(2*PI/n)*r;
// into the head, which turns, nods and leans on its neck, and out of it again
const J=(x,y,z,s)=>{if(!s||!(s.yaw||s.nod||s.roll))return[x,y,z];y-=NECK;const p=s.yaw||0,q=s.nod||0,r=s.roll||0,X=x*cos(p)-z*sin(p),Z=x*sin(p)+z*cos(p),Y=y*cos(q)+Z*sin(q),W=-y*sin(q)+Z*cos(q);return[X*cos(r)+Y*sin(r),-X*sin(r)+Y*cos(r)+NECK,W]};
const F=([x,y,z],s)=>{const p=s?.yaw||0,q=s?.nod||0,r=s?.roll||0;y-=NECK;[x,y]=[x*cos(r)-y*sin(r),x*sin(r)+y*cos(r)];const Y=y*cos(q)-z*sin(q),Z=y*sin(q)+z*cos(q);return[x*cos(p)+Z*sin(p),Y+NECK,-x*sin(p)+Z*cos(p)]};
// what is shade on a record: the gaps between its tracks, two wedges of light, the label
const disc=(u,v,R)=>{const r=hypot(u,v)/R,a=atan2(u,v);return r<.34&&r>.06||[.55,.78].some(k=>abs(r-k)<.02)||r<.94&&(abs(a-.75)<.14+.12*hash(floor(r*16)*1.7)||abs(a+2.4)<.14+.12*hash(floor(r*16)*2.3))};
// the records on his back: where the middle of each is, and how large
const RECORDS=[[-.98,-1.20,-.52,.52],[-.70,-1.10,-.66,.52]];
// the pipe: up from the joint, back, and over into the throat of the horn
const PIPE=[[0,-.80,-.10],[0,-.66,-.28],[0,-.42,-.56],[0,-.12,-.80],[0,.16,-.82],[0,.32,-.66]];
export const solid=({sm,el,cap,box,cylX,cylY,rot,add})=>{
const cylZ=(x,y,z,r,h,e)=>cylX(z,x,y,r,h,e);
// a part that is farther away than its shadow reaches is only the room it stands in
const far=(s,d)=>d>.3&&(add(s,d,0),true);
function body(s,x,y,z){if(far(s,y+1.05))return;const X=abs(x),r=hypot(x,z*1.05),a=atan2(x,z);
  let t=cap(X,y,z,[.15,-1.76,-.10],[1.06,-2.00,-.10],.34,.36);t=sm(t,el(x,y+2.92,z+.02,1.18,1.30,.72),.3);add(s,t,3);
  // the scarf: one turn around the neck, one end with its stripes hangs down
  {const d=hypot(r-.56,y+1.42-.05*sin(a*2+.6))-.15;add(s,d,15);add(s,max(d-.012,mark(a+y*1.6,11,.6)-.016),4)}
  {const d=box(x-.16-.10*(-1.5-y),y+1.95,z-.66-.10*(-1.6-y),.17,.46,.06,.05);add(s,d,15);add(s,max(d-.012,abs(saw(y,.13)-.5)*.13-.014),4)}
  const b=(x+.05)*.72+(y+2.12)*.69;add(s,max(t-.045,abs(b)-.075),1);add(s,max(t-.03,abs(abs(b)-.105)-.025),7)}
// the satchel behind the near shoulder with two records in it
function satchel(s,x,y,z){if(far(s,box(x+.84,y+1.38,z+.58,.70,.80,.26,0)))return;for(const[a,b,c,R]of RECORDS){add(s,cylZ(x-a,y-b,z-c,R,.025,.01),2);add(s,max(abs(hypot(x-a,y-b)-R*.34)-.014,abs(z-c)-.032),7)}
  add(s,box(x+.84,y+1.72,z+.58,.56,.34,.20,.06),13);add(s,box(x+.84,y+1.42,z+.58,.58,.035,.22,.02),1)}
// the neck: rings of brass from the scarf up to a ball, in which the pipe turns
function neck(s,x,y,z){if(far(s,hypot(max(hypot(x,z+.08)-.42,0),max(abs(y+1.08)-.34,0))))return;add(s,cylY(x,y+1.16,z+.08,.22,.20,.02),7);for(const[h,r]of[[-1.02,.30],[-1.11,.32],[-1.20,.34]])add(s,cylY(x,y-h,z+.08,r,.030,.02),12);add(s,hypot(x,y-NECK,z+.08)-.25,12);add(s,cylY(x,y-NECK,z+.08,.27,.03,.01),1)}
function pipe(s,x,y,z){if(far(s,hypot(max(abs(x)-.2,0),max(abs(y+.24)-.66,0),max(abs(z+.46)-.50,0))))return;for(let i=0;i+1<PIPE.length;i++)add(s,cap(x,y,z,PIPE[i],PIPE[i+1],.150-.006*i),12);
  for(const[i,e]of[[1,.20],[3,.18]]){const a=PIPE[i],b=PIPE[i+1],d=[0,b[1]-a[1],b[2]-a[2]],l=hypot(...d),h=((y-a[1])*d[1]+(z-a[2])*d[2])/l,q=hypot(x,(y-a[1])*d[2]/l-(z-a[2])*d[1]/l);add(s,max(q-e,abs(h-.06)-.035),1)}}
// the horn: eight leaves that open from the throat, a rib between them, a pale bead around the lip
function horn(s,x,y,z){const[v,w]=rot(y-MOUTH,z-.10,-UP),r=hypot(x,v);if(far(s,hypot(max(r-1.05,0),max(abs(w+.22)-.60,0))))return;const a=atan2(x,v),leaf=abs(cos(a*4)),t=c01((w+.74)/1.04),R=.14+.84*pow(t,2.4),lip=.32-.08*(1-leaf);
  add(s,max(abs(r-R)*.50-.022,w-lip,-(w+.76)),15);add(s,max(abs(r-R)*.5-.034,w-lip+.01,-(w+.5),mark(a+PI/8,8,r)-.018),7);add(s,max(r-.64,abs(w-.10)-.015),2);add(s,max(abs(r-.645)-.016,abs(w-.115)-.015),7);add(s,(hypot(r-.985-.03*leaf,w-.29+.08*(1-leaf))-.038)*.8,1)}
return{yaw:.42,pit:.06,K:32,CX:52,CY:50,waves:[{half:20,amp:13,seed:3,on:'glass'}],
 glint:p=>{for(const[a,b,c,R]of RECORDS)if(abs(p[2]-c)<.04&&hypot(p[0]-a,p[1]-b)<R+.03)return disc(p[0]-a,p[1]-b,R);return false},
 mid:st=>[F([-.3,MOUTH,.22],st),F([.3,MOUTH,.22],st)],
 w3:p=>{const i=round(p[0]*32);return p[2]>0&&abs((p[1]-MOUTH)*32)<=12*max(0,1-abs(i)/20)**.7*abs(sin((i+3)*.9+1.3)*sin((i+3)*.31+.4))*1.3+.6},
 f(x,y,z,st){const s={d:9,m:0};body(s,x,y,z);satchel(s,x,y,z);neck(s,x,y,z);[x,y,z]=J(x,y,z,st);pipe(s,x,y,z);horn(s,x,y,z);return s}}};
const five=(k,o)=>[-2,-1,0,1,2].map(y=>({yaw:y*k,...o})),m=(i,loop)=>({in:i,loop});
// five turns, upright and tilted to listen
export const calm=[...five(.08),...five(.08,{roll:.07,nod:-.03})];
export const moods={
 glad:m({nod:-.07},[-.12,-.06,0,.06,.12].map(roll=>({nod:-.13,roll}))),
 low:m({nod:.16},[{nod:.32,yaw:-.05,roll:.03},{nod:.35,roll:.03},{nod:.32,yaw:.05,roll:.03}]),
 think:m({roll:.08,yaw:-.08},[{roll:.18,yaw:-.22,nod:-.04},{roll:.15,yaw:-.18,nod:-.04},{roll:.18,yaw:-.14,nod:-.02}]),
 surprise:m({nod:-.10},[{nod:-.24},{nod:-.20}]),
 worry:m({nod:.07,yaw:-.06},[{nod:.14,yaw:-.16,roll:-.07},{nod:.14,yaw:-.12,roll:-.06}]),
 angry:m({nod:.10},[{nod:.21,yaw:-.05},{nod:.25},{nod:.21,yaw:.05}]),
 alarm:m({},[-2,-1,0,1,2].map(y=>({yaw:y*.12,nod:-.05,roll:y*.03})))};
