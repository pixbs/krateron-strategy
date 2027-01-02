// A surveyor: a bent glass on a ruled bar, on the head of a tripod. The voice stands in the bubble, and that runs to where the glass is highest.
// After photos of old levelling instruments: end plates on forked feet with two screws each, a circle with its degrees, a plumb line. Materials as in ../story.mjs, 16 is always lit, 17 is glass with spirit in it
const {hypot,abs,max,min,sin,cos,atan2,PI,round}=Math;
export const solid=({sm,cap,box,cylX,cylY,add})=>{
const c01=v=>max(0,min(1,v)),K=30;
// the glass is a piece of a large circle: how large, where its top is, how thick
const ROUND=2.9,TOP=.84,THICK=.43,BALL=-.98;
const bubble=st=>max(-.24,min(.24,(st?.roll||0)*ROUND));
// a part that is farther away than its shadow reaches is only the box it stands in
const far=(s,d)=>d>.3&&(add(s,d,0),true);
// into all that turns on the ball, and out of it again
const into=(x,y,z,s)=>{y-=BALL+(s?.up||0);const p=s?.yaw||0,q=s?.nod||0,r=s?.roll||0,X=x*cos(p)-z*sin(p),Z=x*sin(p)+z*cos(p),Y=y*cos(q)+Z*sin(q),W=-y*sin(q)+Z*cos(q);return[X*cos(r)+Y*sin(r),-X*sin(r)+Y*cos(r)+BALL,W]};
const out=([x,y,z],s)=>{const p=s?.yaw||0,q=s?.nod||0,r=s?.roll||0;y-=BALL;[x,y]=[x*cos(r)-y*sin(r),x*sin(r)+y*cos(r)];const Y=y*cos(q)-z*sin(q),Z=y*sin(q)+z*cos(q);return[x*cos(p)+Z*sin(p),Y+BALL+(s?.up||0),-x*sin(p)+Z*cos(p)]};
const knob=(s,x,y,z,r,h)=>{if(far(s,hypot(x,y-h,z)-r*1.1-h*2))return;add(s,max(hypot(x,z)-r-.012*cos(atan2(x,z)*22),abs(y)-h)*.8,1);add(s,cylY(x,y-h-.02,z,r*.72,.02,.01),4);add(s,cylY(x,y-h-.05,z,r*.28,.04,.01),7)};
function glass(s,x,y,z,st){if(far(s,box(x,y-.70,z,1.50,1.02,.58,0)))return;const X=abs(x),u=atan2(x,y-TOP+ROUND)*ROUND,v=hypot(x,y-TOP+ROUND)-ROUND,q=hypot(v,z)-THICK,U=abs(u);
  add(s,max(q,U-1.18)*.9,17);for(const k of[1.0,1.10])add(s,max(q-.008,abs(U-k)-.018)*.9,7);
  // the bubble: a rim, and the dark in it
  const e=hypot(max(abs(u-bubble(st))-.48,0),v-.02)-.31;add(s,max(q-.015,e-.045,-z),16);add(s,max(q-.025,e,-z),2);
  add(s,max(q-.06,abs(U-1.20)-.055,X-1.30)*.9,1);add(s,max(q-.035,abs(U-1.28)-.04,X-1.30)*.9,7);
  for(const sx of[-1,1]){const e=x-sx*1.33,h=y-TOP+.25;if(far(s,box(e,h+.03,z,.14,.90,.58,0)))continue;let d=hypot(h,z)-.53;d=sm(d,max(abs(z)-.46+.16*c01((h+.9)*2.4),abs(h+.60)-.24,.24-hypot(z,(h+.94)*.9)),.12);add(s,max(d,abs(e)-.055)*.8,15);
   add(s,box(e,h+.02,z,.075,.27,.17,.01),sx<0?16:1);for(const k of[-.13,.13])add(s,cylX(e-sx*.07,h+.02-k,z,.09,.03,.01),10);
   add(s,cap(e,h,z,[0,.5,0],[0,.62,0],.055),7);knob(s,e,h-.67,z,.13,.055)}}
function bar(s,x,y,z){if(far(s,box(x,y+.56,z,1.55,.36,.42,0)))return;add(s,box(x,y+.42,z,1.53,.17,.40,.03),1);add(s,box(x,y+.38,z,1.54,.016,.412,.004),7);
  const k=round(x/.15),long=k%5===0;add(s,max(abs(x-k*.15)-.017,abs(y+.50-(long?0:-.022))-(long?.062:.038),abs(z-.40)-.012,abs(x)-1.42),7);
  add(s,box(x,y+.66,z,.86,.08,.24,.02),7);add(s,cylY(x,y+.80,z,.20,.10,.02),4)}
function tripod(s,x,y,z,st){if(far(s,box(x,y+2.1,z,2.1,1.1,2.1,0)))return;const r=hypot(x,z),a=atan2(x,z);
  add(s,cylY(x,y+1.10,z,.84,.07,.02),4);add(s,max(abs(r-.84)-.012,abs(y+1.10)-.05,.04-abs(((a/.14)%1+1)%1-.5)*.14*r),7);
  add(s,cylY(x,y+1.28,z,.34,.14,.02),7);for(const a of[.55,2.6,4.7])knob(s,x-.60*sin(a),y+1.29,z-.60*cos(a),.19,.065);
  add(s,cylY(x,y+1.50,z,1.04,.10,.03),1);add(s,cylY(x,y+1.64,z,.84,.06,.02),7);
  for(const a of[.90,-1.20,-3.12]){const at=(r,h,k)=>[sin(a)*r+cos(a)*k,h,cos(a)*r-sin(a)*k];if(far(s,cap(x,y,z,at(.70,-1.64,0),at(1.95,-3.2,0),.36)))continue;
   for(const k of[-1,1])add(s,cap(x,y,z,at(.70,-1.64,k*.19),at(1.95,-3.2,k*.13),.11),15);
   add(s,cap(x,y,z,at(.74,-1.7,0),at(1.9,-3.2,0),.07),7);add(s,cap(x,y,z,at(1.02,-2.06,-.27),at(1.02,-2.06,.27),.075),4)}
  // the plumb line hangs, however he leans
  const w=(st?.roll||0)*.5,q=hypot(x-w,z-.25),h=y+1.96;add(s,cap(x,y,z,[0,-1.6,.25],[w,-1.84,.25],.016),7);
  add(s,max(q-.15,abs(h)-.08)*.9,1);add(s,max(q-.13*(1-c01(-(h+.09)/.34)),-h-.43,h+.06)*.7,4)}
return{yaw:.42,pit:.07,K,CX:51,CY:56,waves:[{half:22,amp:8,seed:0,on:'glass'}],
 // level, however the glass is tilted, as long as the bubble has room to run
 mid:st=>[-.1,.1].map(d=>{const a=bubble(st)/ROUND+d;return out([ROUND*sin(a),TOP+ROUND*(cos(a)-1),THICK],st)}),
 w3:p=>{const i=round(p[0]*K);return abs((p[1]-TOP)*K)<=8*max(0,1-abs(i)/23)**.7*abs(sin(i*.9+1.3)*sin(i*.31+.4))*1.3+.6},
 f(x,y,z,st){const s={d:9,m:0},up=st?.up||0;tripod(s,x,y,z,st);
  add(s,hypot(x,y-BALL,z)-.24,12);add(s,cylY(x,y-BALL-up/2,z,.13,.30+up/2,.02),7);
  [x,y,z]=into(x,y,z,st);glass(s,x,y,z,st);bar(s,x,y,z);return s}}};
