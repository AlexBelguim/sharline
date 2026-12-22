"""DK3, the winchman: see `frame_docker.py`."""
from frame_docker import *  # noqa: F401,F403
import frame_docker as D

PREFIX = "DK3"
SKELETON = dict(D.SKELETON, clavicle=0.194, upperarm=0.030, lowerarm=0.045)  # the heavy one
SCALE = 1.05  # the game shows it this much bigger than the other two
GUN_OFFSET = (0.03, 0.02, 0.12)  # for frames.ron `gun_offset`: keeps the stock out of the chest (hold_docker.py)
LOOK = D.look("winchman")


def build(k):
    D.build(k, "winchman")
