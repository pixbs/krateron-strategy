#!/usr/bin/env node
// Fills the page of a version in the App Store and sends it to the review: docs/app-store.md.
//   page.mjs                       says how all versions, builds and reviews stand
//   page.mjs <version>             says what differs between the repo and App Store Connect
//   page.mjs <version> --check     looks at texts and pictures in the repo only, and needs no key
//   page.mjs <version> --send      writes that and nothing else
//   page.mjs <version> --review    sends the version and what is new of Game Center to the review, if nothing differs
//   page.mjs <version> --withdraw  takes out what is with the review
import { execFileSync } from 'node:child_process';
import { createHash } from 'node:crypto';
import { existsSync, readdirSync, readFileSync } from 'node:fs';
import { join, relative } from 'node:path';
import { fileURLToPath } from 'node:url';
import { all, call, missing, ref, upload } from './apple.mjs';
import { GOOGLE, news, page } from './texts.mjs';

const ROOT = fileURLToPath(new URL('../..', import.meta.url));
const TEXTS = join(ROOT, 'docs/app-store');
const PICTURES = join(ROOT, '.look/stores/page');
const APP = 'co.dimm.krateron';
const SITE = 'https://krateron.com';
// The answers on age that are not "none": docs/app-store.md.
const AGE = { contests: 'FREQUENT', gunsOrOtherWeapons: 'INFREQUENT', violenceCartoonOrFantasy: 'INFREQUENT' };
// Languages that Apple calls by another name than their file. Spanish stands for Latin America too.
const LOCALES = { en: ['en-US'], de: ['de-DE'], es: ['es-ES', 'es-MX'], fr: ['fr-FR'], pt: ['pt-BR'] };
const MOST = { subtitle: 30, keywords: 100, promotion: 170, description: 4000 };

const OPEN = ['PREPARE_FOR_SUBMISSION', 'DEVELOPER_REJECTED', 'REJECTED', 'METADATA_REJECTED', 'INVALID_BINARY'];
const DONE = ['READY_FOR_DISTRIBUTION', 'REPLACED_WITH_NEW_VERSION'];
const GAME_CENTER = [
  ['/v2', 'gameCenterAchievements', 'gameCenterAchievementsV2', 'gameCenterAchievementVersion'],
  ['/v2', 'gameCenterLeaderboards', 'gameCenterLeaderboardsV2', 'gameCenterLeaderboardVersion'],
  ['/v1', 'gameCenterChallenges', 'gameCenterChallenges', 'gameCenterChallengeVersion'],
  ['/v1', 'gameCenterActivities', 'gameCenterActivities', 'gameCenterActivityVersion'],
];

function stop(...why) {
  for (const one of why) console.error(`STOP  ${one}`);
  process.exit(1);
}

// ---- What stands in the repo

function readTexts(version) {
  const wrong = [];
  const texts = {};
  for (const file of readdirSync(TEXTS).filter((name) => name.endsWith('.txt') && name !== 'review.txt')) {
    const [head, ...body] = page(`docs/app-store/${file}`, wrong).split('\n\n');
    const text = { ...Object.fromEntries(head.split('\n').map((line) => line.split(/: (.*)/))), description: body.join('\n\n').trim() };
    for (const [part, most] of Object.entries(MOST)) if ([...(text[part] ?? '')].length > most) wrong.push(`${file}: ${part} has more than ${most} letters`);
    if (!text.promotion || !text.description) wrong.push(`${file}: promotion or description is missing`);
    if (GOOGLE.test(Object.values(text).join(' '))) wrong.push(`${file} names another store or system, Apple refuses it`);
    texts[file.slice(0, -4)] = text;
  }
  const said = news(version, Object.keys(texts), wrong);
  for (const [language, text] of Object.entries(texts)) Object.assign(text, { keywords: text.keywords ?? texts.en.keywords, news: said[language] });
  if (wrong.length) stop(...wrong);
  return Object.entries(texts).flatMap(([language, text]) => (LOCALES[language] ?? [language]).map((locale) => ({ language, locale, ...text })));
}

// The pictures of a language by Apple's name for the screen, in the order of their names.
function readPictures(language) {
  const folder = join(PICTURES, language);
  if (!existsSync(folder)) stop(`${relative(ROOT, folder)} is not there: cargo x pictures page`);
  return readdirSync(folder).map((type) => [type, readdirSync(join(folder, type)).sort().map((name) => {
    const data = readFileSync(join(folder, type, name));
    return { name, data, sum: createHash('md5').update(data).digest('hex') };
  })]);
}

// ---- Apple

const differing = (there, here) => Object.fromEntries(Object.entries(here).filter(([key, value]) => value !== undefined && there?.[key] !== value));
const patch = (type, id, attributes) => call('PATCH', `/v1/${type}/${id}`, { type, id, attributes });

