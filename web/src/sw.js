// Cache first for this build's files; the page itself prefers the network so updates arrive.
const CACHE = "abrigo-__VERSION__";
const FILES = __FILES__;

self.addEventListener("install", (e) => {
  // Asked of the server: right after a new version the browser still holds the old page.
  const fresh = (url) => new Request(url, { cache: "no-cache" });
  // One lost weather file must not leave the whole page uncached.
  const weather = FILES.filter((f) => f.endsWith(".csv"));
  e.waitUntil(
    caches.open(CACHE)
      .then(async (c) => {
        await c.addAll(FILES.filter((f) => !f.endsWith(".csv")).map(fresh));
        await Promise.allSettled(weather.map((f) => c.add(fresh(f))));
      })
      .then(() => self.skipWaiting()),
  );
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
      ? // With a bad signal the network can hang: after 3 s the cached page wins.
        fetch(request, { signal: AbortSignal.timeout(3000) }).catch(() => cached().then((r) => r ?? caches.match("./")).then((r) => r ?? fetch(request)))
      : cached().then(
          (r) =>
            r ??
            fetch(request).then((fresh) => {
              // Anything missed at install is kept the first time it is used.
              if (fresh.ok) {
                const copy = fresh.clone();
                e.waitUntil(caches.open(CACHE).then((c) => c.put(request, copy)));
              }
              return fresh;
            }),
        ),
  );
});
