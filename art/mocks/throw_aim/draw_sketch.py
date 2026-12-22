"""Mock-up clip 2: the whole screen is the robot's sketch paper while it works a throw out. The view drops to a cheap,
tinted picture; the sums are drawn all over it; the second throw goes off a container's side. Real camera, real
physics numbers (throwables.ron), letters from the game engine's own line font. python draw_sketch.py"""
import math, os, re, subprocess
import numpy as np
from PIL import Image, ImageDraw, ImageFilter, ImageOps
H = os.path.dirname(os.path.abspath(__file__)); FONT = open(os.environ["FONT_RS"]).read()
src = Image.open(H + "/../capture/harbour_yard/crane_rail.png").convert("RGB"); W0, H0 = src.size
CW, CH = 1280, 720; OW, OH = 1280, 720; S = 2; Z = OW*S/CW
part_ = lambda n: FONT[FONT.index("const "+n):].split("= [", 1)[1].split("];")[0]
PT = [tuple(map(int, m)) for m in re.findall(r"\[(-?\d+), (-?\d+)\]", part_("SIMPLEX_POSITIONS"))]
ST = [tuple(map(int, m)) for m in re.findall(r"(\d+)\.\.(\d+)", part_("SIMPLEX_STROKES"))]
GL = [tuple(map(int, m)) for m in re.findall(r"\((-?\d+), (\d+)\.\.(\d+)\)", part_("SIMPLEX_GLYPHS"))]
eye = np.array([31., 19.4, 1.7]); at = np.array([64., 20.8, 0.]); f = (at-eye)/np.linalg.norm(at-eye)
r = np.cross(f, [0, 0, 1]); r /= np.linalg.norm(r); u = np.cross(r, f); K = (W0/2)/math.tan(math.radians(35)); G = 14.; TH = math.radians(33)
WALL = (22.01, 39.03, 45.05, 2.6)       # the red container's side: y, from x, to x, height
hand = eye + f*.35 + r*.18 - u*.12
raw = lambda p: (lambda d: None if d @ f < .15 else (W0/2+K*(d @ r)/(d @ f), H0/2-K*(d @ u)/(d @ f)))(np.asarray(p, float)-eye)
def fly(vel):
    p, v, dt, P, ev, t = hand.copy(), np.array(vel, float), 1/240, [hand.copy()], [], 0
    while t < 6:
        t += dt; v[2] -= G*dt; q = p+v*dt
        if q[2] <= .06: q[2] = .06; ev.append(("floor", q.copy(), v.copy(), t)); v = np.array([v[0]*.65, v[1]*.65, -v[2]*.35])
        elif p[1] < WALL[0]-.06 <= q[1] and WALL[1] < q[0] < WALL[2] and q[2] < WALL[3]:
            q[1] = WALL[0]-.06; ev.append(("wall", q.copy(), v.copy(), t)); v = np.array([v[0]*.65, -v[1]*.35, v[2]*.65])
        p = q; P.append(p.copy())
        if ev and np.linalg.norm(v) < 1.2 and p[2] < .08: break
    return P, ev
def toward(goal, reach, th=TH):
    d = goal-hand; dz = d[2]; d = d*[1, 1, 0]; a = d/np.linalg.norm(d)
    v = math.sqrt(G*reach**2/(2*math.cos(th)**2*(reach*math.tan(th)-dz))); return (a*math.cos(th)+np.array([0, 0, math.sin(th)]))*v
def solve(goal, wall):
    D = np.linalg.norm((goal-hand)[:2])
    if wall: v = toward(goal, D, math.radians(27)); return (v, *fly(v))
    x = D*.75
    for _ in range(8): v = toward(goal, x); P, ev = fly(v); x *= D/max(np.linalg.norm((P[-1]-hand)[:2]), .1)
    return v, P, ev
ease = lambda x: (lambda c: c*c*(3-2*c))(min(max(x, 0), 1))
SWAP = 3.0
def aim(t):
    if t < SWAP: k = ease((t-1.5)/.8); return np.array([39.5+2.5*k, 18.7+.5*k, 0.]), False
    k = ease((t-SWAP)/.5); return np.array([41.0+1.0*k, WALL[0], 1.05+.2*k]), True
