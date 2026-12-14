"""Small ctypes client. All bytes returned by sample() are owned by Python."""
import ctypes as c
import sys
from pathlib import Path
from typing import NamedTuple

CLIPS = ('study', 'grip', 'opposition', 'thumb_around', 'typing', 'writing',
         'phone', 'piano', 'pads', 'mixer', 'wave')


class _View(c.Structure):
    _fields_ = [('vertices', c.c_void_p), ('vertex_count', c.c_size_t),
                ('indices', c.c_void_p), ('index_count', c.c_size_t),
                ('joints', c.c_void_p)]


class Pose(c.Structure):
    """Angles in radians, then four normalized controls. All default to zero."""
    _fields_ = [('angles', (c.c_double * 3) * 5), ('wrist', c.c_double),
                ('roll', c.c_double), ('spread', c.c_double), ('opposition', c.c_double)]


class Mesh(NamedTuple):
    vertices: bytes
    indices: bytes
    joints: bytes


class Model:
    def __init__(self, detail=2, path=None):
        name = {'win32': 'hand_motion.dll', 'darwin': 'libhand_motion.dylib'}.get(
            sys.platform, 'libhand_motion.so')
        lib = self.lib = c.CDLL(str(path or Path(__file__).resolve().parents[1] /
                                  'target' / 'release' / name))
        lib.hm_abi_version.restype = c.c_uint32
        if lib.hm_abi_version() != 1:
            raise RuntimeError('Unsupported hand-motion ABI')
        lib.hm_create.argtypes = [c.c_uint32]
        lib.hm_create.restype = c.c_void_p
        lib.hm_destroy.argtypes = [c.c_void_p]
        lib.hm_destroy.restype = None
        lib.hm_sample.argtypes = [c.c_void_p, c.c_uint32, c.c_double, c.c_double]
        lib.hm_pose.argtypes = [c.c_void_p, c.c_uint32, c.POINTER(Pose), c.c_double]
        lib.hm_hand.argtypes = [c.c_void_p, c.c_uint32, c.POINTER(_View)]
        self.ptr = lib.hm_create(detail)
        if not self.ptr:
            raise ValueError('detail must be 1, 2 or 3')

    def __enter__(self):
        return self

    def __exit__(self, *_):
        self.close()

    def close(self):
        self.lib.hm_destroy(self.ptr)
        self.ptr = None

    def sample(self, clip, seconds, wrinkles=1.):
        if not self.lib.hm_sample(self.ptr, CLIPS.index(clip), seconds, wrinkles):
            raise ValueError((clip, seconds, wrinkles))
        return self._read()

    def pose(self, side, pose, wrinkles=1.):
        index = ('left', 'right').index(side)
        if not self.lib.hm_pose(self.ptr, index, c.byref(pose), wrinkles):
            raise ValueError('Invalid pose or wrinkle strength')
        return self._read()[side]

    def _read(self):
        hands = {}
        view = _View()
        for side, name in enumerate(('left', 'right')):
            if self.lib.hm_hand(self.ptr, side, c.byref(view)):
                hands[name] = Mesh(c.string_at(view.vertices, view.vertex_count * 40),
                                   c.string_at(view.indices, view.index_count * 4),
                                   c.string_at(view.joints, 60 * 4))
        return hands
