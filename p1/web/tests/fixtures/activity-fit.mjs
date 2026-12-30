// Bit-at-a-time FIT CRC, independent of the decoder.
export function fixture(summary=false, relative=false){
 const body=[
  64,0,0,0,0,1,0,1,0, 0,4,
  65,0,0,20,0,6,253,4,134,3,1,2,4,1,2,5,4,134,6,2,132,7,2,132,
  1,0,0,0,64,120,0,0,0,0,0,196,9,200,0,
  1,60,0,0,64,255,90,152,58,0,0,255,255,0,0,
  66,0,0,19,0,3,2,4,134,7,4,134,9,4,134,
  2,0,0,0,64,96,234,0,0,152,58,0,0
 ]
 if(summary){
  body.splice(11,body.indexOf(66)-11)
  body[14]=18
 }
 if(relative)body[body.length-9]=0
 return fitBytes(body)
}
export function fitBytes(body){
 const bytes=[12,16,0,0,body.length&255,body.length>>8,0,0,46,70,73,84,...body]
 let crc=0
 for(const b of bytes){
  crc^=b
  for(let i=0;i<8;i++)crc=crc&1?(crc>>>1)^0xa001:crc>>>1
 }
 return Uint8Array.from([...bytes,crc&255,crc>>>8])
}
