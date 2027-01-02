// Every figure after the first ten has files of its own in figures/: <name>.mjs with its solid and its moods, <name>.json with its poses. No list names them, so several can be made side by side
import fs from 'fs';
const names=fs.readdirSync(new URL('figures/',import.meta.url)).filter(f=>f.endsWith('.mjs')).map(f=>f.slice(0,-4));
export const FIGURES=Object.fromEntries(await Promise.all(names.map(async n=>[n,await import('./figures/'+n+'.mjs')])));
