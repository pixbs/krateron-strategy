// Speaks to App Store Connect, for games.mjs, page.mjs and testers.mjs. The key lies in the file that ASC_KEY_FILE names,
// ASC_KEY_ID and ASC_ISSUER_ID go with it.
import { sign } from 'node:crypto';
import { readFileSync } from 'node:fs';

export const missing = () => ['ASC_KEY_FILE', 'ASC_KEY_ID', 'ASC_ISSUER_ID'].filter((name) => !process.env[name]).map((name) => `${name} is not set`);

let token;
let signedAt = 0;
function bearer() {
  if (Date.now() - signedAt < 10 * 60 * 1000) return token;
  const now = Math.floor(Date.now() / 1000);
  const encode = (value) => Buffer.from(JSON.stringify(value)).toString('base64url');
  const head = encode({ alg: 'ES256', kid: process.env.ASC_KEY_ID, typ: 'JWT' });
  const body = encode({ iss: process.env.ASC_ISSUER_ID, iat: now, exp: now + 15 * 60, aud: 'appstoreconnect-v1' });
  const signature = sign('sha256', Buffer.from(`${head}.${body}`), { key: readFileSync(process.env.ASC_KEY_FILE), dsaEncoding: 'ieee-p1363' });
  signedAt = Date.now();
  token = `${head}.${body}.${signature.toString('base64url')}`;
  return token;
}

export async function call(method, path, data, more) {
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

export async function all(path) {
  const found = { data: [], included: [] };
  for (let next = path; next; ) {
    const page = await call('GET', next);
    found.data.push(...(page.data ?? []));
    found.included.push(...(page.included ?? []));
    next = page.links?.next;
  }
  return found;
}

export const ref = (type, id) => ({ data: { type, id } });

// A picture goes up in the pieces Apple names, then it is told that all of it is there.
export async function upload(path, type, relationships, file, more) {
  const made = await call('POST', path, { type, attributes: { fileName: file.name, fileSize: file.data.length }, relationships });
  for (const { method, url, offset, length, requestHeaders } of made.data.attributes.uploadOperations) {
    const headers = Object.fromEntries(requestHeaders.map(({ name, value }) => [name, value]));
    const answer = await fetch(url, { method, headers, body: file.data.subarray(offset, offset + length) });
    if (!answer.ok) throw new Error(`The picture ${file.name} did not arrive: ${answer.status}`);
  }
  await call('PATCH', `${path}/${made.data.id}`, { type, id: made.data.id, attributes: { uploaded: true, ...more } });
}