async function krateron() {
  const app = (await all(`/v1/apps?filter[bundleId]=${APP}&limit=200`)).data.find(({ attributes }) => attributes.bundleId === APP)?.id;
  return app ?? stop(`The key sees no app ${APP}`);
}

async function stand() {
  const app = await krateron();
  const versions = (await all(`/v1/apps/${app}/appStoreVersions?filter[platform]=IOS&limit=50`)).data;
  const open = versions.find(({ attributes }) => !DONE.includes(attributes.appVersionState));
  return { app, open, state: open?.attributes.appVersionState, first: versions.every((one) => one === open) };
}

// Reads App Store Connect and gives back what differs, each with what mends it. Writes nothing by itself.
async function differences(version, texts, { app, open, first }) {
  if (!open) {
    const relationships = { app: ref('apps', app) };
    const attributes = { platform: 'IOS', versionString: version, releaseType: 'AFTER_APPROVAL' };
    return [{ say: `version ${version} is missing, the rest is compared once it is there`, run: () => call('POST', '/v1/appStoreVersions', { type: 'appStoreVersions', attributes, relationships }) }];
  }
  const { id } = open;
  const here = `/v1/appStoreVersions/${id}`;
  const changes = [];
  const add = (say, run) => changes.push({ say, run });
  const named = open.attributes.versionString;
  if (named !== version) add(`version ${named} -> ${version}`, () => patch('appStoreVersions', id, { versionString: version }));

  const number = execFileSync('git', ['-C', ROOT, 'rev-list', '--count', `v${version}`], { encoding: 'utf8' }).trim();
  const build = (await all(`/v1/builds?filter[app]=${app}&filter[version]=${number}&filter[preReleaseVersion.version]=${version}`)).data[0];
  if (build?.attributes.processingState !== 'VALID') stop(`Build ${number} of ${version} is not ready at Apple`);
  const chosen = (await call('GET', `${here}/build`)).data;
  if (chosen?.id !== build.id) add(`build ${chosen?.attributes.version ?? 'none'} -> ${number}`, () => call('PATCH', `${here}/relationships/build`, { type: 'builds', id: build.id }));

  const infos = (await all(`/v1/apps/${app}/appInfos`)).data;
  const info = infos.find(({ attributes }) => !DONE.includes(attributes.state)) ?? infos[0];
  const names = (await all(`/v1/appInfos/${info.id}/appInfoLocalizations?limit=50`)).data;
  const pages = (await all(`${here}/appStoreVersionLocalizations?limit=50`)).data;
  for (const { language, locale, subtitle, keywords, promotion, description, news } of texts) {
    const page = pages.find(({ attributes }) => attributes.locale === locale);
    const wanted = { description, keywords, promotionalText: promotion, marketingUrl: SITE, supportUrl: `${SITE}/support`, whatsNew: first ? undefined : news }; // Apple refuses it for the first version of an app
    if (!page) {
      const type = 'appStoreVersionLocalizations';
      add(`${locale} is missing, its pictures are compared once it is there`, () => call('POST', `/v1/${type}`, { type, attributes: { locale, ...wanted }, relationships: { appStoreVersion: ref('appStoreVersions', id) } }));
      continue;
    }
    const fields = differing(page.attributes, wanted);
    if (Object.keys(fields).length) add(`${locale} ${Object.keys(fields).join(', ')}`, () => patch('appStoreVersionLocalizations', page.id, fields));

    const name = names.find(({ attributes }) => attributes.locale === locale);
    const title = differing(name?.attributes, { name: 'Krateron', subtitle, privacyPolicyUrl: `${SITE}/privacy` });
    const type = 'appInfoLocalizations';
    if (!name) add(`${locale} has no name`, () => call('POST', `/v1/${type}`, { type, attributes: { locale, ...title }, relationships: { appInfo: ref('appInfos', info.id) } }));
    else if (Object.keys(title).length) add(`${locale} ${Object.keys(title).join(', ')}`, () => patch(type, name.id, title));

    const sets = await all(`/v1/appStoreVersionLocalizations/${page.id}/appScreenshotSets?limit=50&include=appScreenshots&limit[appScreenshots]=10`);
    for (const [screen, files] of readPictures(language)) {
      const set = sets.data.find(({ attributes }) => attributes.screenshotDisplayType === screen);
      const old = (set?.relationships.appScreenshots.data ?? []).map((one) => sets.included.find((other) => other.id === one.id));
      const same = ({ sum }, at) => old[at]?.attributes.sourceFileChecksum === sum && old[at].attributes.assetDeliveryState?.state === 'COMPLETE';
      if (old.length === files.length && files.every(same)) continue;
      add(`${locale} pictures ${screen}: ${old.length} there, ${files.length} here`, () => replace(page.id, screen, set?.id, old, files));
    }
  }

  const review = (await call('GET', `${here}/appStoreReviewDetail`)).data;
  const notes = readFileSync(join(TEXTS, 'review.txt'), 'utf8').trim();
  if (!review?.attributes.contactEmail) stop('The review has nobody to ask. Type the contact in App Store Connect, it does not belong into the repo');
  if (review.attributes.notes?.trim() !== notes) add('notes for the review', () => patch('appStoreReviewDetails', review.id, { notes }));

  const age = (await call('GET', `/v1/appInfos/${info.id}/ageRatingDeclaration`)).data;
  const answers = differing(age.attributes, AGE);
  if (Object.keys(answers).length) add(`age ${Object.keys(answers).join(', ')}`, () => patch('ageRatingDeclarations', age.id, answers));

  const center = (await call('GET', `${here}/gameCenterAppVersion`)).data;
  if (!center?.attributes.enabled) {
    add('Game Center is not on for the version', async () => {
      const type = 'gameCenterAppVersions';
      const made = center ?? (await call('POST', `/v1/${type}`, { type, relationships: { appStoreVersion: ref('appStoreVersions', id) } })).data;
      if (!made.attributes.enabled) await patch(type, made.id, { enabled: true });
    });
  }
  return changes;
}

