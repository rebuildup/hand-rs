"""Compare open-hand cross sections of two study sequences (mm)."""
import sys
from pathlib import Path
import numpy as np

old, new = map(Path, sys.argv[1:])
vertices = np.fromfile("assets/right.bin", "<f4", offset=8, count=4224*10).reshape(-1, 10)
faces = np.fromfile("assets/right.bin", "<u4", offset=8+4224*40).reshape(-1, 4)
joints = np.loadtxt(new.with_suffix(".joints.csv"), delimiter=",").reshape(144, 5, 5, 7)
skins = [np.memmap(p, "<f4", "r").reshape(-1, 4224, 3) for p in (old, new)]
frame = 62
for digit in range(1, 5):
    joint = joints[frame, digit, :, :3]
    axis = joint[2] - joint[1]
    axis /= np.linalg.norm(axis)
    lateral = np.cross(axis, joint[3] - joint[2])
    lateral /= np.linalg.norm(lateral)
    selected = faces[vertices[faces, 3+digit].min(1) > .7]
    values = []
    for skin in skins:
        start = skin[frame, selected]
        end = np.roll(start, -1, axis=1)
        for offset in [-15., 0., 11.]:
            a = (start - joint[2]) @ axis - offset
            b = (end - joint[2]) @ axis - offset
            cut = np.signbit(a) != np.signbit(b)
            t = (a[cut] / (a[cut] - b[cut]))[:, None]
            section = start[cut] + (end[cut] - start[cut]) * t
            values.append(np.ptp(section @ lateral))
    print(digit, np.array(values).round(2))
