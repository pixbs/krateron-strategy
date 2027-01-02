// Needle: the sound box of an old gramophone on its bent arm, over a record. The voice stands in the groove under the needle
const {hypot,abs,max,min,sin,cos,atan2,PI,round,pow,floor}=Math,YAW=.42,TURN=PI*2/9;
const hash=k=>{const v=sin(k*12.9898)*43758.5453;return v-floor(v)},wrap=a=>a-2*PI*round(a/(2*PI));
// the record: its middle, its size and the size of its label
const REC=[.10,-1.22,.06],FAR=1.42,LABEL=.46;
// the needle stays in its groove until the arm lifts it: all else turns about its tip. The drum looks up by BACK, for one sees all this from above
const TIP=[.24,REC[1]+.03,.80],NEEDLE=[0,-1.72,.13],BACK=.26,FOOT=[-.94,0,-.84],BOX=-.27;
const from=([x,y,z],{yaw:p,nod:q,roll:r})=>{[x,y]=[x*cos(r)-y*sin(r),x*sin(r)+y*cos(r)];const Y=y*cos(q)-z*sin(q),Z=y*sin(q)+z*cos(q);return[x*cos(p)+Z*sin(p),Y,-x*sin(p)+Z*cos(p)]};
const into=(x,y,z,{yaw:p,nod:q,roll:r})=>{const X=x*cos(p)-z*sin(p),Z=x*sin(p)+z*cos(p),Y=y*cos(q)+Z*sin(q);return[X*cos(r)+Y*sin(r),-X*sin(r)+Y*cos(r),-y*sin(q)+Z*cos(q)]};
const head=(st={})=>{const s={yaw:st.yaw||0,nod:(st.nod||0)-BACK,roll:(st.roll||0)+.05},p=from(NEEDLE,s);return{s,at:[TIP[0]-p[0]+(st.side||0),TIP[1]-p[1]+(st.up||0),TIP[2]-p[2]]}};
const CALM=head().at;
// the arm: up from its foot, over, and thinner to the drum. Short pieces of one smooth line, worked out once for each pose
let pose,kept;
const arm=st=>{if(kept&&pose===st)return kept;pose=st;
  const h=head(st),q=p=>from(p,h.s).map((v,i)=>v+h.at[i]),by=(p,k)=>p.map((v,i)=>v+(h.at[i]-CALM[i])*k);
  const K=[[FOOT[0],-1.6,FOOT[2]],[FOOT[0],-.5,FOOT[2]],by([FOOT[0],.28,FOOT[2]],.10),by([-.80,.86,-.74],.35),by([-.42,1.06,-.44],.6),q([-.14,.42,-.58]),q([0,.04,-.34]),q([0,0,-.1])],P=[];
  for(let i=0;i+1<K.length;i++){const a=K[max(0,i-1)],b=K[i],c=K[i+1],d=K[min(K.length-1,i+2)],n=i?6:1;for(let k=0;k<n;k++){const t=k/n;P.push(b.map((v,j)=>.5*(2*v+(c[j]-a[j])*t+(2*a[j]-5*v+4*c[j]-d[j])*t*t+(3*v-a[j]-3*c[j]+d[j])*t*t*t)))}}
  P.push(K.at(-1));const n=P.length-1,r=i=>.25-.10*max(0,i-2)/(n-2),side=f=>[0,1,2].map(j=>f(...P.map(p=>p[j])));
  return kept={...h,low:side(min).map(v=>v-.25),high:side(max).map(v=>v+.25),parts:P.slice(1).map((b,i)=>{const a=P[i],d=b.map((v,j)=>v-a[j]);return[...a,...d,1/(d[0]**2+d[1]**2+d[2]**2),r(i),r(i+1)-r(i)]})}};
// how far the arm is; from afar how far the box around it is
const tube=(x,y,z,{low,high,parts})=>{const o=hypot(max(low[0]-x,x-high[0],0),max(low[1]-y,y-high[1],0),max(low[2]-z,z-high[2],0));if(o>.15)return o;let d=9;
  for(const[a,b,c,u,v,w,l,r,g]of parts){const p=x-a,q=y-b,s=z-c,h=max(0,min(1,(p*u+q*v+s*w)*l)),e=hypot(p-u*h,q-v*h,s-w*h)-r-g*h;if(e<d)d=e}return d};
// what is shade on the vinyl: the gaps between the tracks, two wedges of light, the label with its print. A gap that lies across the view is drawn wider, or it breaks
const vinyl=(x,z,spin)=>{const r=hypot(x,z),a=atan2(x,z);
  if(r<LABEL)return r<LABEL-.05&&r>.05&&!(abs(r-.27)<.055&&(((a+spin)/(PI*2/3))%1+1)%1<.68);
  if([.60,.78,.965].some(k=>abs(r-LABEL-(FAR-LABEL)*k)<.008+.011*abs(cos(a+YAW))))return true;
  const w=.12+.13*hash(floor(r*26)*1.7);return r<FAR-.06&&r>LABEL+.06&&(abs(wrap(a-1.15))<w||abs(wrap(a+2))<w)};
