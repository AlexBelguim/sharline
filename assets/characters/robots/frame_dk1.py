"""DK1, the lasher: see `frame_docker.py`."""
from frame_docker import *  # noqa: F401,F403
import frame_docker as D

PREFIX = "DK1"
LOOK = D.look("lasher")


def build(k):
    D.build(k, "lasher")
