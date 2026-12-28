// Keeps the build, so that the next start needs no net. `cargo x web` fills in the three lines below.
// A new version is fetched whole beside the old one and takes over when no page of the old one is
// left: with the next start, never in the middle of a match. So there is no skipWaiting here.
const VERSION = ''
const FILES = []
// The songs are large: each is kept when it was heard once, and stays until its file is another one.
const SONGS = {}

const NAME = `krateron-${VERSION}`, MUSIC = 'krateron-music'
const kept = (name) => new URL(`${name}?${SONGS[name]}`, registration.scope).href

self.addEventListener('install', (event) => event.waitUntil(
  caches.open(NAME).then((cache) => cache.addAll(FILES.map((file) => new Request(file, { cache: 'reload' })))),
))
self.addEventListener('activate', (event) => event.waitUntil(
  caches.keys().then((names) => Promise.all(
    names.filter((name) => name.startsWith('krateron-') && ![NAME, MUSIC].includes(name)).map((name) => caches.delete(name)),
  )).then(async () => {
    const cache = await caches.open(MUSIC), known = Object.keys(SONGS).map(kept)
    for (const { url } of await cache.keys()) if (!known.includes(url)) await cache.delete(url)
  }),
))
async function song(event, name) {
  const cache = await caches.open(MUSIC), old = await cache.match(kept(name))
  if (old) return old
  const file = await fetch(event.request, { cache: 'no-cache' })
  if (file.ok) event.waitUntil(cache.put(kept(name), file.clone()).catch(() => {}))
  return file
}
self.addEventListener('fetch', (event) => {
  const name = event.request.url.replace(registration.scope, '')
  event.respondWith(SONGS[name] ? song(event, name)
    : caches.open(NAME).then(async (cache) => await cache.match(event.request, { ignoreSearch: true }) ?? fetch(event.request)))
})
