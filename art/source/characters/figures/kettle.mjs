// The kettle, an innkeeper, as a solid after an old copper one. Its front, +z, is the spout: to nod is to pour. The voice is its steam
// Materials as in ../story.mjs
const {hypot,abs,max,min,sin,cos,PI,sqrt}=Math;
// a point of the picture in a body that is turned, and a point of that body in the picture
export const J=(x,y,z,s,[a,b,c]=[0,0,0])=>{if(!s||!(s.yaw||s.nod||s.roll))return[x,y,z];x-=a;y-=b;z-=c;const p=s.yaw||0,q=s.nod||0,r=s.roll||0,X=x*cos(p)-z*sin(p),Z=x*sin(p)+z*cos(p),Y=y*cos(q)+Z*sin(q),W=-y*sin(q)+Z*cos(q);return[X*cos(r)+Y*sin(r)+a,-X*sin(r)+Y*cos(r)+b,W+c]};
export const F=([x,y,z],s,[a,b,c]=[0,0,0])=>{const p=s?.yaw||0,q=s?.nod||0,r=s?.roll||0;x-=a;y-=b;z-=c;[x,y]=[x*cos(r)-y*sin(r),x*sin(r)+y*cos(r)];const Y=y*cos(q)-z*sin(q),Z=y*sin(q)+z*cos(q);return[x*cos(p)+Z*sin(p)+a,Y+b,-x*sin(p)+Z*cos(p)+c]};
// a soft curve through points of any length, n steps from one to the next
export const soft=(p,n)=>{const out=[];for(let i=0;i+1<p.length;i++){const[a,b,c,d]=[i-1,i,i+1,i+2].map(j=>p[max(0,min(p.length-1,j))]);for(let k=0;k<n;k++){const t=k/n;out.push(b.map((v,c0)=>.5*(2*v+(c[c0]-a[c0])*t+(2*a[c0]-5*v+4*c[c0]-d[c0])*t*t+(3*v-a[c0]-3*c[c0]+d[c0])*t*t*t)))}}out.push(p[p.length-1]);return out};
// a round body from its outline, points [radius, height] from top to foot
export const lathe=pts=>{const P=[[0,pts[0][1]],...pts,[0,pts[pts.length-1][1]]],n=P.length,top=max(...P.map(p=>p[1])),low=min(...P.map(p=>p[1])),far=max(...P.map(p=>p[0]));
  return(r,y)=>{const q=max(r-far,y-top,low-y);if(q>.5)return q;let d=1e9,s=1;for(let i=0,j=n-1;i<n;j=i,i++){const[ax,ay]=P[i],[bx,by]=P[j],ex=bx-ax,ey=by-ay,wx=r-ax,wy=y-ay,l=ex*ex+ey*ey,t=l?max(0,min(1,(wx*ex+wy*ey)/l)):0;d=min(d,(wx-ex*t)**2+(wy-ey*t)**2);const c=[y>=ay,y<by,ex*wy>ey*wx];if(c.every(v=>v)||c.every(v=>!v))s=-s}return s*sqrt(d)}};
// a flat field that is asked many times: kept in steps of a hundredth, .5 around its frame. Farther out only how far the frame is
const kept=(f,[a0,a1,b0,b1],out=(a,b)=>hypot(max(a0-a,a-a1,0),max(b0-b,b-b1,0)))=>{const N=100,A=a0-.5,B=b0-.5,w=Math.ceil((a1-a0+1)*N)+2,h=Math.ceil((b1-b0+1)*N)+2,T=new Float32Array(w*h);for(let j=0;j<h;j++)for(let i=0;i<w;i++)T[j*w+i]=f(A+i/N,B+j/N);
  return(a,b)=>{const u=(a-A)*N,v=(b-B)*N;if(!(u>=0&&v>=0&&u<w-1&&v<h-1))return out(a,b);const i=u|0,j=v|0,p=u-i,q=v-j,k=j*w+i;return(T[k]*(1-p)+T[k+1]*p)*(1-q)+(T[k+w]*(1-p)+T[k+w+1]*p)*q}};
