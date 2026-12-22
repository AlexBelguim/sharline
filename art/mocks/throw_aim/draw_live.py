"""Mock-up clip: aiming a throw with a live "science show" calculation over it. Real camera, real bounce physics
(throwables.ron: gravity 14, restitution .35, friction .65), over a capture of Harbour Yard. Nothing here is the game.
python draw_live.py -> aim_live.mp4, aim_live_*.png"""
import math, os, subprocess
import numpy as np
from PIL import Image, ImageDraw, ImageFont, ImageFilter
H = os.path.dirname(os.path.abspath(__file__))
src = Image.open(H + "/../capture/harbour_yard/crane_rail.png").convert("RGB"); W0, H0 = src.size
CW, CH = 1120, 630; OW, OH = 1280, 720; S = 2; Z = OW * S / CW
eye = np.array([31.0, 19.4, 1.7]); at = np.array([64.0, 20.8, 0.0])
f = (at - eye) / np.linalg.norm(at - eye); r = np.cross(f, [0, 0, 1]); r /= np.linalg.norm(r); u = np.cross(r, f)
K = (W0 / 2) / math.tan(math.radians(70) / 2); G = 14.0; TH = math.radians(33)
MINT = (89, 255, 217); WHITE = (240, 252, 255); FN = "C:/Windows/Fonts/bahnschrift.ttf"; FI = "C:/Windows/Fonts/cambriai.ttf"
raw = lambda p: (lambda d: None if d @ f < .15 else (W0/2 + K*(d @ r)/(d @ f), H0/2 - K*(d @ u)/(d @ f)))(np.asarray(p, float) - eye)
def fly(v):
    """(distance to the first bounce, to the rest, air time, points as (x, z)) from the hand."""
    x, z, vx, vz, dt = 0., 1.58, v*math.cos(TH), v*math.sin(TH), 1/240; P = [(x, z)]; first = None; t = 0
    while t < 6:
        t += dt; vz -= G*dt; x += vx*dt; z += vz*dt
        if z <= .06:
            z = .06; first = first or (x, t); vx *= .65; vz *= -.35
            if math.hypot(vx, vz) < 1.2: break
        P.append((x, z))
    return first[0], x, first[1], P
def solve(d):
    a, b = 2., 30.
    for _ in range(26):
        m = (a+b)/2; a, b = (m, b) if fly(m)[1] < d else (a, m)
    return b, *fly(b)
ease = lambda x: (lambda c: c*c*(3-2*c))(min(max(x, 0), 1))
KEYS = [(0, 9.0, -1.2), (.9, 9.0, -1.2), (1.9, 15.5, .3), (3.0, 15.5, .3), (3.7, 12.0, 1.0), (5.0, 12.0, 1.0)]
def aim(t):
    for A, B in zip(KEYS, KEYS[1:]):
        if t <= B[0]: k = ease((t-A[0])/(B[0]-A[0])); return A[1]+(B[1]-A[1])*k, A[2]+(B[2]-A[2])*k
    return KEYS[-1][1:]
