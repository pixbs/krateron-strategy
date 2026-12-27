// Keeps the build, so that the next start needs no net. `cargo x web` fills in the two lines below.
// A new version is fetched whole beside the old one and takes over when no page of the old one is
// left: with the next start, never in the middle of a match. So there is no skipWaiting here.
const VERSION = ''
const FILES = []

const NAME = `krateron-${VERSION}`

self.addEventListener('install', (event) => event.waitUntil(
  caches.open(NAME).then((cache) => cache.addAll(FILES.map((file) => new Request(file, { cache: 'reload' })))),
))
self.addEventListener('activate', (event) => event.waitUntil(
  caches.keys().then((names) => Promise.all(
    names.filter((name) => name.startsWith('krateron-') && name !== NAME).map((name) => caches.delete(name)),
  )),
))
self.addEventListener('fetch', (event) => event.respondWith(
  caches.open(NAME).then(async (cache) => await cache.match(event.request, { ignoreSearch: true }) ?? fetch(event.request)),
))
