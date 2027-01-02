// The texts of both stores, for page.mjs and play.mjs: docs/app-store.md, docs/google-play.md.
import { readFileSync } from 'node:fs';

const read = (path) => readFileSync(new URL(`../../${path}`, import.meta.url), 'utf8').replace(/\r/g, '');
const LEVELS = 'crates/rules/levels';
const PLACE = /\{(\w+)\}/g;

// A store refuses a text that names the other one.
export const APPLE = /Apple|App Store|Game Center|iCloud|iPhone|iPad|iOS/;
export const GOOGLE = /Google|Android|\bPlay\b/;

// What the map holds today. A cloud is what the player calls a galaxy, and a galaxy there is his solar system.
function counts() {
  const words = read(`${LEVELS}/map.txt`).split('\n').map((line) => line.split(' '));
  const named = (kind) => words.filter(([first]) => first === kind).map(([, name]) => name);
  const systems = named('galaxy');
  const planets = systems.flatMap((name) => read(`${LEVELS}/${name}.txt`).match(/^level \d+$/gm) ?? []);
  return { galaxies: named('cloud').length, systems: systems.length, planets: planets.length };
}

// The page in one language, with the counts of the map in their places.
export function page(path, wrong) {
  const text = read(path).trim();
  const count = counts();
  const said = [...text.matchAll(PLACE)].map(([, place]) => place).sort().join();
  if (said !== Object.keys(count).sort().join()) wrong.push(`${path}: galaxies, systems and planets have to stand there once each, and no other place`);
  return text.replace(PLACE, (place, name) => count[name] ?? place);
}

// What is new, by language. Both stores take the same lines.
export function news(version, languages, wrong) {
  const lines = read('scripts/stores/new.txt').split('\n').filter((line) => line && !line.startsWith('#'));
  const said = Object.fromEntries(lines.map((line) => line.split(/: (.*)/)));
  const add = (why) => wrong.push(`scripts/stores/new.txt: ${why}`);
  if (version && said.version !== version) add(`it tells of ${said.version}, not of ${version}`);
  for (const language of languages) {
    if (!said[language]) add(`${language} is missing`);
    else if ([...said[language]].length > 500) add(`${language} has more than 500 letters`);
    else if (APPLE.test(said[language]) || GOOGLE.test(said[language])) add(`${language} names a store or system`);
  }
  return said;
}
