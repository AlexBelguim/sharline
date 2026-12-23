"""The orb shotgun: builds orb_shotgun_shape.py and bakes it, with the orb rifle's own build script and light.

  sh ../gunlib/blender_run.sh build_orb_shotgun.py [--clay] [--views=front,right] [--dry] [--no-pictures]"""
import os

HERE = os.path.dirname(os.path.abspath(__file__))
_B = os.path.join(HERE, "..", "orb_rifle", "build_orb_rifle.py")
_s = open(_B, encoding="utf-8").read().replace("orb_rifle", "orb_shotgun").replace("ORBRIFLE", "ORBSHOT").replace("radius=0.043", "radius=0.046")
exec(compile(_s, _B, "exec"), globals())
