// The figures of the stories, as solids: lid the machine, cap and ticket the officer, harp the lady, hat the commander
// Materials as in robots.mjs, and 10 always night, 12 heavy round steel, 13 heavy flat steel, 14 paper (the wave on it is dark), 15 pale skin with a turned side
const {hypot,abs,max,min,sin,cos,atan2,PI,round,pow,floor}=Math;
export const STORY=({sm,el,cap,box,cylX,cylY,rot,add,hose,suit})=>{
const S=()=>({d:9,m:0}),cylZ=(x,y,z,r,h,e)=>cylX(z,x,y,r,h,e),c01=v=>max(0,min(1,v));
const J=(x,y,z,s,[a,b,c]=[0,0,0])=>{if(!s||!(s.yaw||s.nod||s.roll))return[x,y,z];x-=a;y-=b;z-=c;const p=s.yaw||0,q=s.nod||0,r=s.roll||0,X=x*cos(p)-z*sin(p),Z=x*sin(p)+z*cos(p),Y=y*cos(q)+Z*sin(q),W=-y*sin(q)+Z*cos(q);return[X*cos(r)+Y*sin(r)+a,-X*sin(r)+Y*cos(r)+b,W+c]};
const F=([x,y,z],s,[a,b,c]=[0,0,0])=>{const p=s?.yaw||0,q=s?.nod||0,r=s?.roll||0;x-=a;y-=b;z-=c;[x,y]=[x*cos(r)-y*sin(r),x*sin(r)+y*cos(r)];const Y=y*cos(q)-z*sin(q),Z=y*sin(q)+z*cos(q);return[x*cos(p)+Z*sin(p)+a,Y+b,-x*sin(p)+Z*cos(p)+c]};
// column of the wave in the views from all sides: how far it reaches at i, in pixels
const col=(i,n,a,s)=>{i=round(i);const e=max(0,1-abs(i)/(n+1));return a*pow(e,.7)*abs(sin((i+s)*.9+1.3)*sin((i+s)*.31+.4))*1.3+.6};
// a uniform: dark coat, stand collar, shoulder pieces with fringe, two rows of buttons
function coat(s,x,y,z,o={}){const X=abs(x);
  let t=cap(X,y,z,[.15,-1.66,-.10],[1.06,-1.92,-.10],.34,.36);t=sm(t,el(x,y+2.85,z+.02,1.18,1.30,.70),.3);add(s,t,3);
  const r=hypot(x,z*1.05),cr=.46+.10*(-y-1.0);add(s,max(abs(r-cr)-.05,abs(y+1.24)-.24),3);add(s,max(abs(r-cr)-.065,abs(y+1.02)-.035),1);add(s,cylY(x,y+1.20,z,.42,.10,.03),10);
  if(o.old){add(s,max(t-.04,abs((x-.02)*.62+(y+2.10)*.78)-.085,-z),1);add(s,max(t-.03,abs(abs((x-.02)*.62+(y+2.10)*.78)-.115)-.025,-z),7)}
  else{add(s,max(t-.03,abs(x-.10)-.022,-z),7);for(let k=0;k<4;k++)add(s,max(t-.05,hypot(x+.04,y+1.62+k*.20)-.050,-z),1);
    // pocket with a pen
    add(s,max(t-.03,abs(x-.56)-.20,abs(y+1.94)-.028,-z),7);add(s,max(t-.06,abs(x-.62)-.025,abs(y+1.86)-.10,-z),1);}
  if(!o.old){const[a,b]=rot(X-.94,y+1.545,.26);add(s,box(a,b,z+.08,.34,.045,.17,.03),4);add(s,box(a-.16,b-.02,z+.08,.05,.05,.17,.01),1)}else{const[a,b]=rot(X-1.02,y+1.55,.26);add(s,box(a,b,z+.08,.36,.055,.25,.04),1);const f=((z+.08)*9%1+1)%1;add(s,max(box(a-.33,b+.17,z+.08,.075,.17,.27,.03)),f<.35?7:1)}
  if(o.medal){for(const k of[0,1,2])add(s,max(t-.05,abs(x-.52-k*.15)-.055,abs(y+1.86)-.06,-z),k%2?4:1);add(s,max(t-.06,hypot(x-.66,y+2.06)-.075,-z),1)}
  return t}
// a level body of slabs for the machines, dark between them
function base(s,x,y,z){const r=hypot(x,z),a=atan2(x,z);add(s,cylY(x,y+1.42,z,.62,.12,.03),7);add(s,cylY(x,y+1.62,z,1.06,.11,.04),15);add(s,cylY(x,y+1.86,z,.84,.16,.02),10);
  add(s,max(abs(r-.86)-.05,abs(((a/.26)%1+1.5)%1-.5)*.26*r-.045,abs(y+1.86)-.16)*.8,4);add(s,cylY(x,y+2.20,z,1.36,.20,.05),15);add(s,max(abs(r-1.36)-.015,abs(y+2.20)-.018),7);add(s,max(abs(r-1.36)-.02,abs(x-.35)-.20,abs(y+2.12)-.03,-z),7)}
// where the slot of the ticket machine is, seen from the turned body: how far it has moved
const slot=st=>{if(!st)return[0,0,0];const s={nod:st.nod,roll:st.roll},p=F([0,.10,.70],s,[0,-.6,0]);return[p[0],p[1]-.10,p[2]-.70]};
const FOOT=[.40,-1.36,0];
const NAPE=[0,-.95,0];
// a gown: a slim neck that sweeps out into one skin, with a crease in front
function gown(s,x,y,z,h=-.55,k=.24,e=2.3){const q=max(0,h-y),r=hypot(x,z*1.15),R=.17+k*pow(q,e),a=atan2(x,z);let d=(r-min(R,1.9)-.03*cos(a*2))*.55;d=max(d,y-h);add(s,d,15);
  // slits where the skin parts
  for(const k of[.35,.62,.89])add(s,max(d-.012,abs(a-k)-.035,y+1.35+.25*k,-(y+2.6)),10);return d}
return{
// a lid on a hose, the voice lives in the dark gap below it
lid:{yaw:.40,pit:.02,K:32,CX:52,CY:56,waves:[{half:21,amp:8,on:'glass',seed:4}],
 mid:st=>{const g=(st?.gap||0)/2,up=st?.up||0,q=u=>{const v=.20+g,p=F([u*cos(.16)+v*sin(.16),-u*sin(.16)+v*cos(.16),0],st);return[p[0],p[1]+up,p[2]]};return[q(-.3),q(.3)]},
 w3:p=>{const u=p[0]*cos(.16)-p[1]*sin(.16),v=p[0]*sin(.16)+p[1]*cos(.16);return abs((v-.20)*32)<=col(((atan2(u,p[2])*1.6/PI+4.5)%1-.5)*44,22,9,4)},
 f(x,y,z,st){const s=S();base(s,x,y,z);add(s,cylY(x,y+1.26,z,.42,.06,.02),1);const up=st?.up||0,g=st?.gap||0;
  add(s,hose(x,y,z,[[0,-1.3,0],[.03,-.7+up/2,-.04],[.02,-.2+up,0]],.24,6),7);
  const[lx,ly,lz]=J(x,y-up,z,st);z=lz;const[u,v1]=rot(lx,ly,.16),v=v1-g,r=hypot(u,z),a=atan2(u,z)+(st?.spin||0);
  const top=el(u,v-.46,z,1.42,.52,1.42),d=max(top,-(v-.46));add(s,d,15);add(s,max(abs(r-1.38)-.05,abs(v-.45)-.05),1);
  // rings of joints and spokes on the dish, a hatch
  for(const q of[.55,1.0])add(s,max(d-.012,abs(r-q)-.016),4);add(s,max(d-.012,abs(((a/(PI/6))%1+1.5)%1-.5)*(PI/6)*r-.014,-(r-.55)),4);
  add(s,cylY(u,v-1.0,z,.26,.05,.02),1);add(s,cap(u,v,z,[-.3,.85,-.2],[-.3,1.55,-.2],.02),7);add(s,cap(u,v,z,[-.12,.85,-.3],[-.12,1.28,-.3],.02),7);
  add(s,cylY(u,v1-.20-g/2,z,.70,.25+g/2,.03),2);add(s,cylY(u,v1+.09,z,.86,.055,.02),1);add(s,cylY(u,v1+.19,z,.62,.06,.02),4);
  return s}},
// a uniform with nobody in it
cap:{yaw:.42,pit:.07,K:33,CX:48,CY:56,waves:[{half:15,amp:13,on:'air',seed:5}],
 mid:st=>{const y=-.46+(st?.lift||0)*.52-(st?.nod||0)*.22;return[[-.40,y,.1],[.20,y,.1]]},plane:0,w3:p=>hypot(p[0]/.60,(p[1]+.42)/.50)<1&&abs((p[1]+.42)*33)<=col(p[0]*33,17,13,5),
 f(x,y,z,st){const s=S();coat(s,x,y,z);const up=st?.lift||0,x0=x,y0=y,z0=z;[x,y,z]=J(x,y-up,z,st,[0,.38,0]);
  const[v,w]=rot(y-.38,z,.10),r=hypot(x,w*1.02);
  // band, wide crown, piping
  add(s,cylY(x,v-.02,w,.74,.17,.02),7);add(s,max(abs(r-.75)-.02,abs(v-.17)-.03),1);add(s,max(abs(r-.75)-.02,abs(v+.13)-.03),1);
  const c=max(el(x,v-.40,w+.02,1.14,.30,1.10),0-9);let k=sm(c,max(r-.74-.7*(v-.18),abs(v-.30)-.14),.1);add(s,k,15);add(s,max(abs(r-1.10)-.05,abs(v-.40)-.028),7);
  // peak
  {const q=v+.13+.50*(w-.62)+.10*x*x;add(s,max(abs(q)-.03,r-1.16,-(w-.30))*.8,7);add(s,max(abs(q)-.05,abs(r-1.15)-.03,-(w-.30))*.8,1)}
  // badge: an open ring with a line through it, cord
  add(s,max((abs(x)*1.25+abs(v-.06))*.6-.125,abs(w-.82)-.08),1);add(s,max(abs(x)*1.0-.055,abs(v-.27)-.045,abs(w-.88)-.10),1);
  // two struts hold it from behind
  for(const q of[-1,1]){const e=F([q*.70,.30,-.20],st,[0,.38,0]);e[1]+=up;add(s,cap(x0,y0,z0,[q*.44,-1.15,-.20],e,.032),7)}
  return s}},
// it prints your number. The voice stands on the strip
ticket:{yaw:.46,pit:.04,K:32,CX:44,CY:54,waves:[{half:30,amp:10,on:'paper',seed:6,up:1}],
 mid:st=>{const o=slot(st),q=y=>{const x=o[0]+(st?.sway||0)*(o[1]-y)*.30,a=st?.yaw||0,z=1.10+o[2];return[x*cos(a)+z*sin(a),y,-x*sin(a)+z*cos(a)]};return[q(-1.5),q(-.7)]},
 w3:p=>p[2]>.9&&abs(p[0]*32)<=col((p[1]+1.10)*32,30,10,6),
 f(x,y,z,st){const s=S(),x0=x,y0=y,z0=z;coat(s,x,y,z);[x,y,z]=J(x,y,z,st,[0,-.6,0]);const X=abs(x);
  // heavy housing with a sloped front
  let b=box(x,y-.24,z+.06,.86,.70,.62,.08);b=max(b,(y-.24)*.62+z*.78-.62);add(s,b,13);
  add(s,max(b-.015,abs(X-.70)-.02),7);add(s,box(x,y-.94,z+.10,.90,.07,.60,.03),1);
  // slot with its lips, a bar to tear it off
  add(s,box(x,y-.10,z-.62,.62,.13,.10,.03),1);add(s,box(x,y-.10,z-.70,.54,.06,.06,.01),10);
  // a dial of numbers in the slope, two studs
  {const q=(y-.55)*.62+(z-.55)*.78,t=(y-.55)*.78-(z-.55)*.62;add(s,box(x,t,q,.56,.17,.03,.01),1);for(const k of[-1.5,-.5,.5,1.5])add(s,box(x-k*.26,t,q-.03,.10,.125,.02,.01),10)}
  // open ring on the crown, the line goes up
  add(s,cylY(x,y-1.05,z+.10,.20,.07,.03),4);add(s,max(abs(hypot(x,y-1.30)-.19)-.05,abs(z+.10)-.06),1);
  add(s,cylX(X-.92,y-.30,z+.05,.20,.08,.03),4);
  // the strip
  {const o=slot(st),a=st?.yaw||0,x1=x0*cos(a)-z0*sin(a);z=x0*sin(a)+z0*cos(a)-o[2];y=y0-o[1];x=x1-o[0]-(st?.sway||0)*max(0,-y)*.30}const Q=abs(x);
  const p=[[.10,.62],[.08,.96],[-.06,1.10],[-.30,1.14],[-2.6,1.08]];let d=9;for(let i=0;i<4;i++)d=min(d,cap(0,y,z,[0,...p[i]],[0,...p[i+1]],.02));add(s,max(d,Q-.44)*.9,14);
  return s}},
// a harp. The voice stands in the strings
harp:{yaw:.26,pit:.02,K:32,CX:47,CY:54,waves:[{half:18,amp:20,seed:9,on:'strings'}],
 mid:st=>[F([-.30,.35,0],st,FOOT),F([.36,.17,0],st,FOOT)],plane:0,w3:p=>{const o=.262-.27*(p[0]-.03);return p[0]>-.56&&p[0]<.62&&p[1]>.98-1.695*(p[0]+.86)+.22&&p[1]<.86&&abs((p[1]-o)*32)<=col((p[0]-.03)*32,18,21,9)},
 f(x,y,z,st){const s=S();gown(s,x-.36,y,z+.05,-1.40,.95,1.2);[x,y,z]=J(x,y,z,st,FOOT);
  const k=(P,R,m,Z=.0)=>{let d=9;for(let i=0;i+1<P.length;i++)d=min(d,cap(x,y,z,[P[i][0],P[i][1],Z],[P[i+1][0],P[i+1][1],Z],R[i],R[i+1]));add(s,max(d,abs(z)-.16),m);return d};
  // sound body, one skin that swells to its foot
  k([[-.86,.98],[-.70,.55],[-.38,-.05],[.0,-.68],[.32,-1.30]],[.09,.13,.18,.24,.27],15);
  // neck in one sweep, crest
  k([[-.86,.98],[-.62,1.06],[-.34,.98],[-.05,.84],[.22,.86],[.50,1.08],[.78,1.36]],[.09,.10,.095,.09,.095,.11,.10],15);
  k([[.78,1.36],[.92,1.50],[1.02,1.44]],[.10,.09,.035],1);
  // column
  add(s,cap(x,y,z,[.80,1.32,0],[.50,-1.36,0],.075,.085),15);add(s,cap(x,y,z,[.80,1.32,.07],[.50,-1.36,.07],.018),4);
  add(s,cap(x,y,z,[-.62,1.05,.12],[-.05,.84,.12],.02),7);
  // strings, pegs
  for(let i=0;i<12;i++){const u=-.60+i*.105,t=(u+.86)/1.18,a=.98-2.0*t*.9,b=u<-.05?1.04-.33*c01((u+.62)/.57):.84+.02+(u>.22?.8*(u-.22):0);add(s,cap(x,y,z,[u,a,0],[u,b,0],.010),10);add(s,hypot(x-u,y-b-.02,z-.12)-.03,7)}
  // foot and gown
  add(s,cylY(x-.40,y+1.38,z,.30,.06,.03),1);
  return s}},
// an old general, a head of stone under a cocked hat. The voice is his moustache
hat:{yaw:.36,pit:.0,K:32,CX:49,CY:55,waves:[{half:17,amp:9,seed:5}],
 mid:st=>[F([-.3,-.30,.60],st,NAPE),F([.3,-.30,.60],st,NAPE)],w3:p=>p[2]>.40&&abs((p[1]+.30)*32)<=col(p[0]*32,17,10,5),
 f(x,y,z,st){const s=S();coat(s,x,y,z,{old:1,medal:1});[x,y,z]=J(x,y,z,st,NAPE);const X=abs(x);
  // head: one block, one cut
  const b=box(x,y+.22,z,.60,.66,.56,.07);const cut=max(abs(y+.30)-.32,-(z-.36));add(s,max(b,-cut),13);add(s,max(b+.05,abs(y+.30)-.32),2);add(s,max(b-.02,abs(abs(y+.30)-.35)-.028,-(z-.30)),1);
  for(const k of[-.74])add(s,max(b-.012,abs(y-k)-.016),7);
  // the hat: a slab from side to side, its corners hang down
  y-=st?.hat||0;
  const H=y-.42+.30*pow(X/1.3,2.2),e=max(hypot(x/1.42,(y-.30)/1.02)-1,0-9)*.95,c=max(e,-H,abs(z)-.34*(1-.30*X)+.18*max(0,y-.4))*.85;add(s,c,3);
  add(s,max(abs(e+.03)-.035,-H,abs(z)-.36*(1-.30*X)+.18*max(0,y-.4))*.8,1);add(s,max(c-.02,abs(H-.03)-.03),7);
  // cockade: loop and button
  add(s,max(c-.05,abs(x-.05)-.045,abs(y-.72)-.24,-z),1);add(s,cylZ(x-.05,y-.98,z-.24,.21,.08,.02),1);for(let k=0;k<6;k++)add(s,max(cap(x-.05,y-.98,z,[.10*cos(k*PI/3),.10*sin(k*PI/3),.33],[.2*cos(k*PI/3),.2*sin(k*PI/3),.33],.014)),7);
  // feathers along the crest
  add(s,max(hypot(x,(y-.32))-1.13+.05*sin(atan2(x,y-.3)*26+(st?.wind||0)),-(hypot(x,y-.32)-.95),abs(z)-.13,X-.62)*.7,1);
  return s}},
}};
