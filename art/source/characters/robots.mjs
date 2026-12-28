// The five characters, as solids. Materials: 1 white shell, 2 glass, 3 dark cloth, 4 grey plate, 7 black, 8 light
const {hypot,abs,max,min,sin,cos,atan2,PI,round,pow}=Math;
export const ROBOTS=({sm,el,cap,box,cylX,cylY,rot,add,hose,suit,helm})=>{
const S=()=>({d:9,m:0}),cylZ=(x,y,z,r,h,e)=>cylX(z,x,y,r,h,e);
const bolts=(s,x,y,z,R,n,r=.035)=>{const a=round(atan2(y,x)/(2*PI/n))*(2*PI/n);add(s,hypot(x-R*cos(a),y-R*sin(a),z)-r,7)};
const T=(x,y,z,s)=>{if(!s||(!s.yaw&&!s.nod&&!s.roll))return[x,y,z];const a=s.yaw||0,b=s.nod||0;y+=.9;z+=.1;const X=x*cos(a)-z*sin(a),Z=x*sin(a)+z*cos(a),Y=y*cos(b)+Z*sin(b),W=-y*sin(b)+Z*cos(b),r=s.roll||0;return[X*cos(r)+Y*sin(r),-X*sin(r)+Y*cos(r)-.9,W-.1]};
return {
// no head at all: a ring hangs over an open collar, the wave is strung across it
ring:{yaw:.36,CX:50,waves:[{at:[0,.30,0],half:25,amp:16,on:'air',seed:3}],f(x,y,z,st){const s=S(),X=abs(x);suit(s,x,y,z,{box:0,pack:0});
  add(s,cylY(x,y+1.62,z+.22,.62,.10,.05),1);add(s,cylY(x,y+1.50,z+.22,.46,.05,.02),7);
  for(let k=0;k<4;k++)add(s,cylY(x,y+1.10+k*.10,z+.18,.25,.036,.02),4);add(s,cylY(x,y+1.25,z+.18,.20,.26,.02),7);
  add(s,cylY(x,y+.99,z+.10,.22,.07,.03),1);
  for(const sx of[-1,1])add(s,cap(x,y,z,[sx*.42,-1.52,.10],[sx*.20,-1.0,.0],.035),7);
  const q0=y-.30,z0=z,ti=st?.tilt||0,q=ti?q0*cos(ti)+z*sin(ti):q0;if(ti)z=-q0*sin(ti)+z*cos(ti);const r=hypot(x,q),r0=hypot(x,q0),a=atan2(q,x)+(st?.spin||0),seg=abs(((a/(PI/6))%1+1)%1-.5);
  const op=st?.open||0;add(s,max(abs(r-.90-op)-.115,abs(z)-.13,op?seg-.5+op*2.1:-9),1);if(!op)add(s,max(abs(r-.90)-.125,abs(z)-.14,.462-seg),7);add(s,max(abs(r-.775)-.03,abs(z)-.17),4);
  {add(s,max(abs(r0-1.215)-.034,abs(z0+.02)-.05,q0-.02),7);add(s,cylX(X-1.13,q,z,.045,.13,.01),7);add(s,cylX(X-1.24,q,z,.085,.05,.02),7)}
  for(const t of[]){const u=x*cos(t)+q*sin(t),v=-x*sin(t)+q*cos(t);add(s,box(u-1.01,v,z,.10,.15,.19,.03),4);add(s,box(u-1.12,v,z,.03,.06,.09,.01),1)}
  return s}},
// a field siren: three horns on a mast
siren:{yaw:.62,pit:.02,CX:46,CY:60,K:32,waves:[{at:[0,.42,.5],half:52,amp:15,on:'any',seed:7}],f(x,y,z,st){const sw=st?.sw||0;const s=S(),X=abs(x);
  const horn=(px,py,pz,ya,pi,k)=>{let[u,w]=rot(x-px,z-pz,ya),[v,t]=rot(y-py,w,pi);u/=k;v/=k;t/=k;const r=hypot(u,v),q=max(0,min(1,(t+.55)/1.35)),Rr=.17+.66*pow(q,2.1);
    add(s,max(abs(r-Rr)*.62-.028,t-.80,-(t+.55))*k,r<Rr-.004&&k>1?2:r<Rr-.004?7:1);add(s,hypot(r-.84,t-.80)*k-.055*k,4);add(s,max(r-Rr+.02,abs(t+.10)-.05)*k*.7,k>1?2:7);
    for(const m of[.22,.46,.64])add(s,hypot(r-(.17+.66*pow((m+.55)/1.35,2.1)),t-m)*k-.022,4);
    if(k<1)add(s,(hypot(u,v,t+.02)-.13)*k,4);
    add(s,cylZ(u,v,t+.74,.30,.22,.05)*k,4);for(const m of[-.62,-.72,-.82])add(s,cylZ(u,v,t-m,.335,.022,.01)*k,7);add(s,cylZ(u,v,t+.98,.18,.05,.02)*k,1)};
  const pt=st?.pt||0,sp=st?.sp||0;horn(0,.42,.10,.10*sw,-.06+pt,1.06);horn(-.66,-1.04,-.02,-1.12-.26*sw-sp,-.05+pt*1.3,.66);horn(.26,-1.12,.24,.20-.22*sw+sp,pt*1.3,.62);
  // mast, clamps, cables
  add(s,cap(x,y,z,[0,1.35,-.35],[0,-3,-.35],.11),7);for(const h of[-.38,-1.22])add(s,cylY(x,y-h,z+.35,.22,.09,.03),4);add(s,cylY(x,y+.80,z+.35,.17,.05,.02),1);
  add(s,cap(x,y,z,[0,1.2,-.35],[0,1.85,-.35],.03,.02),7);add(s,hypot(x,y-1.88,z+.35)-.045,8);
  add(s,hose(x,y,z,[[-.02,.10,-.80],[-.30,-.35,-.75],[-.34,-1.1,-.55],[-.22,-1.9,-.30]],.06,8),7);add(s,hose(x,y,z,[[.12,-.2,-.6],[.34,-.45,-.4],[.24,-1.2,-.12],[.20,-2,.0]],.05,8),7);
  // the case it stands in
  add(s,box(x,y+2.60,z+.30,.78,.62,.52,.08),1);add(s,box(x,y+2.02,z+.30,.82,.07,.56,.03),4);add(s,box(x-.0,y+2.28,z-.22,.46,.34,.04,.02),7);
  for(const k of[-2,-1,0,1,2])add(s,box(x-k*.16,y+2.28,z-.26,.035,.26,.03,.01),4);add(s,box(X-.66,y+2.28,z-.22,.05,.05,.04,.01),8);
  add(s,box(X-.84,y+2.2,z+.30,.05,.24,.16,.03),7);return s}},
// a tower of a knight: one slit from top to chin, the wave stands upright in it
knight:{yaw:.38,pit:.05,K:33,CX:48,CY:50,waves:[{at:[-.06,.02,.88],half:31,amp:7,on:'glass',up:1,seed:4}],f(bx,by,bz,st){const s=S();const[x,y,z]=T(bx,by,bz,st),X=abs(x),Z=z+.06;
  // barrel in two parts: the upper one is set into the lower one; two flat faces meet in a ridge
  const bar=(Rr,o=0)=>max((X*.62+Z*.785)-Rr*.86-o,X-Rr-o,hypot(x,Z)-Rr*1.13-o);
  const up=.77-.10*max(0,min(1,(y-.30)/.85)),lo=.82+.02*max(0,min(1,-y));
  const hu=max(bar(up),y-1.16,-(y-.02)),low=-(y+.86+.42*max(0,Z)),hl=max(bar(lo),y-.18,low),h=min(hu,hl);
  const Rn=y>.18?up:lo,B=bar(Rn);
  const eye=max(abs(y-.24)-.055,.36-X,X-.72,-(Z-.1));
  add(s,max(h,-max(eye,-(B+.10))),9);add(s,max(bar(.74),abs(y-.24)-.09,-(Z-.05)),st?.eyes&&abs(X-.54)<.10?8:7);
  // the lid: a flat plate with a rim
  add(s,max(bar(up,.03),abs(y-1.13)-.05),1);
  // the cross plate: a bar over the eyes, the upright one is the pane
  add(s,max(B-.035,abs(abs(y-.24)-.125)-.05,X-.80,.30-X,-(Z-.05)),1);
  add(s,max(B-.05,X-.345,y-1.10,low,-(Z-.2)),1);add(s,max(B-.066,X-.265,y-1.02,low+.08,-(Z-.2)),2);
  // rim at the lower edge
  add(s,max(bar(lo,.03),abs(low+.045)-.05),1);
  // rivets, breathing holes on both sides
  for(const yy of[.98,.78,.58])add(s,hypot(X-.305,y-yy,B-.05)-.026,7);for(const yy of[-.06,-.28,-.50,-.72,-.92])add(s,hypot(X-.305,y-yy,B-.05)-.026,7);
  for(const xx of[.44,.58,.72])add(s,hypot(X-xx,y-.365,B-.035)-.024,7);
  for(let i=0;i<3;i++)for(let j=0;j<4;j++)add(s,max(hypot(X-.45-i*.125,y+.16+j*.15+(i%2)*.075)-.036,abs(B)-.03,-(Z-.05)),7);
  // what is not from the middle ages: a receiver at the ear, its mast, a cable, a lamp in the lid
  add(s,cylX(X-.84,y-.42,Z+.30,.20,.09,.03),4);add(s,cylX(X-.93,y-.42,Z+.30,.13,.04,.01),7);add(s,cylX(X-.96,y-.42,Z+.30,.05,.03,.01),8);
  add(s,cap(x,y,z,[-.88,.55,-.36],[-.92,1.72,-.50],.028,.016),7);add(s,hypot(x+.92,y-1.74,z+.50)-.042,8);
  add(s,hose(X,y,z,[[.88,.24,-.40],[.92,-.35,-.52],[.72,-1.05,-.62],[.60,-1.6,-.60]],.06,8),7);
  {const x=bx,y=by,z=bz,X=abs(bx);
  // mail under the helm: rows of rings
  {const r=.60+.50*max(0,-(y+.88)),m=max(hypot(x,(z+.12)*1.02)-r,y+.80,-(y+1.62));const k=((y*8)%1+1)%1,t=((atan2(x,z+.12)*7+(Math.floor(y*8)%2?.5:0))%1+1)%1;add(s,m,k<.42||t<.30?7:4)}
  // plates: a gorget, square ailettes on the shoulders with a light, a coat over the breast
  for(const k of[0,1,2]){const[u,v]=rot(X-1.14-k*.07,y+1.66+k*.24,.46);const p=box(u,v,z+.14,.46-.02*k,.085,.54,.05);add(s,p,9);add(s,max(box(u,v+.07,z+.14,.475-.02*k,.028,.555,.02)),1)}
  {const[u,v]=rot(X-1.02,y+1.24,.30);add(s,box(u,v,z+.18,.055,.36,.34,.03),1);add(s,box(u-.05,v,z+.18,.02,.27,.25,.01),9);add(s,box(u-.075,v,z+.18,.02,.035,.15,.01),8)}
  const f=.05*sin(x*11+1);add(s,sm(el(x,y+2.75,z+.05,1.10,1.22,.82),cap(X,y,z,[.2,-1.9,-.2],[1.1,-2.1,-.2],.30),.2),4);add(s,max(el(x,y+2.72,z-.02,.70,1.24,.86)-f,X-.52),3);add(s,max(el(x,y+2.72,z-.02,.70,1.24,.86)-f-.02,abs(X-.50)-.035),1);
  }return s}},
// the pilot, with a breathing mask
pilot:{yaw:.50,pit:.05,glint:p=>{const th=atan2(p[0],p[2]+.1),v=p[1]-.17+th*.55;return(v>.30&&v<.46)||(v>.54&&v<.60)},waves:[{at:[.02,.17,.97],half:33,amp:13,on:'glass',seed:5}],f(x,y,z,st){const s=S();suit(s,x,y,z);[x,y,z]=T(x,y,z,st);const X=abs(x);helm(s,x,y,z,1);
  // the mask: a hard shell, narrow on the nose, wide at the cheeks, blunt below
  const c01=v=>max(0,min(1,v)),wd=.17+.31*c01((-.16-y)/.34)-.24*c01((-.62-y)/.46);
  const fz=1.00+.20*c01((-.14-y)/.46)-.22*c01((-.74-y)/.34);
  add(s,max(X-wd-.07,z-fz+.10+X*.42,y+.10,-(y+1.10),-(z-.45))*.75,7);
  let sh=max(X-wd,z-fz+X*.50,y+.15,-(y+1.03),-(z-.50),(X*.7+z*.75)-1.02);add(s,sh*.75,9);
  // pressed panel in the middle, a seam to each side
  add(s,max(sh-.028,X-.15-.05*c01((-.3-y)*2),y+.24,-(y+.58))*.8,4);add(s,max(sh-.014,abs(X-.27-.12*(y+.6))-.016,y+.26,-(y+.95))*.8,7);
  // breathing valve, low in the middle, and the thick hose that leaves beside it
  add(s,cylZ(x,y+.76,z-fz+.02,.20,.09,.03),1);add(s,cylZ(x,y+.76,z-fz-.08,.140,.03,.01),7);add(s,cylZ(x,y+.76,z-fz-.10,.055,.03,.01),1);
  {const P=[[-.24,-.88,.90],[-.40,-1.16,1.00],[-.52,-1.50,.98],[-.50,-1.95,.84],[-.30,-2.5,.80]];let d=9,tt=0,ac=0;for(let i=0;i+1<P.length;i++){const q=cap(x,y,z,P[i],P[i+1],.135),L=hypot(P[i+1][0]-P[i][0],P[i+1][1]-P[i][1],P[i+1][2]-P[i][2]);if(q<d){d=q;const D0=[P[i+1][0]-P[i][0],P[i+1][1]-P[i][1],P[i+1][2]-P[i][2]];tt=ac+((x-P[i][0])*D0[0]+(y-P[i][1])*D0[1]+(z-P[i][2])*D0[2])/L}ac+=L}
    const rib=((tt*8.5)%1+1)%1;add(s,d+(rib<.42?.030:0),rib<.42?7:4)}
  // straps with a metal plate, clipped to the helmet
  for(const o of[0,.24])add(s,cap(x,y,z,[-.44,-.46-o,.76],[-.80,-.30-o*.9,.34],.045),1);add(s,box(x+.82,y+.40,z-.26,.07,.20,.14,.03),4);add(s,box(x+.88,y+.40,z-.26,.03,.10,.06,.01),7);
  return s}},
// the hood: cloth, a peak, deep folds, a mantle over it
hood:{yaw:.46,pit:.05,dx:6,K:33,CX:41,CY:46,waves:[{at:[.02,.10,.86],half:18,amp:6,on:'glass',seed:2}],warp:st=>st&&(st.yaw||st.wind!==undefined)?(x,y)=>{const l=st.lift||0,U=max(0,min(1,(96-y)/40)),dn=max(0,-l),br=dn*max(0,min(1,(32-y)/10))*max(0,min(1,(x-24)/8));const u=max(0,min(1,(100-y)/34)),v=max(0,min(1,(y-52)/70)),w=2*PI*(st.wind||0),p=v*1.7;return[x+(st.yaw||0)*15*u+p*sin(w+y*.055+x*.02)+dn*3*U-max(0,l)*(2*U+(x<30?1.5*U:0)),y+p*.55*cos(w+x*.06)+(dn*6-max(0,l)*3.5)*U+br*3+dn*2.5*v]}:null,
 f(x,y,z,st){const s=S();[x,y,z]=T(x,y,z,st);const X=abs(x);
  let m=el(x,y-.10,z+.02,.66,.88,.80);m=sm(m,box(x,y+.62,z-.36,.27,.25,.34,.12),.24);add(s,m,7);
  add(s,max(m-.05,abs(y-.10)-.20,-(z-.0)),2);add(s,max(m-.075,abs(abs(y-.10)-.225)-.028,-(z-.05)),1);
  add(s,max(m-.05,X-.055,-(y+.98),y+.16),4);for(const k of[0,1,2])add(s,box(X-.20+k*.02,y+.50+k*.12,z-.70+k*.03,.09,.026,.10,.01),1);
  add(s,cap(x,y,z,[0,-.8,-.08],[0,-2.2,-.16],.30),7);for(let k=0;k<7;k++)add(s,cylY(x,y+1.02+k*.15,z+.02,.335,.035,.02),4);
  add(s,hose(X,y,z,[[.24,-.86,.42],[.36,-1.20,.40],[.30,-2.0,.34]],.055,8),7);return s},
 paint({fill,line,back}){
  // the dark inside of the hood, around the face
  back(0,'46,17 57,20 62,31 62,45 61,60 59,75 55,94 50,111! 44,105 37,94 30,81 26,70 23,58 23,44 27,31 35,21');
  fill(0,'46,17! 56,20.5 61,30 61.5,34.4! 26.5,34.4! 29,30.5 36,21.5');
  // far shoulder, one calm plane, one fold that opens downwards, one crease
  fill(2,'60,62! 64,76 64,87 72,99 81,113 89,133! 58,133! 50,111 54,93 58,75');
  fill(0,'59.5,80! 62,100 70,120 75,133! 66,133! 60,114 57,98!');line(0,'67,97 76,113 82,128');
  // far side of the hood: thin cloth
  fill(2,'47,9! 57,11 64.5,20 67.5,32 67,46 65.5,60 64,76 63,88! 58,88! 58.5,75 60.5,60 62,45 61.5,31 56.5,20.5 46,17!');
  // near side: one light sheet from the crown over the shoulder to the lower edge
  fill(2,'47,9! 36,7.6 24,9.4 13,14.8 4.5,23 -1,34 -2.5,45 -1,54 -3,60 -12,67! -12,133! 62,133! 50,111 44,105 37,94 30,81 26,70 24,58 25,44 29,31 36,21.5 46,17!');
  // the back of the head turns away from the light, with a clean edge
  fill(0,'35,7.7! 24,9.4 13,14.8 4.5,23 -1,34 -2.5,45 -1,54 -3,60 -12,67! -12,71! 0,66 6,58! 6,46 8,35 13,25 22,15!');
  // creases: thin, pointed at both ends
  fill(0,'32,14! 22,27 17.5,42 17,60! 19,43 24,28');
  fill(0,'15,58! 16.5,68 22,79 31,90! 24.5,78 19.5,67');
  // the sweep across the chest: three long folds that open from the shoulder
  fill(0,'0,73! 16,84 33,101 47,119 56,133! 47,133! 39,119 27,103 14,87.5!');
  fill(0,'-12,90! 3,97 17,111 27,125 31,133! 17,133! 12,121 2,107 -12,96!');
  fill(0,'-12,118! -4,122 1,128 3,133! -12,133!');
  line(0,'45,109 56,121 64,132');
  // where one layer lies on the other: a shadow under the edge, no line of light
  fill(0,'49,107! 56,112 66,118.5 78,126 88,133! 80,133! 73,127.5 62,120 50,111.5!');

 }},
// the hood as a solid, after the drawing, for the view from all sides
hood3:{dull:1,yaw:.46,pit:.05,K:32,CX:46,CY:46,waves:[{at:[.02,.10,.86],half:18,amp:6,on:'glass',seed:2}],f(x,y,z){const s=S(),X=abs(x),c01=v=>max(0,min(1,v));
  let m=el(x,y-.10,z+.02,.66,.88,.80);m=sm(m,box(x,y+.62,z-.36,.27,.25,.34,.12),.24);add(s,m,7);
  add(s,max(m-.05,abs(y-.10)-.20,-(z-.0)),2);add(s,max(m-.075,abs(abs(y-.10)-.225)-.028,-(z-.05)),1);
  add(s,max(m-.05,X-.055,-(y+.98),y+.16),4);for(const k of[0,1,2])add(s,box(X-.20+k*.02,y+.50+k*.12,z-.70+k*.03,.09,.026,.10,.01),1);
  add(s,cap(x,y,z,[0,-.8,-.08],[0,-2.2,-.16],.30),7);for(let k=0;k<7;k++)add(s,cylY(x,y+1.02+k*.15,z+.02,.335,.035,.02),4);
  add(s,hose(X,y,z,[[.24,-.86,.42],[.36,-1.20,.40],[.30,-2.0,.34]],.055,8),7);
  if(s.m===7&&y>.34)s.m=10;
  // one sheet: over the head, round behind, then straight down onto the shoulders like a loose cloth
  let o=el(x,y-.20,z+.22,.92,1.03,1.16);o=sm(o,cap(X,y,z,[.36,-.25,-.30],[1.16,-1.92,-.24],.54,.36),.42);o=sm(o,cap(x,y,z,[0,-.3,-.55],[0,-2.0,-.55],.62,.70),.40);o=sm(o,el(x,y+2.85,z+.02,1.40,1.50,.92),.45);
  const w=y>.10?.58*pow(max(0,1-pow((y-.10)/.80,2)),.5):.58-.52*pow(c01((.10-y)/1.72),1.05),lip=X-w,front=z-.02-.10*c01(y);
  add(s,max(o,-(o+.07),-max(lip,-front,-(y+1.62))),3);add(s,max(o+.075,-(max(lip-.02,-front,-(y+1.64)))),10);
  // the sweep: a second layer from the near shoulder across the chest, a shadow under its edge
  const bk=c01(-(z+.10)*1.4),ye=-1.52-.78*x+.10*x*x-.9*bk,t=(y-ye)*.78,c2=max(o-.06,t,-(z+.55));
  add(s,c2,3);add(s,max(o-.02,abs(t-.055)-.055-.07*c01((x+.1)*.8),-(z-.05),-(x+.45)),10);
  // folds that start as a point at the near shoulder and open
  for(const[k,sl,ws]of[[.30,.12,.12],[.84,.26,.20]]){const g=c01((x+1.30)/1.5),q=t+k+sl*(x+1);add(s,max(c2-.02,abs(q)-ws*g,-(z-.0),x-1.5),10)}
  // creases of the hood: temple, jaw, shoulder, and three down the back
  const cre=(d,v,v0,v1,wd)=>{const u=(v-(v0+v1)/2)/((v1-v0)/2);if(abs(u)<1)add(s,max(o-.02,abs(d)-wd*(1-u*u))*.8,10)};
  if(z<.75&&X>.3){cre(z-.26+.22*(y-.1)*(y-.1),y,-.45,.85,.062);cre(z-.30-.30*(y+.9),y,-1.35,-.35,.06)}
  if(z<-.3){cre(x-.12*(y+1),y,-1.9,-.15,.085);cre(X-.42+.30*(y+1.1),y,-2.0,-.45,.075);cre(X-.95+.42*(y+1.7),y,-2.5,-1.1,.075)}
  return s}},
}};
