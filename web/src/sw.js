// Cache first for this build's files; the page itself prefers the network so updates arrive.
const CACHE = "abrigo-__VERSION__";
const FILES = __FILES__;

self.addEventListener("install", (e) => {
  e.waitUntil(caches.open(CACHE).then((c) => c.addAll(FILES)).then(() => self.skipWaiting()));
});

self.addEventListener("activate", (e) => {
  e.waitUntil(
    caches.keys()
      .then((keys) => Promise.all(keys.filter((k) => k.startsWith("abrigo-") && k !== CACHE).map((k) => caches.delete(k))))
      .then(() => self.clients.claim()),
  );
});

self.addEventListener("fetch", (e) => {
  const { request } = e;
  if (request.method !== "GET" || new URL(request.url).origin !== self.location.origin) return;
  // ignoreVary: module scripts send an Origin header that the install request did not.
  const cached = () => caches.match(request, { ignoreSearch: true, ignoreVary: true });
  e.respondWith(
    request.mode === "navigate"
      ? fetch(request).catch(() => cached().then((r) => r ?? caches.match("./")))
      : cached().then((r) => r ?? fetch(request)),
  );
});
