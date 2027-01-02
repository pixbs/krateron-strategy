import {FIGURES} from './figures.mjs';
export const MOODS={
 ring:{glad:{in:{tilt:-.15,open:.03},loop:[0,1,2].flatMap(s=>[{tilt:-.30,spin:s*Math.PI/18,open:.06}]).concat([0,1,2].map(s=>({tilt:-.38,spin:s*Math.PI/18,open:.06})))},low:{in:{tilt:.26},loop:[{tilt:.50},{tilt:.56},{tilt:.62}]}},
 siren:{glad:{in:{pt:.14},loop:[-2,-1,0,1,2].map(k=>({pt:.28,sw:k}))},low:{in:{pt:-.17},loop:[-1,0,1].map(k=>({pt:-.34,sw:k*.8}))}},
 knight:{glad:{in:{nod:-.07,eyes:1},loop:[[-.075,-.14],[0,-.14],[.075,-.14],[-.075,-.07],[0,-.07],[.075,-.07]].map(([yaw,nod])=>({yaw,nod,eyes:1}))},low:{in:{nod:.16},loop:[-.05,0,.05].map(y=>({yaw:y-.05,nod:.31}))}},
 pilot:{glad:{in:{nod:-.05},loop:[-.10,-.05,0,.05,.10].map(r=>({nod:-.11,roll:r}))},low:{in:{nod:.14,roll:.03},loop:[-.05,0,.05].map(y=>({yaw:y,nod:.27,roll:.07}))}},
 hood:{glad:{in:{nod:-.06,lift:.5,wind:0},loop:[0,1,2,3,4,5,6,7].map(w=>({nod:-.12,lift:1,wind:w/8}))},low:{in:{nod:.10,lift:-.5,wind:0},loop:[0,1,2,3,4,5,6,7].map(w=>({nod:.20,lift:-1,wind:w/8,yaw:.02}))}}};
// more of them; each "loop" is what the page plays
const spin=(o,n=3)=>Array.from({length:n},(_,s)=>({...o,spin:s*Math.PI/18})),wind=(o,n=4)=>Array.from({length:n},(_,w)=>({...o,wind:w/n})),head=(o,l)=>l.map(q=>({...o,...q}));
const more={
 think:{ring:[{tilt:-.08},spin({tilt:-.17})],siren:[{sw:1},[{sw:2.6,pt:.10},{sw:2.2,pt:.13},{sw:1.8,pt:.10}]],
  head:[{yaw:-.08,roll:.06},[{yaw:-.20,nod:-.05,roll:.13},{yaw:-.17,nod:-.05,roll:.11},{yaw:-.14,nod:-.03,roll:.13}]],hood:[{yaw:-.07,roll:.04,wind:0},wind({yaw:-.15,nod:-.03,roll:.08,lift:.2})]},
 surprise:{ring:[{tilt:-.05,open:.06},[{tilt:-.10,open:.15},{tilt:-.10,open:.12}]],siren:[{pt:.05,sp:.25},[{pt:.10,sp:.58},{pt:.07,sp:.52}]],
  head:[{nod:-.08,eyes:1},[{nod:-.20,eyes:1},{nod:-.17,eyes:1}]],hood:[{nod:-.07,lift:.6,wind:0},wind({nod:-.16,lift:1.35})]},
 worry:{ring:[{tilt:.12},[{tilt:.24},{tilt:.28}]],siren:[{pt:-.08,sp:-.1},[{pt:-.17,sp:-.28},{pt:-.19,sp:-.32,sw:.5}]],
  head:[{nod:.06,yaw:-.05},[{nod:.13,yaw:-.13,roll:-.06},{nod:.13,yaw:-.10,roll:-.05}]],hood:[{nod:.04,lift:-.3,wind:0},wind({nod:.09,lift:-.6,yaw:-.08})]},
 angry:{ring:[{tilt:.09},spin({tilt:.18})],siren:[{sp:-.3},[{sp:-.62,pt:-.06,sw:-.6},{sp:-.62,pt:-.06},{sp:-.62,pt:-.06,sw:.6}]],
  head:[{nod:.08,eyes:1},[{nod:.17,yaw:-.03,eyes:1},{nod:.20,yaw:0,eyes:1},{nod:.17,yaw:.03,eyes:1}]],hood:[{nod:.07,lift:-.4,wind:0},wind({nod:.14,lift:-.8})]},
 alarm:{ring:[{open:.04},[...spin({tilt:-.11,open:.06}),...spin({tilt:.11,open:.06})]],siren:[{pt:.05},[-4,-2,0,2,4].map(sw=>({sw,pt:.10}))],
  head:[{eyes:1},[-2,-1,0,1,2].map(y=>({yaw:y*.09,nod:-.04,eyes:1}))],hood:[{lift:.2,wind:0},[-1,0,1].flatMap(y=>wind({yaw:y*.10,lift:.35,nod:-.04},2))]}};
