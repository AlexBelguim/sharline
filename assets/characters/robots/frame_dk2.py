"""DK2, the tallyman: see `frame_docker.py`."""
from frame_docker import *  # noqa: F401,F403
import frame_docker as D

PREFIX = "DK2"
GUN_OFFSET = (0.05, -0.09, 0.10)  # for frames.ron `gun_offset`: keeps the stock out of the chest (hold_docker.py)
LOOK = D.look("tallyman")


def build(k):
    D.build(k, "tallyman")
