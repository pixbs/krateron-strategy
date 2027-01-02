// The smith: the bellows of a forge on shoulders of heavy plate. It breathes, and the voice stands in its folds.
// After photos and old drawings: two boards that open from the nozzle, leather in folds between them, iron bands, a batten on the upper board that ends in its lever. Materials as in ../story.mjs, 5 a pale edge that falls to shade and not to the tone of the sky
const {hypot,abs,max,min,sin,cos,atan2,PI,sqrt}=Math;
export const solid=({sm,el,cap,cylX,cylY,box,rot,add})=>{
const NECK=-.95,SIDE=-.42,LEAN=.20,FACE=.30,HINGE=.70,BACK=-.92,OPEN=.46;let now;
// into the head, which turns, nods and leans on its neck, and out of it again
const J=(x,y,z,s)=>{if(!s||!(s.yaw||s.nod||s.roll))return[x,y,z];y-=NECK;const p=s.yaw||0,q=s.nod||0,r=s.roll||0,X=x*cos(p)-z*sin(p),Z=x*sin(p)+z*cos(p),Y=y*cos(q)+Z*sin(q),W=-y*sin(q)+Z*cos(q);return[X*cos(r)+Y*sin(r),-X*sin(r)+Y*cos(r)+NECK,W]};
const F=([x,y,z],s)=>{const p=s?.yaw||0,q=s?.nod||0,r=s?.roll||0;y-=NECK;[x,y]=[x*cos(r)-y*sin(r),x*sin(r)+y*cos(r)];const Y=y*cos(q)-z*sin(q),Z=y*sin(q)+z*cos(q);return[x*cos(p)+Z*sin(p),Y+NECK,-x*sin(p)+Z*cos(p)]};
// from the head along the boards, up, and across them, and back again. The lower board stays where it is while they open by o
const high=o=>.16+.82*(sin(o)-sin(OPEN));
const O=(x,y,z,o)=>{x-=.10;z-=.20;const t=LEAN+o-OPEN,a=x*cos(SIDE)-z*sin(SIDE),c=x*sin(SIDE)+z*cos(SIDE),b=y-high(o),v=a*sin(t)+b*cos(t);return[a*cos(t)-b*sin(t),v*cos(FACE)+c*sin(FACE),-v*sin(FACE)+c*cos(FACE)]};
const Q=(u,V,W,o)=>{const t=LEAN+o-OPEN,v=V*cos(FACE)-W*sin(FACE),c=V*sin(FACE)+W*cos(FACE),a=u*cos(t)+v*sin(t),b=-u*sin(t)+v*cos(t);return[a*cos(SIDE)+c*sin(SIDE)+.10,b+high(o),-a*sin(SIDE)+c*cos(SIDE)+.20]};
const saw=(v,n)=>((v/n)%1+1)%1;
// how far it is to the next of n marks around the middle, r away from it
const mark=(a,n,r)=>abs(saw(a*n/(2*PI)+.5,1)-.5)*(2*PI/n)*r;
// plate armour, too much of it: a gorget of rings, on each shoulder three caps that lie over each other
function body(s,x,y,z){const X=abs(x),r=hypot(x,z*1.05),a=atan2(x,z);
  const t=sm(cap(X,y,z,[.15,-1.84,-.10],[1.0,-2.10,-.10],.32,.34),el(x,y+2.74,z+.02,1.10,1.25,.74)+.05*min(1,X*3),.3);add(s,t,13);add(s,max(t-.02,abs(x-.02)-.014,-z),7);
  for(const[h,R]of[[-1.20,.50],[-1.38,.60],[-1.57,.72]]){add(s,max(r-R-.30*(h-y),abs(y-h)-.085)*.85,13);add(s,max(abs(r-R+.01)-.035,abs(y-h-.07)-.022)*.85,1);add(s,hypot(mark(a,14,R),y-h+.015,r-R-.02)-.030,a>.45?7:1)}
  const[p,q]=rot(X-.96,y+1.74,.30),w=z+.08;
  for(const k of[2,1,0]){const u=p-.05*k,v=q+.17*k,A=.44+.07*k,C=.50+.06*k,e=el(u,v,w,A,.30+.02*k,C),f=atan2(u/A,w/C);add(s,max(e,-v)*.85,1);add(s,max(e-.03,abs(v+.005)-.026)*.85,7);add(s,max(hypot(mark(f,12,A),v-.085,e)*.9-.030,-.72*A-u),7)}}
// how wide the boards are at u, from the nozzle to the round end
const wide=u=>{const t=(HINGE-max(BACK-.04,u))/(HINGE-BACK);return .17+.50*sin(min(1,t*1.02)*PI*.56)*sqrt(max(0,1-max(0,(t-.72)/.30)**2))};
return{yaw:.34,pit:.16,K:33,CX:45,CY:58,waves:[{half:26,amp:13,seed:4,on:'glass'}],
 mid:st=>{const o=st?.open??OPEN;return[F(Q(-.62,0,.55,o),st),F(Q(.06,0,.45,o),st)]},
 w3:p=>{const i=(O(...p,OPEN)[0]+.28)*33;return abs(i)<27&&O(...p,OPEN)[2]>0&&abs(O(...p,OPEN)[1]*33)<=13*(1-abs(i)/27)**.7*abs(sin((Math.round(i)+4)*.9+1.3))*1.3+.6},
 glint:p=>{const o=now?.open??OPEN,[u,v]=O(...J(...p,now),o);return saw(atan2(v,HINGE+.12-u)/o+1,.5)<.34},
 f(x,y,z,st){now=st;const s={d:9,m:0};body(s,x,y,z);[x,y,z]=J(x,y,z,st);
  const o=st?.open??OPEN,[u,v,w]=O(x,y,z,o),W=abs(w),R=wide(u),L=HINGE+.12-u,t=atan2(v,L)/o;
  // leather in folds, deepest between the boards
  {const k=abs(saw(t+1,.5)-.5)*2;add(s,max(W-R+.03+.10*(1-k),abs(t)-1,-(u-BACK)+.02+.10*(1-k),u-HINGE+.05)*.55,2)}
  // the boards with their iron edge, nails in it, a lever at each
  for(const k of[-1,1]){const a=L*cos(o)+v*k*sin(o),b=-L*sin(o)+v*k*cos(o),U=HINGE+.12-a,wd=wide(U)+.06,d=max(abs(b)-.055,W-wd,U-HINGE,BACK-.04-U)*.8;add(s,d,k>0?15:13);
   add(s,max(abs(b)-.075,max(W-wd,BACK-.04-U)-.02,-max(W-wd+.07,BACK+.04-U),U-HINGE)*.8,7);
   add(s,max(hypot(saw(U,.17)*.17-.085,b,W-wd-.02)-.032,BACK+.16-U,U-HINGE+.10)*.8,1);
   add(s,cap(U,b,w,[BACK,0,0],[BACK-.36,-.03,0],.065,.05)*.9,7);add(s,hypot(U-BACK+.38,b+.03,w)-.085,5);
   if(k>0){ // the joints of the wood, the batten that ends in the lever, two iron straps over it
    add(s,max(d-.012,abs(W-.24)-.011),4);add(s,box(U-BACK-.44,b-.085,w,.52,.05,.075,.02)*.9,13);
    for(const q of[-.66,-.16]){const e=wide(q)-.03;add(s,box(U-q,b-.065,w,.045,.03,e,.01)*.9,7);add(s,box(U-q,b-.14,w,.045,.03,.105,.01)*.9,7);add(s,hypot(U-q,b-.10,W-e+.06)-.028,1)}}
   else{add(s,box(U+.20,b-.13,w,.24,.09,.20,.03)*.9,7)}}
  // the block in front with its bands, the nozzle
  const n=u-HINGE;add(s,box(n-.03,v,w,.14,.22,.22,.03),13);for(const k of[-.09,.14])add(s,box(n-k,v,w,.028,.25,.25,.01),1);
  {const k=max(0,min(1,(n-.16)/.40));add(s,max(hypot(v,w)-.155+.075*k,abs(n-.34)-.18)*.9,7);add(s,cylX(n-.52,v,w,.12,.03,.01),1)}
  // what carries it
  add(s,cap(x,y,z,[0,-1.15,0],[-.08,-.52,-.08],.27,.17),7);add(s,cylY(x+.04,y+.78,z+.04,.33,.05,.02),5);add(s,cylY(x,y+1.02,z,.44,.05,.02),5);
  return s}}};
