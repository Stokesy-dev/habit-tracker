let client, channel, user
window.connectTracker = (url,key,notify) => {
  client = supabase.createClient(url,key,{auth:{storageKey:'little-'+url.split('.')[0]}})
  const wake = () => notify(user||'')
  client.auth.onAuthStateChange((_,session)=>{
    const next=session?.user.id||''
    if(user!==next){
      user=next
      if(channel) client.removeChannel(channel)
      if(user){
        channel=client.channel('little-'+user)
        for(const table of ['little_checks','little_schedules'])
          channel.on('postgres_changes',{event:'*',schema:'public',table,filter:'user_id=eq.'+user},wake)
        channel.subscribe(status=>{if(status==='SUBSCRIBED')wake()})
      }
    }
    setTimeout(wake,0)
  })
  for(const event of ['pageshow','online','offline','focus']) addEventListener(event,wake)
  document.addEventListener('visibilitychange',()=>{if(!document.hidden)wake()})
  setInterval(()=>{if(!document.hidden)wake()},60000)
}
window.transport = async (method,args)=>{
  const p=JSON.parse(args)
  const {data,error}=await (method.startsWith('little_')?client.rpc(method,p):client.auth[method](p))
  if(error)throw error.message
  return method.startsWith('little_')?JSON.stringify(data):''
}
if('serviceWorker' in navigator && location.protocol==='https:') navigator.serviceWorker.register('./sw.js')