for(const[m,v]of Object.entries(more))for(const n in MOODS){const[i,loop]=v[n]||v.head;MOODS[n][m]={in:i,loop}}
export const NAMES=['glad','low',...Object.keys(more)];
// calm: all that the page walks through
const turns=[-2,-1,0,1,2];
export const CALM={
 ring:turns.flatMap(t=>spin({tilt:t*.075})),
 siren:[-3,-2,-1,0,1,2,3].map(sw=>({sw})),
 knight:[0,.06].flatMap(nod=>turns.map(y=>({yaw:y*.075,nod}))),
 pilot:[0,.06].flatMap(nod=>turns.map(y=>({yaw:y*.075,nod}))),
 hood:[-1,0,1].flatMap(y=>wind({yaw:y*.07},8))};
// the figures of the stories. yaw, nod, roll of the head; nod above 0 bows. Lid: gap, up, spin. Cap: lift. Ticket: sway of the paper. Hat: hat, wind
const m=(i,loop)=>({in:i,loop});
const five=k=>[-2,-1,0,1,2].map(y=>y*k);
const STORY_CALM={
 lid:[-.05,0,.05].flatMap(roll=>spin({roll})),
 cap:[0,.05].flatMap(lift=>five(.08).map(yaw=>({yaw,lift}))),
 ticket:[-.12,.12].flatMap(sway=>five(.07).map(yaw=>({yaw,sway}))),
 harp:[0,-.03].flatMap(roll=>five(.06).map(yaw=>({yaw,roll}))),
 hat:[0,.06].flatMap(nod=>five(.075).map(yaw=>({yaw,nod})))};