const five=(k,o)=>[-2,-1,0,1,2].map(y=>({yaw:y*k,...o})),m=(i,loop)=>({in:i,loop});
export const calm=[.40,.46,.52].flatMap(open=>five(.07,{open}));
// roll above 0 lifts the nozzle
export const moods={
 glad:m({roll:.06,open:.52},[.10,.14,.18,.22,.26].map((roll,i)=>({roll,nod:-.04,yaw:-.08+i*.04,open:.50+i*.035}))),
 low:m({roll:-.08,open:.36},[{roll:-.22,nod:.08,open:.24,yaw:-.04},{roll:-.24,nod:.10,open:.27},{roll:-.22,nod:.08,open:.30,yaw:.04}]),
 think:m({nod:.06},[{nod:.16,yaw:-.14,roll:.05,open:.40},{nod:.14,yaw:-.11,roll:.07,open:.43},{nod:.16,yaw:-.08,roll:.05,open:.46}]),
 surprise:m({roll:.10,open:.58},[{roll:.24,nod:-.08,open:.74},{roll:.20,nod:-.07,open:.68}]),
 worry:m({roll:-.03,open:.40},[{roll:-.09,nod:.05,yaw:-.12,open:.32},{roll:-.07,nod:.05,yaw:-.09,open:.36}]),
 angry:m({roll:-.06,open:.50},[{roll:-.16,yaw:.10,open:.54},{roll:-.20,yaw:.16,open:.44},{roll:-.16,yaw:.22,open:.34}]),
 alarm:m({open:.54},[-2,-1,0,1,2].map((y,i)=>({yaw:y*.11,roll:.05,open:i%2?.62:.38})))};