MINT, PAPER, AMBER = (110, 255, 222), (232, 246, 250), (255, 178, 70)
WORLD = {}
def world(k):
    """The view on less processing: coarser, few colours, mostly blue-grey, its edges penned in."""
    k = round(k*8)/8
    if k not in WORLD:
        g = ImageOps.grayscale(src); lo = src.resize((W0//3, H0//3), Image.BOX)
        lo = Image.blend(ImageOps.grayscale(lo).convert("RGB"), lo, .38); lo = ImageOps.posterize(lo, 3).resize((W0, H0), Image.NEAREST)
        a = np.asarray(lo, float)*[.55, .7, .8]+[14, 28, 40]
        e = np.asarray(g.filter(ImageFilter.GaussianBlur(1)).filter(ImageFilter.FIND_EDGES), float); e[:3] = e[-3:] = 0; e[:, :3] = e[:, -3:] = 0
        a += np.clip((e-14)*2.2, 0, 90)[..., None]*[.5, .85, .85]
        WORLD[k] = Image.fromarray(np.clip(np.asarray(src, float)*(1-k)+a*k, 0, 255).astype("uint8"))
    return WORLD[k]
def frame(t):
    goal, wall = aim(t); v, P, ev = solve(goal, wall); end = P[-1]; t0 = t if t < SWAP else t-SWAP+.12
    cx, cy = raw(goal); ox = min(max(cx-CW/2, 0), W0-CW); oy = min(max(cy-CH/2, 0), H0-CH)
    pj = lambda p: (lambda q: q and ((q[0]-ox)*Z, (q[1]-oy)*Z))(raw(p))
    L = Image.new("RGBA", (OW*S, OH*S), (0,)*4); D = ImageDraw.Draw(L); hop = int(t*7); rng = np.random.default_rng(hop)
    g = lambda a, d=.3: ease((t0-a)/d)
    def ln(q, w, c, al=255, k=1., wob=.9):
        q = [p for p in q if p][:max(0, math.ceil(len(q)*k))]
        if len(q) > 1:
            j = rng.normal(0, wob*S*.5, (len(q), 2)) if wob else np.zeros((len(q), 2)); q = [(a+x, b+y) for (a, b), (x, y) in zip(q, j)]
            D.line(q, fill=c+(al,), width=max(1, round(w*S)), joint="curve")
    def seg(a, b, w, c, al=255, k=1., n=7): ln([(a[0]+(b[0]-a[0])*i/n, a[1]+(b[1]-a[1])*i/n) for i in range(n+1)], w, c, al, k)
    def tx(x, y, s_, px, c=PAPER, al=255, k=1., w=1.7, tilt=0.):
        s_ = s_[:math.ceil(len(s_)*k)]; sc = px*S/21; X = 0; co, si = math.cos(tilt), math.sin(tilt)
        for ch in s_:
            if ch == "~": adv, runs = 20, [[(5+5*math.sin(a)+3, 10.5+10.5*math.cos(a)) for a in np.linspace(0, 6.3, 16)], [(3, 10.5), (13, 10.5)]]
            elif ch == "^": adv, runs = 10, [[(5+3*math.cos(a), 18+3*math.sin(a)) for a in np.linspace(0, 6.3, 10)]]
            else:
                adv, a, b = GL[ord(ch)-32]; runs = [PT[ST[i][0]:ST[i][1]] for i in range(a, b)]
            for R in runs: ln([(x+((X+a)*co+b*si)*sc, y+((X+a)*si-b*co)*sc) for a, b in R], w, c, al, wob=.35)
            X += adv
        return x+X*sc
    def arrow(p, a, c): [seg(p, (p[0]+9*S*math.cos(a+d), p[1]+9*S*math.sin(a+d)), 1.5, c, n=2) for d in (2.6, -2.6)]
    ring = lambda c0, R, w, c, k, n=(0, 0, 1): ln([pj(c0+R*(np.array([math.cos(q), math.sin(q), 0]) if n[2] else np.array([math.cos(q), 0, math.sin(q)]))) for q in np.linspace(0, 6.4, 40)], w, c, 255, k, .4)
    # everything on the page
    first = ev[0][1]; path = [pj(p) for p in P[::4]]
    a = (goal-hand)*[1, 1, 0]; a /= np.linalg.norm(a); s = np.cross(a, [0, 0, 1])
    for dv, al in ((.9, 70), (1.08, 90)): ln([pj(p) for p in fly(v*dv)[0][::8]], 1.1, PAPER, al, g(.1, .25))
    ln(path, 3, MINT, 255, g(.15, .35), .25)
    sp = np.linalg.norm(v); th = math.asin(v[2]/sp); X1 = np.linalg.norm((first-hand)[:2]); T1 = ev[0][3]
    # the floor: a dimension line under the flight
    if not wall:
        A, B = hand*[1, 1, 0]+a*3.4+s*.9, end*[1, 1, 0]+s*.9; k = g(.4)
        ln([pj(A+(B-A)*i/16) for i in range(17)], 1.5, PAPER, 230, k)
        if k == 1:
            ln([pj(end*[1, 1, 0]+s*q) for q in (.6, .8, 1.1)], 1.5, PAPER); qa, qb = pj(A), pj(B); arrow(qb, math.atan2(qb[1]-qa[1], qb[0]-qa[0]), PAPER)
            m = pj(A+(B-A)*.62); tx(m[0]+22*S, m[1]+8*S, f"d = {np.linalg.norm((end-hand)[:2]):.1f} m", 25, PAPER, k=g(.55), w=2.2)
        ring(first*[1, 1, 0]+[0, 0, .02], .22, 1.4, PAPER, g(.45))
        q = pj(first); tx(q[0]-196*S, q[1]+34*S, f"bounce +{np.linalg.norm((end-first)[:2]):.1f} m", 15, PAPER, k=g(.7)); seg((q[0]-50*S, q[1]+20*S), (q[0]-34*S, q[1]+8*S), 1.3, PAPER, k=g(.7))
    else:
        # the wall as the robot sees it: its plane, the angle in and the angle out
        k = g(.2, .4)
        for z in np.arange(0, WALL[3]+.1, .65): ln([pj((x, WALL[0], z)) for x in np.linspace(WALL[1], WALL[2], 9)], .9, PAPER, 85, k)
        for x in np.arange(WALL[1], WALL[2]+.1, 1.0): ln([pj((x, WALL[0], z)) for z in np.linspace(0, WALL[3], 5)], .9, PAPER, 85, k)
        w0 = ev[0]; hit = w0[1]; ring(hit, .24, 2.4, MINT, g(.35), (0, 1, 0))
        ft = hit*[1, 1, 0]+[0, 0, .02]; ln([pj(ft+(hit-ft)*q) for q in (0, .5, 1)], 1.3, PAPER, 200, g(.4)); ln([pj(ft+np.array([0, -y, 0])) for y in np.linspace(0, 1.9, 9)], 1.4, PAPER, 220, g(.45))
        ai = math.degrees(math.atan2(w0[2][0], w0[2][1])); ao = math.degrees(math.atan2(w0[2][0]*.65, w0[2][1]*.35))
        for ang, nm, sg in ((ai, "in", -1), (ao, "out", 1)):
            R = 1.2; ln([pj(ft+R*np.array([sg*math.sin(q), -math.cos(q), 0])) for q in np.linspace(0, math.radians(ang), 14)], 2, AMBER, 255, g(.55), .4)
        q = pj(hit); q2 = pj(ft); tx(q2[0]-40*S, q2[1]+74*S, f"in {ai:.0f}^", 20, AMBER, k=g(.65), w=2); tx(q2[0]+100*S, q2[1]-58*S+90*S, f"out {ao:.0f}^", 20, AMBER, k=g(.7), w=2)
        tx(q[0]-226*S, q[1]+58*S, "keeps 35%", 17, PAPER, k=g(.85)); seg((q[0]-90*S, q[1]+44*S), (q[0]-22*S, q[1]+12*S), 1.3, PAPER, k=g(.85))
    ring(end*[1, 1, 0]+[0, 0, .02], .5, 3.4, MINT, g(.3)); q = pj(end*[1, 1, 0])
    if g(.35) > .5:
        for i, j in ((-1, 0), (1, 0), (0, -1), (0, 1)): D.line([q[0]+i*4*S, q[1]+j*3*S, q[0]+i*11*S, q[1]+j*9*S], fill=(255,)*4, width=2*S)
    if wall: tx(pj(end*[1, 1, 0]-s*(-.75))[0]+10*S, q[1]+8*S, f"{np.linalg.norm((end-hand)[:2]):.1f} m", 26, PAPER, k=g(.5), w=2.3)
    # the page's margins: the flight from the side, big, and the sums worked down
    xr = np.linalg.norm((end-hand)[:2]) or 1; sc = 330*S/xr; bx, by = 46*S, 205*S; run = np.cumsum([0]+[np.linalg.norm((b-a_)[:2]) for a_, b in zip(P, P[1:])]); sc = 340*S/run[-1]
    sd = lambda x, z: (bx+x*sc, by-z*sc); k = g(.3, .45)
    seg(sd(-.2, 0), sd(run[-1]*1.04, 0), 1.6, PAPER, 235, k); ln([sd(x, p[2]) for x, p in zip(run[::5], P[::5])], 2.4, MINT, 255, k, .5)
    k = g(.6); z0 = hand[2]; Rr = run[-1]*.16; seg(sd(0, z0), sd(Rr*1.7, z0), 1.3, PAPER, 200, k); ln([sd(Rr*math.cos(e), z0+Rr*math.sin(e)) for e in np.linspace(0, th, 9)], 1.7, AMBER, 255, k)
    tx(*sd(Rr*.45, z0-.62*340*S/sc/30), "~", 17, AMBER, k=k)
    it = max(range(len(P)), key=lambda i: P[i][2]); hz = P[it][2]
    for i in range(0, 10, 2): seg(sd(run[it], hz*i/10*k), sd(run[it], hz*(i+1)/10*k), 1.3, PAPER, 210, n=2)
    tx(sd(run[it], 0)[0]+7*S, by-hz*sc*.42, f"h {hz:.1f}", 17, PAPER, k=k)
    if wall: xw = np.linalg.norm((first-hand)[:2]); seg(sd(xw, 0), sd(xw, WALL[3]), 2.2, AMBER, 255, g(.5)); tx(sd(xw, 0)[0]-14*S, by+22*S, "wall", 14, AMBER, k=g(.6))
    y = 262*S; x0 = 46*S; old = sp*1.08
    e = tx(x0, y, f"v = {old:.1f}", 20, PAPER, 150, g(.55)); g(.8) and seg((x0-6*S, y-4*S), (e+8*S, y-14*S), 2, AMBER, 255, g(.8, .15)); tx(e+26*S, y, f"{sp:.1f} m/s", 22, PAPER, k=g(.9), w=2.1)
    tx(x0, y+38*S, f"~ = {math.degrees(th):.0f}^   g = {G:.0f}", 20, PAPER, k=g(.75)); tx(x0, y+76*S, "x = v cos~ t", 24, PAPER, k=g(.95), w=2.1)
    e = tx(x0+18*S, y+112*S, f"= {sp:.1f} * {math.cos(th):.2f} * {T1:.2f}", 19, PAPER, k=g(1.1)); e = tx(x0+18*S, y+150*S, f"= {X1:.1f} m", 26, MINT, k=g(1.25), w=2.5)
    if g(1.4) > 0: b = [(x0+8*S, y+118*S), (e+12*S, y+120*S), (e+10*S, y+163*S), (x0+6*S, y+160*S), (x0+8*S, y+117*S)]; k = g(1.4)*4; [seg(b[i], b[i+1], 1.8, MINT, 255, min(1, k-i)) for i in range(4) if k > i]
    W = world(ease(t/.3)); big = W.crop((round(ox), round(oy), round(ox)+CW, round(oy)+CH)).resize((OW*S, OH*S), Image.NEAREST).convert("RGBA")
    dk = Image.new("RGBA", L.size, (4, 14, 24, 0)); dk.putalpha(L.getchannel("A").filter(ImageFilter.BoxBlur(5*S)).point(lambda a: min(120, a*2))); big.alpha_composite(dk); big.alpha_composite(L); return big.convert("RGB")
if __name__ == "__main__":
    for n, t in (("floor", 2.7), ("wall", 5.6)): frame(t).save(f"{H}/aim_sketch_{n}.png")
    import sys
    if "clip" in sys.argv:
        ff = subprocess.Popen(["ffmpeg", "-y", "-loglevel", "error", "-f", "rawvideo", "-pix_fmt", "rgb24", "-s", f"{OW}x{OH}", "-r", "24", "-i", "-", "-c:v", "libx264", "-threads", "2", "-pix_fmt", "yuv420p", "-crf", "20", H+"/aim_sketch.mp4"], stdin=subprocess.PIPE)
        for i in range(24*6): ff.stdin.write(frame(i/24).resize((OW, OH), Image.LANCZOS).tobytes())
        ff.stdin.close(); print("ffmpeg", ff.wait())
