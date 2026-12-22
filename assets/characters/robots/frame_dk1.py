"""DK1, the lasher: see `frame_docker.py`."""
from frame_docker import *  # noqa: F401,F403
import frame_docker as D

PREFIX = "DK1"
GUN_OFFSET = (0.11, 0.02, 0.12)  # for frames.ron `gun_offset`: keeps the stock out of the chest (hold_docker.py)
LOOK = D.look("lasher")


def build(k):
    D.build(k, "lasher")
