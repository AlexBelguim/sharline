"""DK2, the tallyman: see `frame_docker.py`."""
from frame_docker import *  # noqa: F401,F403
import frame_docker as D

PREFIX = "DK2"
LOOK = D.look("tallyman")


def build(k):
    D.build(k, "tallyman")
