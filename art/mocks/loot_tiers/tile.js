const I='../../../game/assets/ui/items/',G='../../../game/assets/ui/inventory/guns/',S='icons/';
// [picture, x, y, w, h, tier, name, count or fill, value, premium?]
const it=([n,x,y,w,v,t,name,c,val,p])=>`<div class="it ${t}" style="left:calc(var(--u)*${x});top:calc(var(--u)*${y});width:calc(var(--u)*${w});height:calc(var(--u)*${v})"><img src="${n}.png"><em>${name}</em>${c?`<u>${c}</u>`:''}<s class="${p?'p':''}">${val}</s></div>`;
const grid=(x,y,w,v,items,extra='')=>`<div class="g" style="left:${x}px;top:${y}px;width:calc(var(--u)*${w});height:calc(var(--u)*${v})">${extra}${items.map(it).join('')}</div>`;
