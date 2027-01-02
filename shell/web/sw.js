// Keeps the build, so that the next start needs no net. `cargo x web` fills in the two lines below.
// A new version is fetched whole beside the old one and takes over when no page of the old one is
// left: with the next start, never in the middle of a match. So there is no skipWaiting here.
const VERSION = ''
const FILES = []

// SPOKEN holds the addresses of the languages that were spoken here, shell.js writes them. Every version brings its own
// words for them.
const NAME = `krateron-${VERSION}`, SPOKEN = 'krateron-spoken'

self.addEventListener('install', (event) => event.waitUntil((async () => {
  const spoken = (await (await caches.open(SPOKEN)).keys()).map((request) => request.url)
  const cache = await caches.open(NAME)
  await cache.addAll([...FILES, ...spoken].map((file) => new Request(file, { cache: 'reload' })))
})()))
// The page of the first visit has no worker yet: from now on it asks this one, so that the next language is kept too.
self.addEventListener('activate', (event) => event.waitUntil((async () => {
  const old = (await caches.keys()).filter((name) => name.startsWith('krateron-') && ![NAME, SPOKEN].includes(name))
  await Promise.all(old.map((name) => caches.delete(name)))
  await clients.claim()
})()))
self.addEventListener('fetch', (event) => event.respondWith((async () => {
  const cache = await caches.open(NAME), there = await cache.match(event.request, { ignoreSearch: true })
  if (there) return there
  const answer = await fetch(event.request)
  if (answer.ok && new URL(event.request.url).pathname.includes('/words/')) await cache.put(event.request, answer.clone())
  return answer
})()))