fwd = np.array([f[0], f[1], 0]); fwd /= np.linalg.norm(fwd); rt = np.cross(fwd, [0, 0, 1])
def frame(t):
    dist, lat = aim(t); goal = eye + fwd*dist + rt*lat; goal[2] = 0
    cx, cy = raw(goal); ox = min(max(cx-CW/2, 0), W0-CW); oy = min(max(cy-CH/2, 0), H0-CH)
    pj = lambda p: (lambda q: q and ((q[0]-ox)*Z, (q[1]-oy)*Z))(raw(p))
    hand = eye + f*.35 + r*.18 - u*.12; flat = goal-hand; flat[2] = 0; d = np.linalg.norm(flat); a = flat/d; s = np.cross(a, [0, 0, 1])
    v, x1, xr, ta, P = solve(d); wp = lambda x, z, y=0: tuple(hand*[1, 1, 0] + a*x + s*y + np.array([0, 0, z]))
    L = Image.new("RGBA", (OW*S, OH*S), (0, 0, 0, 0)); D = ImageDraw.Draw(L)
    def ln(q, w, c, al=255, k=1.):
        q = q[:max(1, int(len(q)*k))]
        for A, B in zip(q, q[1:]):
            if A and B: D.line([A, B], fill=c+(al,), width=round(w*S))
    def tx(x, y, s_, px, c=WHITE, fn=FN, al=255, k=1.):
        s_ = s_[:math.ceil(len(s_)*k)]; F = ImageFont.truetype(fn, px*S)
        D.text((x+S, y+S), s_, font=F, fill=(8, 18, 30, int(al*.7))); D.text((x, y), s_, font=F, fill=c+(al,))
    g = lambda t0, dur=.3: ease((t-t0)/dur)               # each piece draws itself in, in turn
    # the true path, and where it bounces and stops
    pts = [pj(wp(*p)) for p in P[::3]]; ln(pts, 2.4, MINT, 255, g(.05, .35))
    ring = lambda x, R, w, c, al, k: ln([pj(wp(x+R*math.cos(q), .02, R*math.sin(q))) for q in np.linspace(0, 6.2832, 49)], w, c, al, k)
    if g(.3) > 0: ring(x1, .22, 1.4, WHITE, 200, g(.3)); ring(xr, .5, 3, MINT, 255, g(.3))
    X, Y = pj(wp(xr, .02))
    if g(.35) > 0:
        for p, q in (((-9, 0), (-3, 0)), ((3, 0), (9, 0)), ((0, -9), (0, -3)), ((0, 3), (0, 9))): D.line([X+p[0]*S, Y+p[1]*S, X+q[0]*S, Y+q[1]*S], fill=(255,)*4, width=2*S)
        ex = pj(wp(xr, .02, .5))[0]; tx(ex+14*S, Y-17*S, f"{xr:.1f} m", 23, WHITE, al=int(255*g(.35)))
    # floor ruler
    n = xr*g(.35, .4)
    if n > 1.5:
        ln([pj(wp(1.5, .02)), pj(wp(n, .02))], 1.1, WHITE, 150)
        for m in range(2, int(n)+1): w = .22 if m % 5 == 0 else .1; ln([pj(wp(m, .02, -w)), pj(wp(m, .02, w))], 1.2, WHITE, 190)
    # the side view: the same flight, to scale, with what is being worked out
    k = g(.55, .5)
    if k > 0:
        sc = 290*S/xr; bx, by = X-375*S, Y-34*S; q = lambda x, z: (bx+x*sc, by-z*sc)
        ln([q(0, 0), q(xr*k, 0)], 1.2, WHITE, 210); ln([q(*p) for p in P[::4]], 1.8, MINT, 255, k)
        top = max(P, key=lambda p: p[1])
        if g(.8) > 0:
            z0 = P[0][1]; R = xr*.17; ln([q(0, z0), q(R*1.5, z0)], 1, WHITE, 170); ln([q(R*math.cos(e), z0+R*math.sin(e)) for e in np.linspace(0, TH, 14)], 1.4, WHITE, 230, g(.8))
            tx(q(R*.35, 0)[0], q(0, z0)[1]+3*S, f"{math.degrees(TH):.0f}°", 13, al=int(255*g(.8)))
            for z in np.arange(0, top[1]*g(.8), top[1]/9): ln([q(top[0], z), q(top[0], min(z+top[1]/18, top[1]))], 1, WHITE, 200)
            tx(q(top[0], 0)[0]+5*S, q(0, top[1]*.55)[1], f"{top[1]:.1f} m", 13, al=int(255*g(.8)))
        if g(1.0) > 0:
            tx(bx, by+10*S, f"x = v·cosθ·t", 19, WHITE, FI, k=g(1.0)); tx(bx+94*S, by+13*S, f"= {v:.1f} · {math.cos(TH):.2f} · {ta:.2f}", 14, WHITE, k=g(1.1))
            tx(bx, by+36*S, f"= {x1:.1f} m", 15, MINT, k=g(1.2)); tx(bx+72*S, by+36*S, f"+ roll {xr-x1:.1f} m", 15, WHITE, k=g(1.25))
    big = src.crop((round(ox), round(oy), round(ox)+CW, round(oy)+CH)).resize((OW*S, OH*S), Image.BICUBIC).convert("RGBA")
    dark = Image.new("RGBA", L.size, (6, 16, 28, 0)); dark.putalpha(L.getchannel("A").filter(ImageFilter.BoxBlur(9*S)).point(lambda a: min(150, a*2)))
    big.alpha_composite(dark); big.alpha_composite(L); return big.convert("RGB")
if __name__ == "__main__":
    for n, t in (("near", .88), ("far", 2.6), ("mid", 4.6)): frame(t).save(f"{H}/aim_live_{n}.png")
    ff = subprocess.Popen(["ffmpeg", "-y", "-loglevel", "error", "-f", "rawvideo", "-pix_fmt", "rgb24", "-s", f"{OW}x{OH}", "-r", "24", "-i", "-", "-c:v", "libx264", "-threads", "2", "-pix_fmt", "yuv420p", "-crf", "18", H+"/aim_live.mp4"], stdin=subprocess.PIPE)
    for i in range(24*5): ff.stdin.write(frame(i/24).resize((OW, OH), Image.LANCZOS).tobytes())
    ff.stdin.close(); print("ffmpeg", ff.wait())
