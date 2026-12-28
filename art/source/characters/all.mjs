// stills and poses again: poses.json, look/, index.html. node all.mjs
import {spawn} from 'child_process';
const run=a=>new Promise((ok,no)=>spawn(process.execPath,a,{stdio:'inherit',cwd:import.meta.dirname}).on('exit',c=>c?no(new Error(a.join(' '))):ok()));
await Promise.all([run(['bake.mjs','poses']),run(['look.mjs'])]);await run(['build.mjs']);