const five=(k,o)=>[-2,-1,0,1,2].map(y=>({yaw:y*k,...o})),m=(i,loop)=>({in:i,loop});
export const calm=[...five(.06),...five(.06,{roll:.04})];
export const moods={
 glad:m({nod:-.05,up:.04},[-.10,-.05,0,.05,.10].map(roll=>({nod:-.10,roll,up:.08}))),
 low:m({nod:.10,up:-.05},[{nod:.19,up:-.10,roll:-.05},{nod:.20,up:-.11,roll:-.065},{nod:.21,up:-.11,roll:-.08}]),
 think:m({roll:.06,yaw:-.06},[{roll:.13,yaw:-.15,nod:-.03},{roll:.10,yaw:-.13,nod:-.03},{roll:.07,yaw:-.11,nod:-.03}]),
 surprise:m({up:.14,nod:-.07},[{up:.27,nod:-.15},{up:.20,nod:-.13}]),
 worry:m({nod:.05,up:-.05,yaw:-.06},[{nod:.09,up:-.09,yaw:-.13,roll:.045},{nod:.09,up:-.08,yaw:-.11,roll:-.01}]),
 angry:m({nod:.06,roll:-.06},[{nod:.13,roll:-.12,up:-.04,yaw:-.04},{nod:.15,roll:-.14,up:-.05},{nod:.13,roll:-.12,up:-.04,yaw:.04}]),
 alarm:m({},[-2,-1,0,1,2].map(y=>({yaw:y*.09,roll:-y*.035,nod:-.03})))};
