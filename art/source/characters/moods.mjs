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
