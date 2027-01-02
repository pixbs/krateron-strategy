// Runs bots, pictures and measures on GitHub instead of here: .github/workflows/try.yml.
//   node scripts/try.mjs "play jet"
//   node scripts/try.mjs 'look match phone; tap 53 "120,300 200,410"; test -p rules skill; times'
// Needs git and gh, and the branch pushed. Pictures come into .look/try. Ends with the code of the run.
import { spawnSync } from 'node:child_process';
import { cpSync, mkdirSync, mkdtempSync, rmSync } from 'node:fs';
import { join } from 'node:path';
import { setTimeout as sleep } from 'node:timers/promises';

const stop = (why) => {
  console.error(why);
  process.exit(2);
};
const call = (program, words) => {
  const done = spawnSync(program, words, { encoding: 'utf8', maxBuffer: 1e9 });
  if (done.error) stop(`${program} does not start: ${done.error.message}`);
  return { ok: done.status === 0, out: done.stdout.trim(), why: done.stderr.trim() };
};
const git = (...words) => {
  const { ok, out, why } = call('git', words);
  return ok ? out : stop(why);
};
// Too many questions in this hour: a minute later there may be new ones.
const full = (why) => /rate limit/i.test(why) && sleep(60_000, true);
// A hiccup of the network does not end the wait.
const gh = async (...words) => {
  for (let left = 4; ; left--) {
    const { ok, out, why } = call('gh', words);
    if (ok) return out;
    if (await full(why)) {
      left++;
      continue;
    }
    if (!left) stop(why);
    await sleep(5000);
  }
};

const [run, ...more] = process.argv.slice(2);
if (!run?.trim() || more.length) stop('node scripts/try.mjs "play jet; look match phone"   (one pair of quotes around all of it)');

const root = git('rev-parse', '--show-toplevel');
const branch = git('branch', '--show-current') || stop('no branch here');
const pushed = git('ls-remote', 'origin', `refs/heads/${branch}`).split('\t')[0];
if (pushed !== git('rev-parse', 'HEAD')) stop(`GitHub has another state of ${branch}: git push -u origin ${branch}`);
if (git('status', '--porcelain')) console.error('Not committed, so not in this run:\n' + git('status', '--short'));

const began = Date.now();
const seconds = () => `${Math.round((Date.now() - began) / 1000)} s`;
// Never started twice: a second try could start a second run.
const start = call('gh', [
  'api', 'repos/{owner}/{repo}/actions/workflows/try.yml/dispatches',
  '-f', `ref=${branch}`, '-f', `inputs[run]=${run}`, '-F', 'return_run_details=true',
]);
if (!start.ok) stop(`${start.out}\n${start.why}\nIs try.yml not in this branch yet: git merge origin/main, and push.`);
const { workflow_run_id: id, html_url: page } = JSON.parse(start.out);
console.error(page);

const at = `repos/{owner}/{repo}/actions/runs/${id}`;
let state = {};
// GitHub answers 5,000 questions in an hour. Nothing new, 304, is an answer that does not count.
await sleep(35_000);
for (let tag = '', missed = 0; ; await sleep(15_000)) {
  const { ok, out, why } = call('gh', ['api', '--include', '-H', `If-None-Match: ${tag}`, at]);
  const [head, body] = out.split(/\r?\n\r?\n/);
  if (ok) {
    tag = head.match(/^etag: *(.+?)\r?$/im)?.[1] ?? '';
    state = JSON.parse(body);
    missed = 0;
    if (state.status === 'completed') break;
  } else if (!/^HTTP\S* 304/.test(head) && !(await full(why)) && ++missed > 8) stop(why);
}

// The summary cannot be asked for, but the log has the same text between the same marks.
const job = await gh('api', `${at}/jobs`, '--jq', '.jobs[0].id');
const log = (await gh('api', '--allow-escape-sequences', `repos/{owner}/{repo}/actions/jobs/${job}/logs`))
  .split(/\r?\n/)
  .map((line) => line.replace(/^\uFEFF?\d{4}-\d\d-\d\dT[\d:.]+Z ?/, '').replace(/\x1b\[[\d;]*[A-Za-z]/g, ''));
const first = log.findIndex((line) => line.startsWith('=== '));
const last = log.findLastIndex((line) => line.startsWith('=== code '));
const said = first < 0 ? log.filter((line) => line.startsWith('##[error]')) : log.slice(first, last < first ? undefined : last + 1);
console.log(said.join('\n'));

const count = await gh('api', `${at}/artifacts`, '--jq', '[.artifacts[] | select(.name == "look")] | length');
if (count !== '0') {
  const look = join(root, '.look');
  mkdirSync(look, { recursive: true });
  const fresh = mkdtempSync(join(look, 'try-'));
  await gh('run', 'download', `${id}`, '--name', 'look', '--dir', fresh);
  cpSync(fresh, join(look, 'try'), { recursive: true, force: true });
  rmSync(fresh, { recursive: true });
  console.log(`Pictures: ${join(look, 'try')}`);
}
console.error(`${state.conclusion} after ${seconds()}`);
process.exit(state.conclusion === 'success' ? 0 : 1);