async function replace(page, screen, set, old, files) {
  for (const { id } of old) await call('DELETE', `/v1/appScreenshots/${id}`);
  const type = 'appScreenshotSets';
  const relationships = { appStoreVersionLocalization: ref('appStoreVersionLocalizations', page) };
  const to = set ?? (await call('POST', `/v1/${type}`, { type, attributes: { screenshotDisplayType: screen }, relationships })).data.id;
  for (const file of files) await upload('/v1/appScreenshots', 'appScreenshots', { appScreenshotSet: ref(type, to) }, file, { sourceFileChecksum: file.sum });
}

// Again and again, for some things can be compared only when others are there.
async function send(version, texts) {
  for (let round = 0; round < 4; round += 1) {
    const now = await stand();
    const changes = await differences(version, texts, now);
    if (!changes.length) return console.log('Read again: nothing differs.');
    if (now.open && !OPEN.includes(now.state)) stop(`${now.open.attributes.versionString} is ${now.state}: nothing can be changed. --withdraw takes it out`);
    for (const [at, { say, run }] of changes.entries()) {
      await run();
      console.log(`${at + 1} of ${changes.length} sent: ${say}`);
    }
  }
  stop('It still differs. Apple may be at work on the pictures: ask again in some minutes');
}

// The version and each part of Game Center that no player has yet, in one submission.
async function review(version, texts) {
  const { app, open, state, ...rest } = await stand();
  const changes = await differences(version, texts, { app, open, state, ...rest });
  if (changes.length) stop(`${changes.length} differ, --send first`);
  if (!OPEN.includes(state)) stop(`${version} is ${state}`);
  const parts = [['appStoreVersion', open.id]];
  const detail = (await call('GET', `/v1/apps/${app}/gameCenterDetail`)).data.id;
  for (const [api, type, list, one] of GAME_CENTER) {
    for (const thing of (await all(`/v1/gameCenterDetails/${detail}/${list}?limit=200`)).data) {
      const versions = (await all(`${api}/${type}/${thing.id}/versions`)).data;
      parts.push(...versions.filter(({ attributes }) => OPEN.includes(attributes.state)).map(({ id }) => [one, id]));
    }
  }
  const type = 'reviewSubmissions';
  const ready = (await all(`/v1/${type}?filter[app]=${app}&filter[platform]=IOS&filter[state]=READY_FOR_REVIEW`)).data[0];
  const to = ready ?? (await call('POST', `/v1/${type}`, { type, attributes: { platform: 'IOS' }, relationships: { app: ref('apps', app) } })).data;
  const inside = await items(to.id);
  for (const [one, id] of parts.filter(([, id]) => !inside.includes(id))) {
    await call('POST', '/v1/reviewSubmissionItems', { type: 'reviewSubmissionItems', relationships: { reviewSubmission: ref(type, to.id), [one]: ref(`${one}s`, id) } });
  }
  const count = (await items(to.id)).length;
  if (count !== parts.length) stop(`${count} parts are in the submission, ${parts.length} are wanted. Not sent`);
  await patch(type, to.id, { submitted: true });
  console.log(`Sent to the review: ${version} and ${count - 1} parts of Game Center. ${released(open)}`);
}

