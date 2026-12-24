export function sample(city,revision,now){
 const hour=3600000,start=Math.floor(now/hour)*hour
 const midnight=Math.floor((now+8*hour)/(24*hour))*24*hour-8*hour
 const product=(data,minutes)=>({receivedAt:now,expiresAt:now+minutes*60000,data})
 const temp=city==='shenzhen'?23:-4
 return {city,revision,source:'synthetic',issuedAt:null,
  current:product({at:Math.floor(now/900000)*900000,temperatureC:temp,condition:'clear',humidityPct:null,windMS:0},30),
  hourly:product(Array.from({length:24},(_,i)=>({at:start+i*hour,temperatureC:i===1?null:temp+i%4,precipitationMm:i===1?null:0,condition:i===1?null:'partly_cloudy'})),60),
  daily:product(Array.from({length:7},(_,i)=>({at:midnight+i*24*hour,minC:temp-2,maxC:temp+3,precipitationMm:i===1?null:0})),360)}
}