// yaw, nod and roll of the drum, nod above 0 bows. up: the arm lifts the needle. side: it slips along the groove. spin: the label
const spin=(o,n=3)=>Array.from({length:n},(_,s)=>({...o,spin:s*TURN})),turns=l=>l.map((o,i)=>({...o,spin:i*TURN})),m=(i,loop)=>({in:i,loop});
export const calm=[-2,-1,0,1,2].flatMap(t=>spin({yaw:t*.07,roll:t*.025}));
export const moods={
 glad:m({nod:-.05,roll:-.05},[...spin({nod:-.13,roll:-.13}),...spin({nod:-.13,roll:.11})]),
 low:m({nod:.12,roll:.04},turns([{nod:.32,roll:.10},{nod:.35,roll:.12},{nod:.32,roll:.14}])),
 think:m({roll:.07,yaw:-.08},spin({roll:.17,yaw:-.20,nod:.02})),
 surprise:m({up:.12,nod:-.06},[{up:.42,nod:-.20},{up:.35,nod:-.17}]),
 worry:m({nod:.06,yaw:-.06},turns([{nod:.15,yaw:-.16,roll:-.08},{nod:.14,yaw:-.12,roll:-.05}])),
 angry:m({nod:.10},turns([{nod:.24,roll:-.07,yaw:-.06},{nod:.28},{nod:.24,roll:.07,yaw:.06}])),
 alarm:m({side:-.04},turns([-2,-1,0,1,2].map(y=>({yaw:y*.13,roll:y*.06,nod:-.05,side:y*.05}))))};
export const solid=({el,cap,box,cylX,cylY,rot,add})=>{
 const cylZ=(x,y,z,r,h,e)=>cylX(z,x,y,r,h,e);
 return{yaw:YAW,pit:.46,K:32,CX:50,CY:51,waves:[{half:25,amp:11,seed:3,on:'glass'}],
  glint:(p,st)=>vinyl(p[0]-REC[0],p[2]-REC[2],st?.spin||0),
  mid:()=>[-.3,.3].map(u=>[TIP[0]+u*cos(YAW),TIP[1],TIP[2]+u*sin(YAW)]),
  w3:([x,y,z])=>{const i=round(((x-TIP[0])*cos(YAW)+(z-TIP[2])*sin(YAW))*32),e=max(0,1-abs(i)/26);return abs((-(x-TIP[0])*sin(YAW)+(z-TIP[2])*cos(YAW))*16)<=11*pow(e,.7)*abs(sin((i+3)*.9+1.3)*sin((i+3)*.31+.4))*1.3+.6},
  // Each part is worked out only near it. From afar a smaller distance will do, if it is above .33: below that it would change the shadows
  f(x,y,z,st){const s={d:9,m:0},a=arm(st),below=y+1.15,foot=hypot(x-FOOT[0],z-FOOT[2])-.6,[u,v,w]=into(x-a.at[0],y-a.at[1],z-a.at[2],a.s),drum=hypot(u,v+.45,w)-1.32;
   // the box: a top with a moulding. It is turned less than the rest, so that both its sides end inside the picture
   if(below>.35)add(s,below,15);else{const[p,b]=rot(x,z,BOX),o=b-.08;add(s,box(p,y+1.53,o,1.41,.07,1.30,.03),15);add(s,box(p,y+1.66,o,1.33,.07,1.22,.02),7);add(s,box(p,y+1.76,o,1.38,.05,1.27,.02),1);add(s,box(p,y+2.7,o,1.30,.95,1.19,.03),13);
   // the plate, the record and its pin
   const u0=x-REC[0],w0=z-REC[2];add(s,cylY(u0,y+1.36,w0,1.22,.10,.02),4);add(s,cylY(u0,y-REC[1],w0,FAR,.032,.02),2);add(s,cylY(u0,y+1.13,w0,.04,.07,.02),4)}
   // the arm, its foot and its clamp with a screw
   add(s,tube(x,y,z,a),12);if(foot>.35)add(s,foot,1);else{const ring=(h,r,t,m)=>add(s,cylY(x-FOOT[0],y-h,z-FOOT[2],r,t,.02),m);
   ring(-1.40,.44,.06,1);ring(-1.28,.36,.06,7);ring(-.52,.30,.10,1);ring(-.52,.32,.03,7);ring(.12,.28,.05,1);
   add(s,cylX(x-FOOT[0]-.38,y+.52,z-FOOT[2],.07,.12,.02),4);add(s,cylX(x-FOOT[0]-.50,y+.52,z-FOOT[2],.13,.035,.01),1)}
   // the drum: a milled rim with three screws, a cover with keyholes
   if(drum>.35){add(s,drum,1);return s}
   const r=hypot(u,v),q=atan2(u,v);
   add(s,cylZ(u,v,w+.02,.74,.17,.05),1);add(s,max(cylZ(u,v,w+.07,.785,.085,.02),r-.75-.02*cos(q*40)),4);
   add(s,max(abs(r-.60)-.022,abs(w-.16)-.03),7);for(const k of[.55,2.65,4.75])add(s,hypot(u-.67*sin(k),v-.67*cos(k),w-.16)-.042,7);
   {const dome=max(el(u,v,w-.10,.58,.58,.16),-(w-.05)),k=(((q/(PI/3))%1+1.5)%1-.5)*(PI/3),e=abs(sin(k)*r),o=cos(k)*r;add(s,dome,15);add(s,max(dome-.012,min(hypot(e,o-.41)-.088,max(e-.038,abs(o-.28)-.13))),10)}
   add(s,hypot(u,v,w-.26)-.06,7);add(s,cylZ(u,v,w+.28,.34,.14,.03),7);add(s,cylZ(u,v,w+.20,.46,.04,.02),1);
   // at its chin a chuck with a thumbscrew, and the needle: it is the lamp
   add(s,box(u,v+.79,w-.10,.15,.09,.10,.02),7);add(s,cap(u,v,w,[0,-.82,.11],[0,-1.02,.115],.085,.07),4);add(s,cylX(u-.15,v+.95,w-.11,.085,.05,.02),1);add(s,cap(u,v,w,[0,-1.02,.115],NEEDLE,.034,.02),8);
   return s}}};
