const cacheName = "magpie-rust-shell-5";
const assets = ["/", "/app.css", "/app.js", "/stats.wasm", "/manifest.webmanifest", "/icon-192.png", "/icon-512.png"];
self.addEventListener("install", e => e.waitUntil(caches.open(cacheName).then(c => c.addAll(assets)).then(() => self.skipWaiting())));
self.addEventListener("fetch", e => {
  const url = new URL(e.request.url);
  if (url.origin === location.origin && assets.includes(url.pathname) && e.request.method === "GET")
    e.respondWith(caches.open(cacheName).then(c => c.match(url.pathname)).then(r => r || fetch(e.request)));
});

self.addEventListener("activate", e => e.waitUntil(caches.keys().then(keys =>
  Promise.all(keys.filter(k => (k.startsWith("magpie-rust-shell-") || k.endsWith("-shell-2")) && k !== cacheName).map(k => caches.delete(k))))));
