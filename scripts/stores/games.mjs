#!/usr/bin/env node
// Brings the achievements, the leaderboards, the challenge and the activity to the stores: docs/achievements.md.
//   games.mjs apple            says what differs between the repo and App Store Connect
//   games.mjs apple --send     writes that and nothing else
//   games.mjs google [id ...]  writes the file for "Import achievements" in the Play Console, of all or of these
import { createHash, sign } from 'node:crypto';
import { existsSync, mkdirSync, readdirSync, readFileSync, writeFileSync } from 'node:fs';
import { join, relative } from 'node:path';
import { fileURLToPath } from 'node:url';
import { crc32 } from 'node:zlib';

const ROOT = fileURLToPath(new URL('../..', import.meta.url));
const LIST = join(ROOT, 'crates/game/achievements.txt');
const WORDS = join(ROOT, 'scripts/stores/words');
const PICTURES = join(ROOT, '.look/stores');
const APP = 'co.dimm.krateron';

// The file of a language, what it is called at Apple, and at Google. Spanish stands for Latin America too, there Apple shows the one of Mexico.
const LANGUAGES = [
  ['en', ['en-US'], ['en-US']],
  ['de', ['de-DE'], ['de-DE']],
  ['es', ['es-ES', 'es-MX'], ['es-ES', 'es-419']],
  ['fr', ['fr-FR'], ['fr-FR']],
  ['id', ['id'], ['id']],
  ['it', ['it'], ['it-IT']],
  ['ja', ['ja'], ['ja-JP']],
  ['ko', ['ko'], ['ko-KR']],
  ['pl', ['pl'], ['pl-PL']],
  ['pt', ['pt-BR'], ['pt-BR']],
  ['ru', ['ru'], ['ru-RU']],
  ['tr', ['tr'], ['tr-TR']],
  ['uk', ['uk'], ['uk']],
  ['zh-Hans', ['zh-Hans'], ['zh-CN']],
  ['zh-Hant', ['zh-Hant'], ['zh-TW']],
];

const WEEK = 7 * 24 * 60 * 60 * 1000;
const A_SUNDAY = Date.UTC(2026, 0, 4, 7);
const nextSunday = () => new Date(A_SUNDAY + Math.ceil((Date.now() - A_SUNDAY) / WEEK) * WEEK).toISOString().replace('.000', '');

// `score` has 200 for each planet of the map: a new galaxy raises it, before it ships.
const BOARDS = [
  { id: 'score', from: 10, to: 4200 },
  { id: 'week', from: 0, to: 150, weekly: true },
];

const stops = [];
const notes = new Set();

// ---- What stands in the repo

function readList() {
  const list = [];
  for (const [at, line] of readFileSync(LIST, 'utf8').split(/\r?\n/).entries()) {
    if (!line.trim() || line.startsWith('#')) continue;
    const [, id, points, steps] = line.match(/^([a-z][a-z0-9]*) (\d+)(?: steps (\d+))?$/) ?? [];
    if (!id) stops.push(`achievements.txt:${at + 1} cannot be read: ${line}`);
    else list.push({ id, points: Number(points), steps: steps && Number(steps) });
  }
  for (const { id, points, steps } of list) {
    if (list.filter((other) => other.id === id).length > 1) stops.push(`${id} stands twice in achievements.txt`);
    if (points < 5 || points > 100 || points % 5) stops.push(`${id} has ${points} points: 5 to 100, in steps of 5`);
    if (steps !== undefined && (steps < 2 || steps > 10000)) stops.push(`${id} has ${steps} steps: Google takes 2 to 10000`);
  }
  const points = list.reduce((sum, one) => sum + one.points, 0);
  if (points > 1000) stops.push(`${points} points in all, Apple allows 1000`);
  if (list.length > 100) stops.push(`${list.length} achievements, Apple allows 100`);
  return list;
}

