#!/usr/bin/env node
// Gives the build of a tag to the public group of TestFlight and sends it to the review for testers: docs/app-store.md.
//   testers.mjs <version>         says how that build stands and what is missing
//   testers.mjs <version> --send  does what is missing and nothing else
import { spawnSync } from 'node:child_process';
import { all, call, missing, ref } from './apple.mjs';
import { news } from './texts.mjs';

const APP = 'co.dimm.krateron';
const GROUP = 'Testers';
// The languages of "What to test". Apple's list has no Polish and no Ukrainian:
// https://developer.apple.com/documentation/appstoreconnectapi/betabuildlocalization/attributes-data.dictionary
const LOCALES = {
  en: ['en-US'], de: ['de-DE'], es: ['es-ES', 'es-MX'], fr: ['fr-FR'], id: ['id'], it: ['it'], ja: ['ja'], ko: ['ko'],
  pt: ['pt-BR'], ru: ['ru'], tr: ['tr'], 'zh-Hans': ['zh-Hans'], 'zh-Hant': ['zh-Hant'],
};
const READY = 'READY_FOR_BETA_SUBMISSION';
const SENT = ['WAITING_FOR_BETA_REVIEW', 'IN_BETA_REVIEW', 'BETA_APPROVED', 'READY_FOR_BETA_TESTING', 'IN_BETA_TESTING'];

function stop(...why) {
  for (const one of why) console.error(`STOP  ${one}`);
  process.exit(1);
}

// Says how the build of the tag stands and gives back what is missing, each with what does it. Writes nothing by itself.
async function look(version) {
  const { status, stdout } = spawnSync('git', ['rev-list', '--count', `refs/tags/v${version}`], { cwd: import.meta.dirname, encoding: 'utf8' });
  if (status !== 0) stop(`There is no tag v${version}`);
  const number = stdout.trim();

  const app = (await all(`/v1/apps?filter[bundleId]=${APP}&limit=200`)).data.find(({ attributes }) => attributes.bundleId === APP)?.id;
  if (!app) stop(`The key sees no app ${APP}`);
  const group = (await all(`/v1/betaGroups?filter[app]=${app}&limit=200`)).data.find(({ attributes }) => attributes.name === GROUP && !attributes.isInternalGroup);
  if (!group) stop(`There is no group ${GROUP} for testers outside`);
  const builds = (await all(`/v1/builds?filter[app]=${app}&filter[preReleaseVersion.version]=${version}&filter[preReleaseVersion.platform]=IOS&limit=200`)).data;
  const build = builds.find(({ attributes }) => attributes.version === number);
  const others = builds.map(({ attributes }) => attributes.version).join(', ') || 'none';
  if (!build) stop(`Build ${number}, the one of v${version}, is not at Apple, or not yet: it takes some minutes after the upload. Builds of ${version} there: ${others}`);

  const detail = (await call('GET', `/v1/builds/${build.id}/buildBetaDetail`)).data;
  const { processingState } = build.attributes;
  const state = processingState === 'VALID' ? detail?.attributes.externalBuildState : processingState;
  if (state === 'PROCESSING') stop(`Apple is still at work on build ${number} of ${version}: ask again in some minutes`);
  const inside = (await all(`/v1/betaGroups/${group.id}/relationships/builds?limit=200`)).data.some(({ id }) => id === build.id);
  const review = (await call('GET', `/v1/builds/${build.id}/betaAppReviewSubmission`)).data?.attributes;
  const texts = (await all(`/v1/builds/${build.id}/betaBuildLocalizations?limit=200`)).data;
  const told = texts.filter(({ attributes }) => attributes.whatsNew).map(({ attributes }) => attributes.locale);
  console.log([
    `Build ${number} of ${version}, the one of the tag: ${state}`,
    `The group ${GROUP} ${inside ? 'has it' : 'does not have it'}`,
    `Review: ${review ? `${review.betaReviewState}, sent ${review.submittedDate}` : 'not sent'}`,
    `"What to test": ${told.sort().join(' ') || 'in no language'}`,
    `Testers are told after a yes: ${detail?.attributes.autoNotifyEnabled ? 'yes' : 'no'}`,
  ].join('\n'));
  if (![READY, ...SENT].includes(state)) stop(`Nobody outside can test a build that is ${state}`);
  if (inside && state !== READY) return [];

  const wrong = [];
  const said = news(version, Object.keys(LOCALES), wrong);
  if (wrong.length) stop(...wrong);
  const changes = [];
  const add = (say, run) => changes.push({ say, run });
  for (const [language, locales] of Object.entries(LOCALES)) {
    for (const locale of locales) {
      const there = texts.find(({ attributes }) => attributes.locale === locale);
      const whatsNew = said[language];
      if (there?.attributes.whatsNew === whatsNew) continue;
      const type = 'betaBuildLocalizations';
      add(`"What to test" in ${locale}`, () => (there
        ? call('PATCH', `/v1/${type}/${there.id}`, { type, id: there.id, attributes: { whatsNew } })
        : call('POST', `/v1/${type}`, { type, attributes: { locale, whatsNew }, relationships: { build: ref('builds', build.id) } })));
    }
  }
  // Without it the build waits after Apple's yes until a person presses "Notify Testers".
  const type = 'buildBetaDetails';
  if (!detail.attributes.autoNotifyEnabled) add("testers are told after Apple's yes", () => call('PATCH', `/v1/${type}/${detail.id}`, { type, id: detail.id, attributes: { autoNotifyEnabled: true } }));
  if (!inside) add(`into the group ${GROUP}`, () => call('POST', `/v1/betaGroups/${group.id}/relationships/builds`, [{ type: 'builds', id: build.id }]));
  if (state === READY) add('to the review', () => call('POST', '/v1/betaAppReviewSubmissions', { type: 'betaAppReviewSubmissions', relationships: { build: ref('builds', build.id) } }));
  return changes;
}

async function bring(version, send) {
  const changes = await look(version);
  if (!changes.length) return console.log('Done already: nothing is missing.');
  for (const { say, run } of changes) {
    if (send) await run();
    console.log(`${send ? 'Done' : 'Missing'}: ${say}`);
  }
  if (!send) return console.log('--send does it.');
  console.log('Read again:');
  await look(version);
}

const [version, flag, ...more] = process.argv.slice(2);
if (!/^\d+\.\d+\.\d+$/.test(version) || ![undefined, '--send'].includes(flag) || more.length) {
  console.error('testers.mjs <version> [--send]');
  process.exit(2);
}
if (missing().length) stop(...missing());
await bring(version, flag === '--send').catch((error) => { console.error(error.message); process.exitCode = 1; });