const STORY_MOODS={
 lid:{
  glad:m({gap:.06,up:.04},[...spin({roll:-.09,gap:.12,up:.10}),...spin({roll:.09,gap:.12,up:.10})]),
  low:m({nod:.04,up:-.14},[{nod:.08,up:-.30,roll:.10},{nod:.08,up:-.32,roll:.13},{nod:.08,up:-.34,roll:.10}]),
  think:m({roll:.08},spin({roll:.17,yaw:-.1})),
  surprise:m({gap:.16,up:.04},[{gap:.36,up:.12,nod:-.06},{gap:.30,up:.12,nod:-.06}]),
  worry:m({roll:-.05,up:-.06},[{roll:-.16,up:-.14,yaw:-.07},{roll:-.14,up:-.16,yaw:.07}]),
  angry:m({nod:.04,gap:-.03},[{nod:.09,gap:-.05,roll:-.17,yaw:-.10},{nod:.09,gap:-.05,roll:-.20},{nod:.09,gap:-.05,roll:-.17,yaw:.10}]),
  alarm:m({gap:.05,up:.04},[...spin({roll:-.12,gap:.10,up:.08}),...spin({roll:.12,gap:.10,up:.08})])},
 cap:{
  glad:m({lift:.10,nod:-.05},[-.10,-.05,0,.05,.10].map(roll=>({lift:.20,nod:-.10,roll}))),
  low:m({lift:-.08,nod:.10},[{lift:-.10,nod:.20,yaw:-.06},{lift:-.12,nod:.22},{lift:-.10,nod:.20,yaw:.06}]),
  think:m({roll:.08},[{roll:.18,yaw:-.14},{roll:.16,yaw:-.11},{roll:.18,yaw:-.08}]),
  surprise:m({lift:.22,nod:-.05},[{lift:.42,nod:-.14},{lift:.36,nod:-.12}]),
  worry:m({lift:-.05,roll:-.04},[{lift:-.12,roll:-.10,yaw:-.12},{lift:-.10,roll:-.12,yaw:-.06}]),
  angry:m({nod:.10,lift:-.05},[{nod:.20,lift:-.06,yaw:-.05},{nod:.23,lift:-.08},{nod:.20,lift:-.06,yaw:.05}]),
  alarm:m({lift:.05},[-2,-1,0,1,2].map(y=>({yaw:y*.11,lift:.10,nod:-.03})))},
 ticket:{
  glad:m({nod:-.05},[-.10,-.05,0,.05,.10].map(roll=>({nod:-.10,roll,sway:-roll*4}))),
  low:m({nod:.10},[{nod:.24,sway:-.08},{nod:.26,sway:0},{nod:.24,sway:.08}]),
  think:m({roll:.07},[{roll:.15,yaw:-.16,sway:-.10},{roll:.13,yaw:-.13},{roll:.15,yaw:-.10,sway:.10}]),
  surprise:m({nod:-.08,sway:.2},[{nod:-.20,sway:.45},{nod:-.17,sway:-.35}]),
  worry:m({nod:.05,yaw:-.05},[{nod:.11,yaw:-.13,roll:-.07,sway:.2},{nod:.11,yaw:-.10,roll:-.06,sway:-.2}]),
  angry:m({nod:.08},[{nod:.18,yaw:-.05},{nod:.21},{nod:.18,yaw:.05}]),
  alarm:m({},[-2,-1,0,1,2].map(y=>({yaw:y*.10,nod:-.04,sway:-y*.22})))},
 harp:{
  glad:m({roll:-.05},[-.13,-.09,-.05,-.01,.03].map((roll,i)=>({roll,yaw:-.12+i*.06}))),
  low:m({roll:.06,nod:.05},[{roll:.17,nod:.12},{roll:.18,nod:.14,yaw:.03},{roll:.19,nod:.12,yaw:.06}]),
  think:m({roll:.03,yaw:-.08},[{roll:.09,yaw:-.22},{roll:.08,yaw:-.18},{roll:.09,yaw:-.14}]),
  surprise:m({roll:-.08},[{roll:-.20,nod:-.06},{roll:-.17,nod:-.05}]),
  worry:m({roll:-.03},[{roll:-.08,yaw:-.10},{roll:-.06,yaw:-.07}]),
  angry:m({roll:.03,yaw:.10},[{roll:.10,yaw:.28},{roll:.12,yaw:.31},{roll:.10,yaw:.34}]),
  alarm:m({roll:-.02},[-2,-1,0,1,2].map(y=>({roll:y*.055,yaw:y*.05})))},
 hat:{
  glad:m({nod:-.05,hat:.04},[-.09,-.045,0,.045,.09].map((roll,i)=>({nod:-.10,roll,hat:.06,wind:i*1.3}))),
  low:m({nod:.12},[{nod:.26,yaw:-.05},{nod:.28},{nod:.26,yaw:.05}]),
  think:m({roll:.06,yaw:-.06},[{roll:.13,yaw:-.17},{roll:.11,yaw:-.14},{roll:.13,yaw:-.11}]),
  surprise:m({nod:-.06,hat:.12},[{nod:-.13,hat:.30,wind:1.5},{nod:-.12,hat:.22,wind:3}]),
  worry:m({nod:.05,yaw:-.05},[{nod:.11,yaw:-.13,roll:-.06},{nod:.11,yaw:-.10,roll:-.05}]),
  angry:m({nod:.08},[{nod:.17,yaw:-.04,wind:0},{nod:.20,wind:1.5},{nod:.17,yaw:.04,wind:3}]),
  alarm:m({hat:.04},[-2,-1,0,1,2].map((y,i)=>({yaw:y*.09,nod:-.04,hat:.07,wind:i*1.5})))}};

Object.assign(CALM,STORY_CALM);Object.assign(MOODS,STORY_MOODS);
for(const[n,{calm,moods}]of Object.entries(FIGURES))CALM[n]=calm,MOODS[n]=moods;
export const FIRST=['ring','siren','knight','pilot','hood'],STORY=['lid','cap','ticket','harp','hat'];
