const cacheName='little-static-1'
self.addEventListener('install',event=>event.waitUntil((async()=>{
 const cache=await caches.open(cacheName)
 await cache.addAll(['./','bridge.js','manifest.webmanifest','icons/180.png','icons/192.png','icons/512.png'])
 await self.skipWaiting()
})()))
self.addEventListener('activate',event=>event.waitUntil(self.clients.claim()))
self.addEventListener('fetch',event=>{
 const req=event.request
 if(req.method!=='GET'||!req.url.startsWith(self.registration.scope))return
 event.respondWith((async()=>{
 const cache=await caches.open(cacheName)
 try{
 const response=await fetch(req)
 if(response.ok)await cache.put(req,response.clone())
 return response
 }catch{return await cache.match(req)||Response.error()}
 })())
})
