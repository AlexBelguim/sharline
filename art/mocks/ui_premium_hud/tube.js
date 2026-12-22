// The shield's fuel, drawn as the liquid in a slanted glass tube: SVG, so the game's shader can copy its numbers.
const F={1:['#ffffff','#b9cbdc','#eaf2ff'],2:['#7cc8ff','#1c69d8','#4aa5ff'],3:['#d5a6ff','#7434d8','#a86bff'],4:['#ffe07a','#df8f0c','#ffc02e']}
let nid=0
function tube({w=460,h=40,grade,fluid,level,pour}){
 const id='t'+nid++,k=.26*h,cap=16,x0=cap+7,x1=w-cap-7,L=x1-x0,[a,b,gl]=F[fluid||1]
 const para=(p,q,y0=0,y1=h)=>{const s=y=>k*(1-y/h);return `M${p+s(y0)} ${y0}L${q+s(y0)} ${y0}L${q+s(y1)} ${y1}L${p+s(y1)} ${y1}Z`}
 const end=x0+L*level,to=pour?end+L*(.75-level)*pour:end   // a blue vial fills a violet tank to three quarters (60 of 80)
 let s=`<svg width="${w+k}" height="${h+16}" viewBox="0 -8 ${w+k} ${h+16}" style="overflow:visible"><defs><linearGradient id="${id}" x1="0" y1="0" x2="0" y2="1"><stop offset="0" stop-color="${a}"/><stop offset=".45" stop-color="${a}"/><stop offset="1" stop-color="${b}"/></linearGradient><filter id="${id}g" x="-20%" y="-150%" width="140%" height="400%"><feGaussianBlur stdDeviation="9"/></filter><clipPath id="${id}c"><path d="${para(x0,x1)}"/></clipPath></defs>`
 if(level>0)s+=`<path d="${para(x0,to)}" fill="${gl}" opacity=".5" filter="url(#${id}g)"/>`
 s+=`<path d="${para(x0,x1)}" fill="#0a1222" fill-opacity="${level>0?.66:.42}"/>`
 s+=`<g clip-path="url(#${id}c)">`
 if(pour)s+=`<path d="${para(end,to)}" fill="url(#${id})" opacity=".5"/><path d="${para(to-3,to)}" fill="#fff" opacity=".9"/>`
 if(level>0){s+=`<path d="${para(x0,end)}" fill="url(#${id})"/>`
  s+=`<path d="${para(end-4,end)}" fill="#fff" opacity=".85"/>`
  for(let i=0;i<Math.round(16*level);i++){const x=x0+20+((i*97)%Math.max(30,(end-x0-34))),y=h*.35+((i*53)%19),r=1.3+(i%3)*.8;s+=`<circle cx="${x+k*.4}" cy="${y}" r="${r}" fill="#fff" opacity="${.35+.12*(i%3)}"/>`}}
 s+=`<path d="${para(x0,x1,4,10)}" fill="#fff" opacity="${level>0?.34:.14}"/></g>`
 const c=level>0?'#f4f0e6':'#8390a8'
 s+=`<path d="${para(0,cap,-4,h+4)}" fill="${c}"/><path d="${para(w-cap,w,-4,h+4)}" fill="${c}"/>`
 // the tank's pressure: one mark a grade on the far cap's inside
 for(let i=0;i<grade;i++)s+=`<path d="${para(w-cap+3,w-3,3+i*9,8+i*9)}" fill="#0c1424"/>`
 return s+'</svg>'}
function vial(f){const [a,b]=F[f];return `<svg width="20" height="44" viewBox="0 0 20 44"><rect x="3" y="0" width="14" height="9" fill="#f4f0e6"/><path d="M4 11H16V35a6 6 0 0 1-12 0Z" fill="${b}"/><path d="M4 16H16V35a6 6 0 0 1-12 0Z" fill="${a}"/><rect x="6" y="13" width="2.5" height="22" rx="1" fill="#fff" opacity=".7"/></svg>`}