async function items(submission) {
  const include = ['appStoreVersion', ...GAME_CENTER.map(([, , , one]) => one)];
  const { data } = await all(`/v1/reviewSubmissions/${submission}/items?limit=200&include=${include}`);
  return data.map(({ relationships }) => include.map((one) => relationships[one]?.data?.id).find(Boolean));
}

async function withdraw() {
  const { app } = await stand();
  const type = 'reviewSubmissions';
  const sent = (await all(`/v1/${type}?filter[app]=${app}&filter[platform]=IOS&filter[state]=WAITING_FOR_REVIEW,IN_REVIEW`)).data[0];
  if (!sent) stop('Nothing is with the review');
  await patch(type, sent.id, { canceled: true });
  for (let look = 0; look < 30; look += 1) {
    const { open, state } = await stand();
    if (OPEN.includes(state)) return console.log(`${open.attributes.versionString} is out of the review: ${state}`);
    await new Promise((resolve) => setTimeout(resolve, 10000));
  }
  stop('Apple still takes it out, look again in some minutes');
}

const released = ({ attributes }) => (attributes.releaseType === 'MANUAL' ? 'After a yes a person releases it.' : 'After a yes it goes live by itself.');

async function state() {
  const app = await krateron();
  const minute = (date) => (date ? `${new Date(date).toISOString().slice(0, 16).replace('T', ' ')} UTC` : 'not sent');
  const table = (title, rows) => console.log([title, ...rows.map((row) => `  ${row.join('  ')}`), ''].join('\n'));
  const beside = ({ included }, { relationships }, name) => included.find(({ id, type }) => type === relationships[name].data?.type && id === relationships[name].data.id)?.attributes;

  const versions = await all(`/v1/apps/${app}/appStoreVersions?filter[platform]=IOS&include=build&limit=50`);
  table('Versions', versions.data.map((one) => {
    const { versionString, appVersionState } = one.attributes;
    return [versionString, appVersionState, `build ${beside(versions, one, 'build')?.version ?? 'none'}`, DONE.includes(appVersionState) ? '' : released(one)];
  }));

  const builds = await all(`/v1/builds?filter[app]=${app}&filter[expired]=false&sort=-uploadedDate&include=preReleaseVersion,buildBetaDetail&limit=200`);
  table('Builds, and how they stand with testers inside and outside', builds.data.map((one) => {
    const { version, uploadedDate, processingState } = one.attributes;
    const { internalBuildState, externalBuildState } = beside(builds, one, 'buildBetaDetail') ?? {};
    return [beside(builds, one, 'preReleaseVersion')?.version, version, minute(uploadedDate), processingState, internalBuildState, externalBuildState];
  }));

  const reviews = [];
  for (const { id, attributes } of (await all(`/v1/reviewSubmissions?filter[app]=${app}&filter[platform]=IOS&limit=200`)).data) {
    const parts = {};
    for (const one of (await all(`/v1/reviewSubmissions/${id}/items?limit=200`)).data) parts[one.attributes.state] = (parts[one.attributes.state] ?? 0) + 1;
    reviews.push([minute(attributes.submittedDate), attributes.state, ...Object.entries(parts).map(([name, count]) => `${count} ${name}`)]);
  }
  table('Reviews, and how many parts of each stand how', reviews.sort().reverse());
}

async function compare(version, texts) {
  const now = await stand();
  if (now.open) console.log(`${now.open.attributes.versionString} is ${now.state}. ${released(now.open)}`);
  const changes = await differences(version, texts, now);
  for (const { say } of changes) console.log(say);
  console.log(changes.length ? `${changes.length} differ. --send writes them.` : 'Nothing differs.');
}

// Whether all is there that --send would write, as far as one can tell without Apple.
function check(version, texts) {
  const wrong = [];
  const sets = (language) => readPictures(language).map(([screen, { length }]) => `${screen} ${length}`).join(', ');
  const wanted = sets('en');
  for (const language of new Set(texts.map((text) => text.language))) if (sets(language) !== wanted) wrong.push(`${language} has other pictures than en: ${sets(language)}`);
  if (wrong.length) stop(...wrong);
  console.log(`${version} is whole in ${texts.length} languages. Pictures in each: ${wanted}`);
}

const [version, flag, ...more] = process.argv.slice(2);
const ways = { undefined: compare, '--check': check, '--send': send, '--review': review, '--withdraw': withdraw };
if (version !== undefined && (!/^\d+\.\d+\.\d+$/.test(version) || !(flag in ways) || more.length)) {
  console.error('page.mjs [<version> [--check | --send | --review | --withdraw]]');
  process.exit(2);
}
if (flag !== '--check' && missing().length) stop(...missing());
await (async () => (version ? ways[flag](version, readTexts(version)) : state()))().catch((error) => { console.error(error.message); process.exitCode = 1; });