// a round tube along points [forward, height, width]
const tube=R=>{const near=(z,y)=>{let d=9,w=0;for(let i=0;i+1<R.length;i++){const[a,b,r]=R[i],[c,e,q]=R[i+1],u=c-a,v=e-b,t=max(0,min(1,((z-a)*u+(y-b)*v)/(u*u+v*v))),k=hypot(z-a-u*t,y-b-v*t);if(k<d){d=k;w=r+(q-r)*t}}return[d,w]},frame=[0,1].flatMap(k=>[min(...R.map(p=>p[k])),max(...R.map(p=>p[k]))]),D=kept((z,y)=>near(z,y)[0],frame),W=kept((z,y)=>near(z,y)[1],frame,()=>.3);return(x,y,z)=>hypot(x,D(z,y))-W(z,y)};
const BELLY=kept(lathe(soft([[.60,.62],[.78,.58],[1.02,.40],[1.17,.10],[1.18,-.16],[1.06,-.46],[.92,-.60]],5)),[0,1.18,-.60,.62]);
const SPOUT=tube(soft([[.90,-.24,.25],[1.24,-.26,.20],[1.49,-.05,.160],[1.52,.38,.125],[1.57,.72,.105],[1.79,.88,.092]],8));
const LEG=tube(soft([[.84,.52,.055],[1.05,.90,.055],[1.05,1.36,.055],[.84,1.72,.055],[.52,1.92,.055]],4));
const MOUTH=[0,.92,1.80],FOOT=[0,-.62,0],DOWN=.70,TOP=1.92;
// five turns, the lid closed and hopping
const SHUT={tip:0},HOPS={lid:.055,tip:-.05,swing:.06};
export const calm=[SHUT,HOPS].flatMap(o=>[-2,-1,0,1,2].map(k=>({yaw:k*.07,...o})));
// nod: it pours. lid and tip: how high the lid is off and how askew. swing: the chain
const m=(i,loop)=>({in:i,loop});
export const moods={
 glad:m({nod:-.04,lid:.05},[{nod:-.06,lid:.06,tip:-.06,yaw:-.08},{nod:-.08,lid:.16,tip:.05,swing:.07,yaw:-.04},{nod:-.11,lid:.22,tip:-.07},{nod:-.12,lid:.14,tip:.06,swing:-.07,yaw:.04},{nod:-.12,lid:.05,tip:-.03,yaw:.08}]),
 low:m({nod:.13,swing:.04},[{nod:.24,swing:.08,yaw:-.03},{nod:.27,swing:.10},{nod:.25,swing:.08,yaw:.03}]),
 think:m({yaw:-.08,roll:.03},[{yaw:-.20,roll:.07,lid:.05,tip:-.10},{yaw:-.17,roll:.06,lid:.03,tip:-.06,swing:.04},{yaw:-.14,roll:.07,lid:.05,tip:-.10,swing:-.04}]),
 surprise:m({nod:-.07,lid:.16},[{nod:-.15,lid:.36,tip:-.14,swing:-.10},{nod:-.13,lid:.30,tip:-.10,swing:.05}]),
 worry:m({nod:.04,yaw:-.05},[{nod:.08,yaw:-.13,lid:.04,tip:.06,swing:-.05},{nod:.09,yaw:-.10,lid:.04,tip:-.05,swing:.05}]),
 angry:m({nod:.08,lid:.04},[{nod:.17,yaw:-.04,lid:.09,tip:.11,swing:.08},{nod:.20,lid:.05,tip:-.07},{nod:.17,yaw:.04,lid:.10,tip:.12,swing:-.06}]),
 alarm:m({lid:.08},[[-2,.06,.05],[-1,.19,-.10],[0,.08,.10],[1,.21,.08],[2,.06,-.06]].map(([k,lid,tip])=>({yaw:k*.10,nod:-.03,lid,tip,swing:-k*.06})))};
