// The kettle, an innkeeper, as a solid after an old copper one. Its front, +z, is the spout: to nod is to pour. The voice is its steam
// Materials as in story.mjs
const {hypot,abs,max,min,sin,cos,PI,sqrt}=Math;
// a point of the picture in a body that is turned, and a point of that body in the picture
export const J=(x,y,z,s,[a,b,c]=[0,0,0])=>{if(!s||!(s.yaw||s.nod||s.roll))return[x,y,z];x-=a;y-=b;z-=c;const p=s.yaw||0,q=s.nod||0,r=s.roll||0,X=x*cos(p)-z*sin(p),Z=x*sin(p)+z*cos(p),Y=y*cos(q)+Z*sin(q),W=-y*sin(q)+Z*cos(q);return[X*cos(r)+Y*sin(r)+a,-X*sin(r)+Y*cos(r)+b,W+c]};
export const F=([x,y,z],s,[a,b,c]=[0,0,0])=>{const p=s?.yaw||0,q=s?.nod||0,r=s?.roll||0;x-=a;y-=b;z-=c;[x,y]=[x*cos(r)-y*sin(r),x*sin(r)+y*cos(r)];const Y=y*cos(q)-z*sin(q),Z=y*sin(q)+z*cos(q);return[x*cos(p)+Z*sin(p)+a,Y+b,-x*sin(p)+Z*cos(p)+c]};
// a soft curve through points of any length, n steps from one to the next
export const soft=(p,n)=>{const out=[];for(let i=0;i+1<p.length;i++){const[a,b,c,d]=[i-1,i,i+1,i+2].map(j=>p[max(0,min(p.length-1,j))]);for(let k=0;k<n;k++){const t=k/n;out.push(b.map((v,c0)=>.5*(2*v+(c[c0]-a[c0])*t+(2*a[c0]-5*v+4*c[c0]-d[c0])*t*t+(3*v-a[c0]-3*c[c0]+d[c0])*t*t*t)))}}out.push(p[p.length-1]);return out};
// a round body from its outline, points [radius, height] from top to foot
export const lathe=pts=>{const P=[[0,pts[0][1]],...pts,[0,pts[pts.length-1][1]]],n=P.length,top=max(...P.map(p=>p[1])),low=min(...P.map(p=>p[1])),far=max(...P.map(p=>p[0]));
  return(r,y)=>{const q=max(r-far,y-top,low-y);if(q>.5)return q;let d=1e9,s=1;for(let i=0,j=n-1;i<n;j=i,i++){const[ax,ay]=P[i],[bx,by]=P[j],ex=bx-ax,ey=by-ay,wx=r-ax,wy=y-ay,l=ex*ex+ey*ey,t=l?max(0,min(1,(wx*ex+wy*ey)/l)):0;d=min(d,(wx-ex*t)**2+(wy-ey*t)**2);const c=[y>=ay,y<by,ex*wy>ey*wx];if(c.every(v=>v)||c.every(v=>!v))s=-s}return s*sqrt(d)}};