function readWords(list) {
  const lines = [...list.map(({ id }) => id), 'board.score', 'board.week', 'challenge.week', 'activity.week'];
  for (const file of readdirSync(WORDS)) {
    if (!LANGUAGES.some(([language]) => file === `${language}.txt`)) stops.push(`words/${file}: no store has a name for this language, add it to games.mjs`);
  }
  const words = {};
  for (const [language] of LANGUAGES) {
    const file = join(WORDS, `${language}.txt`);
    const texts = new Map();
    for (const [at, line] of (existsSync(file) ? readFileSync(file, 'utf8') : '').split(/\r?\n/).entries()) {
      if (!line.trim() || line.startsWith('#')) continue;
      const [, name, text] = line.match(/^([\w.]+): (.*\S)$/) ?? [];
      if (!name || texts.has(name)) stops.push(`words/${language}.txt:${at + 1} ${name ? 'stands twice' : 'cannot be read'}: ${line}`);
      else texts.set(name, text);
    }
    const names = new Map();
    for (const line of lines) {
      for (const [part, most] of [['name', 30], ['text', 80]]) {
        const text = texts.get(`${line}.${part}`);
        const letters = [...(text ?? '')].length;
        if (!text) stops.push(`${language}: ${line}.${part} is missing`);
        if (letters > most) stops.push(`${language}: ${line}.${part} has ${letters} letters, ${most} at most`);
        if (!line.includes('.') && /[,"]/.test(text)) stops.push(`${language}: ${line}.${part} has a comma or a quote, Google's import breaks at it`);
      }
      const name = texts.get(`${line}.name`);
      if (line.includes('.') || !name) continue;
      if (names.has(name) && names.get(name) !== line) stops.push(`${language}: ${names.get(name)} and ${line} have the same name, Google wants each once`);
      names.set(name, line);
    }
    words[language] = (line) => ({ name: texts.get(`${line}.name`), text: texts.get(`${line}.text`) });
  }
  return words;
}

// A picture as the store wants it. Its fingerprint is in the name, for Apple tells nothing else of a picture it has.
function picture(store, id, width, height) {
  const file = join(PICTURES, store, `${id}.png`);
  if (!existsSync(file)) return void notes.add(`No picture yet, left out: ${relative(ROOT, file)}`);
  const data = readFileSync(file);
  if (data.toString('latin1', 1, 4) !== 'PNG' || data.readUInt32BE(16) !== width || data.readUInt32BE(20) !== height) {
    return void stops.push(`${relative(ROOT, file)} is no PNG of ${width} x ${height}`);
  }
  if (store === 'apple' && [4, 6].includes(data[25])) return void stops.push(`${relative(ROOT, file)} has transparency, Apple takes none`);
  if (store === 'google' && data.length >= 1e6) return void stops.push(`${relative(ROOT, file)} has 1 MB or more, Google takes less`);
  return { data, name: `${id}-${createHash('md5').update(data).digest('hex').slice(0, 8)}.png` };
}

function halt() {
  if (!stops.length) return;
  for (const stop of new Set(stops)) console.error(`STOP  ${stop}`);
  console.error('Nothing was written.');
  process.exit(1);
}

// ---- Apple

let token;
let signedAt = 0;
function bearer() {
  if (Date.now() - signedAt < 10 * 60 * 1000) return token;
  const now = Math.floor(Date.now() / 1000);
  const encode = (value) => Buffer.from(JSON.stringify(value)).toString('base64url');
  const head = encode({ alg: 'ES256', kid: process.env.ASC_KEY_ID, typ: 'JWT' });
  const body = encode({ iss: process.env.ASC_ISSUER_ID, iat: now, exp: now + 15 * 60, aud: 'appstoreconnect-v1' });
  const signature = sign('sha256', Buffer.from(`${head}.${body}`), { key: process.env.ASC_KEY, dsaEncoding: 'ieee-p1363' });
  signedAt = Date.now();
  token = `${head}.${body}.${signature.toString('base64url')}`;
  return token;
}

async function call(method, path, data, more) {
  const answer = await fetch(new URL(path, 'https://api.appstoreconnect.apple.com'), {
    method,
    headers: { authorization: `Bearer ${bearer()}`, ...(data && { 'content-type': 'application/json' }) },
    body: data && JSON.stringify({ data, ...more }),
  });
  const text = await answer.text();
  if (answer.ok) return text ? JSON.parse(text) : {};
  if (answer.status === 404 && method === 'GET') return {};
  const why = answer.status === 429 ? "Apple's limit for one hour is used up" : text.slice(0, 1000);
  throw new Error(`${method} ${path}: ${answer.status} ${why}\nAsk again later: it goes on where it stopped.`);
}

async function all(path) {
  const found = { data: [], included: [] };
  for (let next = path; next; ) {
    const page = await call('GET', next);
    found.data.push(...(page.data ?? []));
    found.included.push(...(page.included ?? []));
    next = page.links?.next;
  }
  return found;
}

const ref = (type, id) => ({ data: { type, id } });

// Achievements and leaderboards have their versions in v2 and a picture for each language, the other two in v1 and one for all.
const KINDS = {
  achievement: { type: 'gameCenterAchievements', one: 'gameCenterAchievement', api: '/v2', list: 'gameCenterAchievementsV2', include: 'versions' },
  leaderboard: { type: 'gameCenterLeaderboards', one: 'gameCenterLeaderboard', api: '/v2', list: 'gameCenterLeaderboardsV2', include: 'versions,activity' },
  challenge: { type: 'gameCenterChallenges', one: 'gameCenterChallenge', api: '/v1', list: 'gameCenterChallenges', include: 'versions,leaderboardV2' },
  activity: { type: 'gameCenterActivities', one: 'gameCenterActivity', api: '/v1', list: 'gameCenterActivities', include: 'versions' },
};

const OPEN = ['PREPARE_FOR_SUBMISSION', 'REJECTED', 'DEVELOPER_REJECTED'];
const LIVE = ['ACCEPTED', 'PENDING_RELEASE', 'LIVE', 'REPLACED_WITH_NEW_VERSION'];

function wanted(list) {
  const achievements = list.map(({ id, points }) => ({
    kind: 'achievement', id, line: id, picture: picture('apple', id, 1024, 1024),
    attributes: { referenceName: id, points, showBeforeEarned: true, repeatable: false },
  }));
  const boards = BOARDS.map(({ id, from, to, weekly }) => ({
    kind: 'leaderboard', id, line: `board.${id}`, picture: picture('apple', `board.${id}`, 1024, 1024),
    attributes: {
      referenceName: id, defaultFormatter: 'INTEGER', scoreSortType: 'DESC', submissionType: 'BEST_SCORE', visibility: 'SHOW_FOR_ALL',
      scoreRangeStart: String(from), scoreRangeEnd: String(to),
      ...(weekly && { recurrenceStartDate: nextSunday(), recurrenceDuration: 'PT168H', recurrenceRule: 'FREQ=DAILY;INTERVAL=7' }),
    },
  }));
  const wide = picture('apple', 'week', 3840, 2160);
  return [
    ...achievements,
    ...boards,
    { kind: 'challenge', id: 'week', line: 'challenge.week', picture: wide, attributes: { referenceName: 'week', challengeType: 'LEADERBOARD', repeatable: true } },
    { kind: 'activity', id: 'week', line: 'activity.week', picture: wide, attributes: { referenceName: 'week', playStyle: 'ASYNCHRONOUS', supportsPartyCode: false } },
  ];
}

// Apple may say the same week in other words.
const MINUTES = { W: 10080, D: 1440, H: 60, M: 1, WEEKLY: 10080, DAILY: 1440, HOURLY: 60, MINUTELY: 1 };
const lasts = (text) => [...String(text).matchAll(/(\d+)([WDHM])/g)].reduce((sum, [, count, unit]) => sum + count * MINUTES[unit], 0);
const returns = (text) => MINUTES[/FREQ=(\w+)/.exec(text)?.[1]] * (/INTERVAL=(\d+)/.exec(text)?.[1] ?? 1);
const SAME = {
  scoreRangeStart: (a, b) => a != null && Number(a) === Number(b),
  scoreRangeEnd: (a, b) => a != null && Number(a) === Number(b),
  recurrenceStartDate: (a) => (Date.parse(a) - A_SUNDAY) % WEEK === 0,
  recurrenceDuration: (a, b) => lasts(a) === lasts(b),
  recurrenceRule: (a, b) => returns(a) === returns(b),
};
const differing = (there, here) => Object.fromEntries(Object.entries(here).filter(([key, value]) => !(SAME[key] ?? Object.is)(there[key], value)));
const told = (there, changes) => Object.entries(changes).map(([key, value]) => `${key} "${there[key] ?? ''}" -> "${value}"`).join(', ');

async function upload(kind, to, file, old) {
  const { one, api } = KINDS[kind];
  const type = `${one}Images`;
  if (old) await call('DELETE', `${api}/${type}/${old.id}`);
  const made = await call('POST', `${api}/${type}`, { type, attributes: { fileName: file.name, fileSize: file.data.length }, relationships: to });
  for (const { method, url, offset, length, requestHeaders } of made.data.attributes.uploadOperations) {
    const headers = Object.fromEntries(requestHeaders.map(({ name, value }) => [name, value]));
    const answer = await fetch(url, { method, headers, body: file.data.subarray(offset, offset + length) });
    if (!answer.ok) throw new Error(`The picture ${file.name} did not arrive: ${answer.status}`);
  }
  await call('PATCH', `${api}/${type}/${made.data.id}`, { type, id: made.data.id, attributes: { uploaded: true } });
}

const arrived = (image, file) => image?.attributes.fileName === file.name && ['UPLOAD_COMPLETE', 'COMPLETE'].includes(image.attributes.assetDeliveryState?.state);

// What a version lacks, each with what mends it.
async function compare(item, version, words) {
  const { one, api } = KINDS[item.kind];
  const type = `${one}Localizations`;
  const forAll = api === '/v1';
  const changes = [];
  const there = await all(`${api}/${one}Versions/${version}/localizations?include=image&limit=50`);
  for (const [language, locales] of LANGUAGES) {
    const { name, text } = words[language](item.line);
    const here = item.kind === 'achievement' ? { name, beforeEarnedDescription: text, afterEarnedDescription: text } : { name, description: text };
    for (const locale of locales) {
      const old = there.data.find(({ attributes }) => attributes.locale === locale);
      let id = old?.id;
      const fields = differing(old?.attributes ?? {}, here);
      if (!old) {
        changes.push({
          say: `${locale} is missing`,
          run: async () => {
            const made = await call('POST', `${api}/${type}`, { type, attributes: { locale, ...here }, relationships: { version: ref(`${one}Versions`, version) } });
            id = made.data.id;
          },
        });
      } else if (Object.keys(fields).length) {
        changes.push({ say: `${locale} ${told(old.attributes, fields)}`, run: () => call('PATCH', `${api}/${type}/${id}`, { type, id, attributes: fields }) });
      }
      const image = there.included.find((other) => other.type === `${one}Images` && other.id === old?.relationships?.image?.data?.id);
      if (!forAll && item.picture && !arrived(image, item.picture)) {
        changes.push({ say: `${locale} picture`, run: () => upload(item.kind, { localization: ref(type, id) }, item.picture, image) });
      }
    }
  }
  if (forAll && item.picture) {
    const image = (await call('GET', `${api}/${one}Versions/${version}/defaultImage`)).data;
    if (!arrived(image, item.picture)) changes.push({ say: 'picture', run: () => upload(item.kind, { version: ref(`${one}Versions`, version) }, item.picture, image) });
  }
  return changes;
}

const fill = async (item, version, words) => {
  for (const { run } of await compare(item, version, words)) await run();
};

// Reads App Store Connect and gives back what differs. Writes nothing by itself.
async function differences(items, words) {
  const app = (await all(`/v1/apps?filter[bundleId]=${APP}&limit=200`)).data.find(({ attributes }) => attributes.bundleId === APP);
  if (!app) throw new Error(`The key sees no app ${APP}`);
  const center = (await call('GET', `/v1/apps/${app.id}/gameCenterDetail?include=defaultLeaderboardV2`)).data;
  let detail = center?.id;
  const changes = [];
  if (!detail) {
    changes.push({
      say: 'Game Center is not on for the app',
      run: async () => {
        const type = 'gameCenterDetails';
        detail = (await call('POST', `/v1/${type}`, { type, relationships: { app: ref('apps', app.id) } })).data.id;
      },
    });
  }

  const ids = {};
  const found = {};
  for (const [kind, { type, one, api, list, include }] of Object.entries(KINDS)) {
    ids[kind] = {};
    found[kind] = {};
    const there = detail ? await all(`/v1/gameCenterDetails/${detail}/${list}?include=${include}&limit=200&limit[versions]=50`) : { data: [], included: [] };
    for (const thing of there.data) {
      const { vendorIdentifier: id, archived } = thing.attributes;
      const versions = there.included
        .filter((other) => other.type === `${one}Versions` && thing.relationships.versions.data?.some((version) => version.id === other.id))
        .sort((a, b) => b.attributes.version - a.attributes.version);
      ids[kind][id] = thing.id;
      found[kind][id] = { ...thing, versions, live: versions.some(({ attributes }) => LIVE.includes(attributes.state)) };
      if (archived || items.some((item) => item.kind === kind && item.id === id)) continue;
      if (found[kind][id].live) stops.push(`${kind} ${id} is live and not in the repo. An id stays for good, only archiving takes it away`);
      else notes.add(`${kind} ${id} stands only in App Store Connect and is not live. Nobody needs it: delete it there`);
    }

    for (const item of items.filter((one) => one.kind === kind)) {
      const label = `${kind} ${item.id}`;
      const old = found[kind][item.id];
      if (!old) {
        changes.push({
          say: `${label} is missing`,
          run: async () => {
            const made = await call('POST', `${api}/${type}`, {
              type,
              attributes: { vendorIdentifier: item.id, ...item.attributes },
              relationships: {
                gameCenterDetail: ref('gameCenterDetails', detail),
                versions: { data: [{ type: `${one}Versions`, id: '${version}' }] },
                ...(kind === 'challenge' && { leaderboardV2: ref('gameCenterLeaderboards', ids.leaderboard[item.id]) }),
              },
            }, { included: [{ type: `${one}Versions`, id: '${version}' }] });
            ids[kind][item.id] = made.data.id;
            const version = (await all(`${api}/${type}/${made.data.id}/versions`)).data[0].id;
            await fill(item, version, words);
          },
        });
        continue;
      }
      const attributes = differing(old.attributes, item.attributes);
      if (old.attributes.archived) attributes.archived = false;
      if (old.live && 'points' in attributes) stops.push(`${label} is live with ${old.attributes.points} points, the repo says ${attributes.points}. Points stay for good`);
      if (old.live && (Number(attributes.scoreRangeStart) > Number(old.attributes.scoreRangeStart) || Number(attributes.scoreRangeEnd) < Number(old.attributes.scoreRangeEnd))) {
        stops.push(`${label} is live to ${old.attributes.scoreRangeEnd}, the repo has less room. Apple would delete the scores outside of it`);
      }
      if (Object.keys(attributes).length) {
        changes.push({ say: `${label} ${told(old.attributes, attributes)}`, run: () => call('PATCH', `${api}/${type}/${old.id}`, { type, id: old.id, attributes }) });
      }

      const newest = old.versions[0];
      const state = newest?.attributes.state;
      const lacks = newest ? await compare(item, newest.id, words) : [{ say: 'has no version' }];
      if (!lacks.length) continue;
      if (OPEN.includes(state)) {
        changes.push(...lacks.map(({ say, run }) => ({ say: `${label} ${say}`, run })));
        continue;
      }
      if (newest && !LIVE.includes(state)) stops.push(`${label} differs and is with the review, ${state}. Wait, or take it out there`);
      const create = async () => {
        const made = await call('POST', `${api}/${one}Versions`, { type: `${one}Versions`, relationships: { [kind]: ref(type, old.id) } });
        await fill(item, made.data.id, words);
      };
      changes.push(...lacks.map(({ say }, at) => ({ say: `${label} ${say}${at ? '' : ', in a new version'}`, run: at ? undefined : create })));
    }
  }

  // Apple drops the leaderboard without a word when the challenge is made or changed: only this address takes it.
  if (!ids.challenge.week || found.challenge.week?.relationships.leaderboardV2?.data?.id !== ids.leaderboard.week) {
    changes.push({ say: 'challenge week does not stand on the leaderboard week', run: () => call('PATCH', `/v1/gameCenterChallenges/${ids.challenge.week}/relationships/leaderboardV2`, { type: 'gameCenterLeaderboards', id: ids.leaderboard.week }) });
  }
  if (!ids.activity.week || found.leaderboard.week?.relationships.activity?.data?.id !== ids.activity.week) {
    changes.push({ say: 'activity week does not lead to the leaderboard week', run: () => call('PATCH', `/v2/gameCenterLeaderboards/${ids.leaderboard.week}/relationships/activity`, { type: 'gameCenterActivities', id: ids.activity.week }) });
  }
  if (!ids.leaderboard.score || center?.relationships?.defaultLeaderboardV2?.data?.id !== ids.leaderboard.score) {
    const type = 'gameCenterDetails';
    changes.push({ say: 'score is not the default leaderboard', run: () => call('PATCH', `/v1/${type}/${detail}`, { type, id: detail, relationships: { defaultLeaderboardV2: ref('gameCenterLeaderboards', ids.leaderboard.score) } }) });
  }
  // Whatever is not ours keeps its place behind ours: what this list leaves out could fall out of Game Center.
  const order = () => `/v1/gameCenterDetails/${detail}/relationships/gameCenterAchievementsV2`;
  const ours = items.filter(({ kind }) => kind === 'achievement');
  const standing = detail ? (await all(`${order()}?limit=200`)).data.map(({ id }) => id) : [];
  const places = ours.map(({ id }) => standing.indexOf(ids.achievement[id]));
  if (places.some((place, at) => place < 0 || place < places[at - 1])) {
    changes.push({
      say: 'the achievements stand in another order',
      run: () => {
        const sorted = ours.map(({ id }) => ids.achievement[id]);
        return call('PATCH', order(), [...sorted, ...standing.filter((id) => !sorted.includes(id))].map((id) => ({ type: 'gameCenterAchievements', id })));
      },
    });
  }
  return changes;
}

async function apple(list, words, send) {
  for (const name of ['ASC_KEY', 'ASC_KEY_ID', 'ASC_ISSUER_ID']) if (!process.env[name]) stops.push(`${name} is not set`);
  const items = wanted(list);
  halt();
  const changes = await differences(items, words);
  for (const { say } of changes) console.log(say);
  for (const note of notes) console.log(note);
  halt();
  if (!changes.length) return console.log('Nothing differs.');
  if (!send) return console.log(`${changes.length} differ. --send writes them.`);
  for (const [at, { say, run }] of changes.entries()) {
    await run?.();
    console.log(`${at + 1} of ${changes.length} sent: ${say}`);
  }
  const left = await differences(items, words);
  for (const { say } of left) console.log(`STILL  ${say}`);
  console.log(left.length ? `${left.length} still differ.` : 'Read again: nothing differs.');
  if (left.length) process.exitCode = 1;
}

// ---- Google

// A zip without packing: pictures would not get smaller by it, and Node has no zip of its own.
function zip(files) {
  const parts = [];
  const index = [];
  let at = 0;
  for (const [name, data] of files) {
    const title = Buffer.from(name);
    const head = Buffer.alloc(26);
    head.writeUInt16LE(20, 0);
    head.writeUInt16LE(0x0800, 2);
    head.writeUInt16LE(0x21, 8);
    head.writeUInt32LE(crc32(data), 10);
    head.writeUInt32LE(data.length, 14);
    head.writeUInt32LE(data.length, 18);
    head.writeUInt16LE(title.length, 22);
    const place = Buffer.alloc(14);
    place.writeUInt32LE(at, 10);
    parts.push(Buffer.from('PK\x03\x04'), head, title, data);
    index.push(Buffer.concat([Buffer.from('PK\x01\x02\x14\x00'), head, place, title]));
    at += 30 + title.length + data.length;
  }
  const list = Buffer.concat(index);
  const end = Buffer.alloc(18);
  end.writeUInt16LE(files.length, 4);
  end.writeUInt16LE(files.length, 6);
  end.writeUInt32LE(list.length, 8);
  end.writeUInt32LE(at, 12);
  return Buffer.concat([...parts, list, Buffer.from('PK\x05\x06'), end]);
}

function google(list, words, only) {
  for (const id of only) if (!list.some((one) => one.id === id)) stops.push(`${id} is not in achievements.txt`);
  const metadata = [];
  const localizations = [];
  const icons = [];
  const files = [];
  for (const [at, { id, points, steps }] of list.entries()) {
    if (only.length && !only.includes(id)) continue;
    const { name, text } = words.en(id);
    metadata.push([name, text, steps ? 'True' : 'False', steps ?? '', 'Revealed', points, at + 1]);
    for (const [language, , locales] of LANGUAGES.slice(1)) {
      const here = words[language](id);
      for (const locale of locales) localizations.push([name, here.name, here.text, locale]);
    }
    const icon = picture('google', id, 512, 512);
    if (!icon) continue;
    icons.push([name, `${id}.png`]);
    files.push([`${id}.png`, icon.data]);
  }
  const boards = BOARDS.flatMap(({ id, from, to }, at) => [
    `${id}: numbers without decimals, larger is better, limits ${from} to ${to}, list order ${at + 1}`,
    ...LANGUAGES.map(([language, , locales]) => `  ${locales.join(', ')}  ${words[language](`board.${id}`).name}`),
  ]);
  for (const { id } of BOARDS) picture('google', `board.${id}`, 512, 512);
  halt();
  const csv = (rows) => Buffer.from(rows.map((row) => `${row.join(',')}\n`).join(''));
  const archive = zip([
    ['AchievementsMetadata.csv', csv(metadata)],
    ['AchievementsLocalizations.csv', csv(localizations)],
    ...(icons.length ? [['AchievementsIconsMappings.csv', csv(icons)]] : []),
    ...files,
  ]);
  mkdirSync(PICTURES, { recursive: true });
  writeFileSync(join(PICTURES, 'google.zip'), archive);
  writeFileSync(join(PICTURES, 'google-leaderboards.txt'), `${boards.join('\n')}\n`);
  for (const note of notes) console.log(note);
  console.log(`.look/stores/google.zip: ${metadata.length} achievements, ${LANGUAGES.length} languages, ${icons.length} pictures`);
  console.log('.look/stores/google-leaderboards.txt: to type in by hand');
}

const [store, ...rest] = process.argv.slice(2);
const flags = rest.filter((word) => word.startsWith('-'));
if (!['apple', 'google'].includes(store) || flags.some((flag) => store !== 'apple' || flag !== '--send') || (store === 'apple' && rest.length > flags.length)) {
  console.error('games.mjs apple [--send] | games.mjs google [id ...]');
  process.exit(2);
}
const list = readList();
const words = readWords(list);
if (store === 'google') google(list, words, rest);
else await apple(list, words, flags.length > 0).catch((error) => { console.error(error.message); process.exitCode = 1; });
