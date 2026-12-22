"""DK3, the winchman: see `frame_docker.py`."""
from frame_docker import *  # noqa: F401,F403
import frame_docker as D

PREFIX = "DK3"
SKELETON = dict(D.SKELETON, clavicle=0.088)  # the heavy one
LOOK = D.look("winchman")


def build(k):
    D.build(k, "winchman")