const BELLY=lathe(soft([[.60,.62],[.78,.58],[1.02,.40],[1.17,.10],[1.18,-.16],[1.06,-.46],[.92,-.60]],5));
// [forward, height, width]
const SPOUT=soft([[.90,-.24,.25],[1.24,-.26,.20],[1.49,-.05,.160],[1.52,.38,.125],[1.57,.72,.105],[1.79,.88,.092]],8);
const LEG=soft([[.84,.52,.055],[1.05,.90,.055],[1.05,1.36,.055],[.84,1.80,.055],[.52,2.02,.055]],4);
const MOUTH=[0,.92,1.80],FOOT=[0,-.62,0],DOWN=1.05;
export const KETTLE=({cap,box,cylY,rot,add,el})=>{
// a tube along points [forward, height, width]
const tube=(x,y,z,R)=>{let d=9,w=0;for(let i=0;i+1<R.length;i++){const[a,b,r]=R[i],[c,e,q]=R[i+1],u=c-a,v=e-b,t=max(0,min(1,((z-a)*u+(y-b)*v)/(u*u+v*v))),k=hypot(x,z-a-u*t,y-b-v*t);if(k<d){d=k;w=r+(q-r)*t}}return d-w};
// 0 is the middle of the belly
const kettle=(s,x,y,z,st)=>{const X=abs(x),Z=abs(z),r=hypot(x,z),lid=st?.lid||0;
  add(s,BELLY(r,y),12);
  // the rolled joint at the shoulder, the foot
  add(s,hypot(r-1.015,y-.42)-.035,7);add(s,hypot(r-1.055,y-.375)-.03,1);add(s,cylY(x,y+.60,z,.95,.045,.02),7);
  // lid: a rim, a step, a dome, a knob. It hops when the water boils over
  const[a,b,c]=lid?J(x,y-lid,z,{roll:st.tip||0},[0,.70,0]):[x,y,z];
  add(s,cylY(x,y-.63,z,.64,.05,.02),7);add(s,cylY(a,b-.69,c,.68,.035,.02),1);add(s,cylY(a,b-.755,c,.55,.04,.02),12);add(s,max(el(a,b-.76,c,.47,.24,.47),.76-b),12);
  if(lid)add(s,cylY(a,b-.62,c,.56,.05,.02),7);
  add(s,cylY(a,b-1.01,c,.07,.05,.01),7);add(s,el(a,b-1.13,c,.125,.10,.125),1);add(s,el(a,b-1.25,c,.045,.05,.045),7);
  // the spout, its collar, and the lip at the mouth
  const[q,w]=rot(y-MOUTH[1]+.03,z-MOUTH[2],.62),o=hypot(x,q);
  add(s,max(tube(x,y,z,SPOUT)*.9,w-.05,-max(o-.055,-w-.16)),12);add(s,max(abs(o-.095)-.03,abs(w-.03)-.03),1);add(s,max(o-.06,abs(w+.06)-.03),10);
  add(s,max(abs(hypot(x,y+.24)-.25)-.05,abs(z-1.12)-.045),1);
  // the handle: two ears with rivets, a strap with a scroll on each leg, a turned grip between two rings
  add(s,tube(x,y,Z,LEG),1);
  {const[u,v]=rot(y-.47,Z-.84,-.62);add(s,box(x,u,v,.17,.15,.05,.03),1);add(s,max(hypot(X-.10,u+.04)-.032,abs(v-.05)-.03),7)}
  add(s,max(abs(hypot(y-1.06,Z-1.19)-.115)-.042,X-.05,-(Z-1.19)*.5-(y-1.06)-.10),1);add(s,hypot(x,y-1.13,Z-1.15)-.055,1);
  const g=hypot(x,y-2.02);add(s,max(g-.105-.03*cos(z*3)+.012*max(0,cos(z*22)-.6),Z-.48),13);add(s,max(g-.155,abs(Z-.51)-.028),1);add(s,max(g-.10,abs(Z-.57)-.03),7);
  // a chain, so that nobody loses the lid
  let k=9;for(let i=0;i<=11;i++){const t=i/11;k=min(k,hypot(x-.06,y-1.02-lid*(1-t)-.38*t+.68*t*(1-t),z+.06+.90*t)-.040)}add(s,k,7);
  return s};
return{only:kettle,kettle:{yaw:.86,pit:.10,K:33,CX:41,CY:55,waves:[{half:26,amp:11,on:'air',seed:5,up:1}],
 // steam goes straight up from the mouth, however the kettle stands
 mid:st=>{const[x,y,z]=F(MOUTH,st,FOOT),y0=y-DOWN+.02;return[[x,y0,z],[x,y0+1.60,z]]},
 w3:p=>false,
 f(x,y,z,st){const s={d:9,m:0},Y=y+DOWN,r=hypot(x,z);
  // an iron stove, its fire behind a small door
  add(s,cylY(x,Y+.70,z,1.50,.05,.02),1);add(s,cylY(x,Y+.77,z,1.42,.05,.02),7);add(s,cylY(x,Y+1.10,z,1.36,.36,.03),13);
  {const[q,w]=rot(x,z,-.55),e=[q-.10,Y+1.07];add(s,max(box(e[0],e[1],0,.52,.19,9,.05),abs(r-1.37)-.04,-w),1);add(s,max(box(e[0],e[1],0,.44,.12,9,.03),abs(r-1.39)-.04,-w),10);for(const k of[-.27,-.09,.09,.27])add(s,max(box(e[0]-k,e[1],0,.045,.075,9,.02),abs(r-1.41)-.04,-w),8)}
  const[a,b,c]=J(x,Y,z,st,FOOT);return kettle(s,a,b,c,st)}}}};