export const air='everywhere';
export const solid=({sm,cap,box,cylY,rot,add,el})=>{
// 0 is the middle of the belly
const kettle=(s,x,y,z,st)=>{const X=abs(x),Z=abs(z),r=hypot(x,z),lid=st?.lid||0;
  add(s,BELLY(r,y),12);
  // the rolled joint at the shoulder, the foot
  add(s,hypot(r-1.015,y-.42)-.035,7);add(s,hypot(r-1.055,y-.375)-.03,1);add(s,cylY(x,y+.60,z,.95,.045,.02),7);
  // lid: a rim, a step, a dome, a knob. It hops when the water boils over
  const[a,b,c]=J(x,y-lid,z,{nod:st?.tip||0},[0,.70,0]);
  add(s,cylY(x,y-.63,z,.64,.05,.02),7);add(s,cylY(a,b-.69,c,.68,.035,.02),1);add(s,cylY(a,b-.755,c,.55,.04,.02),12);add(s,max(el(a,b-.76,c,.47,.24,.47),.76-b),12);
  if(lid)add(s,cylY(x,y-.67,z,.54,.03,.01),10),add(s,cylY(a,b-.63,c,.52,.04,.02),7);
  add(s,cylY(a,b-1.01,c,.07,.05,.01),7);add(s,el(a,b-1.13,c,.125,.10,.125),1);add(s,el(a,b-1.25,c,.045,.05,.045),7);
  // the spout, its collar, and the lip at the mouth
  const[q,w]=rot(y-MOUTH[1]+.03,z-MOUTH[2],.62),o=hypot(x,q);
  add(s,max(SPOUT(x,y,z)*.9,w-.05,-max(o-.055,-w-.16)),12);add(s,max(abs(o-.095)-.03,abs(w-.03)-.03),1);add(s,max(o-.06,abs(w+.06)-.03),10);
  add(s,max(abs(hypot(x,y+.24)-.25)-.05,abs(z-1.12)-.045),1);
  // the handle: two ears with rivets, a strap with a scroll on each leg, a turned grip between two rings
  add(s,LEG(x,y,Z),1);
  {const[u,v]=rot(y-.47,Z-.84,-.62);add(s,box(x,u,v,.17,.15,.05,.03),1);add(s,max(hypot(X-.10,u+.04)-.032,abs(v-.05)-.03),7)}
  add(s,max(abs(hypot(y-1.06,Z-1.19)-.115)-.042,X-.05,-(Z-1.19)*.5-(y-1.06)-.10),1);add(s,hypot(x,y-1.13,Z-1.15)-.055,1);
  const g=hypot(x,y-TOP);add(s,max(g-.105-.03*cos(z*3)+.012*max(0,cos(z*22)-.6),Z-.48),13);add(s,max(g-.155,abs(Z-.51)-.028),1);add(s,max(g-.10,abs(Z-.57)-.03),7);
  // a chain, so that nobody loses the lid
  if(X<.5&&z<.4&&y>.7){let k=9;const e=F([0,1.02,0],{nod:st?.tip||0},[0,.70,0]);for(let i=0;i<=11;i++){const t=i/11,u=t*(1-t)*4,Y=(e[1]+lid)*(1-t)+1.40*t-.17*u,W=(e[2]-.06)*(1-t)-.96*t+(st?.swing||0)*u;k=min(k,hypot(x-.06,y-Y,z-W)-.040)}add(s,k,7)}
  return s};
// an innkeeper's shoulders: a shirt, an apron with its straps, a towel
const host=(s,x0,y,z0)=>{const x=x0*cos(.46)+z0*sin(.46),z=z0*cos(.46)-x0*sin(.46),X=abs(x),r=hypot(x0,z0);
  let t=cap(X,y,z,[.15,-1.72,-.05],[1.18,-1.98,-.05],.34,.38);t=sm(t,el(x,y+2.95,z-.08,1.34,1.25,.95),.3);add(s,t,3);
  // a stand-up collar, and on it the iron ring that carries the kettle
  add(s,max(abs(r-.70-.12*(-y-1.45))-.05,abs(y+1.50)-.12),3);add(s,cylY(x0,y+1.37,z0,1.0,.045,.02),1);add(s,cylY(x0,y+1.45,z0,.84,.05,.02),7);
  const d=.10*max(0,-y-1.7);add(s,max(t-.05,X-.56-d,y+1.72,-z),15);add(s,max(t-.065,X-.56-d,abs(y+1.77)-.020,-z),7);
  add(s,max(t-.06,abs(X-.56+.10*max(0,y+1.9))-.085,-(y+1.80)),1);add(s,max(t-.075,hypot(X-.54,y+1.87)-.045,-z),7);
  // over the shoulder at the left
  add(s,max(t-.10,abs(x+1.06)-.19,-(y+2.62)),1);add(s,max(t-.112,abs(x+1.06)-.19,abs(abs(y+1.86)-.05)-.020),3);
  return s};
return{yaw:.86,pit:.10,K:32,CX:42,CY:56.5,waves:[{half:22,amp:11,on:'air',seed:5,up:1}],
 // steam goes straight up from the mouth, however the kettle stands
 mid:st=>{const[x,y,z]=F(MOUTH,st,FOOT),y0=y-DOWN+.02;return[[x,y0,z],[x,y0+1.40,z]]},
 f(x,y,z,st){const s=host({d:9,m:0},x,y,z),[a,b,c]=J(x,y+DOWN,z,st,FOOT);return kettle(s,a,b,c,st)}}};
