#!/usr/bin/env node
// Brings a bundle to the closed test on Google Play, with what is new in all languages: docs/google-play.md.
//   play.mjs news <version>                     stops if new.txt is not whole or tells of another version
//   play.mjs page                               the texts of the page as one file for "Import a file", in .look/stores
//   play.mjs <bundle> <build> <name> [--send]   without --send Google checks all of it, and nothing changes
// GOOGLE_TOKEN is a token for the Google Play Developer API.
import { mkdirSync, readFileSync, writeFileSync } from 'node:fs';
import { APPLE, news, page } from './texts.mjs';

const API = process.env.PLAY_API ?? 'https://androidpublisher.googleapis.com';
const EDITS = 'androidpublisher/v3/applications/co.dimm.krateron/edits';
const TRACK = 'alpha'; // Google's name for the closed test

// What Google calls them. Spanish stands for Latin America too.
const LANGUAGES = {
  en: ['en-US'], de: ['de-DE'], es: ['es-ES', 'es-419'], fr: ['fr-FR'], id: ['id'], it: ['it-IT'], ja: ['ja-JP'], ko: ['ko-KR'],
  pl: ['pl-PL'], pt: ['pt-BR'], ru: ['ru-RU'], tr: ['tr-TR'], uk: ['uk'], 'zh-Hans': ['zh-CN'], 'zh-Hant': ['zh-TW'],
};

function stop(why) {
  console.error(`::error::${why}`);
  process.exit(1);
}

function notes(version) {
  const wrong = [];
  const said = news(version, Object.keys(LANGUAGES), wrong);
  if (wrong.length) stop(wrong.join(', '));
  return Object.entries(LANGUAGES).flatMap(([from, codes]) => codes.map((language) => ({ language, text: said[from] })));
}

// The console takes the texts of all languages in one file: docs/google-play.md.
function texts() {
  const wrong = [];
  const all = Object.entries(LANGUAGES).flatMap(([from, codes]) => {
    const file = `docs/google-play/${from}.txt`;
    const [short, full] = page(file, wrong).split(/\n\n(.*)/s);
    if ([...short].length > 80 || [...full].length > 4000) wrong.push(`${file}: 80 letters at most, then 4000`);
    if (APPLE.test(short + full)) wrong.push(`${file} names another store or system`);
    return codes.map((code) => [code, { app_name: 'Krateron', short_description: short, full_description: full }]);
  });
  if (wrong.length) stop(wrong.join(', '));
  const folder = new URL('../../.look/stores/', import.meta.url);
  mkdirSync(folder, { recursive: true });
  writeFileSync(new URL('google-play.json', folder), JSON.stringify(Object.fromEntries(all), null, 2));
  console.log(`.look/stores/google-play.json: ${all.length} languages`);
}

async function call(method, path, body, type = 'application/json') {
  const headers = { authorization: `Bearer ${process.env.GOOGLE_TOKEN}`, ...(body && { 'content-type': type }) };
  const answer = await fetch(`${API}/${path}`, { method, headers, body });
  const text = await answer.text();
  if (!answer.ok) throw new Error(`${method} ${path}: ${answer.status} ${text.replace(/\s+/g, ' ')}`);
  return text ? JSON.parse(text) : {};
}

async function bring(bundle, build, name, send) {
  const releaseNotes = notes();
  const edit = `${EDITS}/${(await call('POST', EDITS)).id}`;

  const { bundles = [] } = await call('GET', `${edit}/bundles`);
  if (bundles.some(({ versionCode }) => versionCode === build)) {
    console.log(`Google Play has build ${build} already`);
  } else {
    const { versionCode } = await call('POST', `upload/${edit}/bundles?uploadType=media`, readFileSync(bundle), 'application/octet-stream');
    if (versionCode !== build) throw new Error(`The bundle is build ${versionCode}, not ${build}`);
  }

  const end = async (status) => {
    const release = { name, versionCodes: [`${build}`], status, releaseNotes };
    await call('PUT', `${edit}/tracks/${TRACK}`, JSON.stringify({ track: TRACK, releases: [release] }));
    await call('POST', `${edit}:${send ? 'commit' : 'validate'}`);
    return status;
  };
  // Until Google has reviewed the app once, it takes a draft only, and a person sends that in the Play Console.
  const status = await end('completed').catch((error) => {
    if (!/draft app/i.test(error.message)) throw error;
    return end('draft');
  });

  if (!send) await call('DELETE', edit);
  const draft = status === 'draft' ? ', as a draft: send it in the Play Console' : '';
  console.log(`::notice::${name}, build ${build}: ${send ? 'in the closed test' : 'Google would take it'}${draft}`);
}

const [first, build, name, flag] = process.argv.slice(2);
if (first === 'news') notes(build);
else if (first === 'page') texts();
else await bring(first, Number(build), name, flag === '--send').catch((error) => stop(error.message));
