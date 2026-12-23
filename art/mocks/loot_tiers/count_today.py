import re,random,collections
D='F:/git/val etf/game/assets/'
def strip(s): return re.sub(r'//[^\n]*','',s)
# minimal RON parser
def parse(s):
    s=strip(s);i=0;n=len(s)
    def ws():
        nonlocal i
        while i<n and s[i] in ' \t\r\n': i+=1
    def val():
        nonlocal i;ws();c=s[i]
        if c=='"':
            j=s.index('"',i+1);v=s[i+1:j];i=j+1;return v
        if c in '([{':
            return coll({'(':')','[':']','{':'}'}[c])
        m=re.match(r'[-\w.]+',s[i:]);w=m.group();i+=len(w);ws()
        if i<n and s[i]=='(' : return (w,coll(')'))
        try:return float(w)
        except:return w
    def coll(e):
        nonlocal i;i+=1;d={};l=[]
        while 1:
            ws()
            if s[i]==e: i+=1;return d if d else l
            v=val();ws()
            if s[i]==':': i+=1;d[v]=val()
            else:l.append(v)
            ws()
            if s[i]==',':i+=1
    return val()
B=parse(open(D+'data/loot_boxes.ron',encoding='utf8').read());M=parse(open(D+'maps/harbour_front/loot.ron',encoding='utf8').read())
R=['legendary','epic','rare','uncommon']
def roll(tk):
    t=B['tickets'][tk];ty=random.choices(list(t['types']),list(t['types'].values()))[0]
    st=t.get('set') or {}; ch=dict(st[ty] or {}) if ty in st else dict(B['types'].get(ty,{}))
    if ty not in st:
        for k,v in (t.get('raise') or {}).items(): ch[k]=ch.get(k,0)+v
    r='Common'
    for k in R:
        if random.random()<ch.get(k,0): r=k.capitalize();break
    o=['Legendary','Epic','Rare','Uncommon','Common'];p=B['pools'][ty];k=o.index(r)
    for q in o[k:]+o[:k][::-1]:
        if q in p: r=q;break
    e=random.choices(p[r],[x['weight'] for x in p[r]])[0]
    return ty,r,e['item']
def wk(c): return random.choices(list(c),list(c.values()))[0]
def raid():
    out=[];g=collections.defaultdict(list);act=[]
    for s in M['loot_spots']:
        if s.get('group'): g[s['group']].append(s)
        elif random.random()<s.get('spawn_chance',1): act.append((s,0))
    for k in M['loot_groups']:
        m=g[k['id']][:];c=min(len(m),random.randint(int(k['min']),int(k['max'])))
        for _ in range(c):
            x=random.choices(m,[q.get('spawn_chance',1) for q in m])[0];m.remove(x);act.append((x,1))
    for s,gr in act:
        t=s['loot_table']
        if s.get('choices'):
            c=dict(s['choices']); 
            if gr:c.pop('none',None)
            t=wk(c)
            if t=='none':continue
        b=B['boxes'][t];lo,hi=s.get('count') or b['pulls'];k=random.randint(int(lo),int(hi))
        bag=[n for n,q in b['bag'] for _ in range(int(q))];random.shuffle(bag)
        for tk in (bag*3)[:k]: out.append((s['id'],)+roll(tk))
    return out
N=3000;c=collections.Counter();ct=collections.Counter();tot=0
for _ in range(N):
    for sid,ty,r,it in raid(): c[r]+=1;ct[(r,ty)]+=1
print('items per raid on whole map',sum(c.values())/N)
for r in ['Common','Uncommon','Rare','Epic','Legendary']:print(r,round(c[r]/N,2),{k[1]:round(v/N,2) for k,v in ct.items() if k[0]==r})
