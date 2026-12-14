"""Compare the native frame interface against the existing studio bakes."""
from pathlib import Path
import sys
import numpy as np
from hand_native import Model, CLIPS

legacy, studies = map(Path, sys.argv[1:])
cases = [('grip', legacy / 'gestures', 24), ('opposition', legacy / 'thumb', 24),
         ('thumb_around', legacy / 'live', 100), ('typing', studies / 'typing', 40)]
cases += [(name, studies / name, 30) for name in CLIPS[5:]]
with Model() as model:
    for clip, prefix, fps in cases:
        ref = np.memmap(prefix.with_suffix('.fine'), dtype='<f4', mode='r')
        rows = ref.reshape(-1, 2 if clip == 'typing' else 1, 67554, 3)
        error = 0.
        for i, row in enumerate(rows):
            hands = model.sample(clip, i / fps)
            assert len(hands) == len(row)
            for hand, xyz in zip(hands.values(), row):
                p = np.frombuffer(hand.vertices, np.float32).reshape(-1, 10)
                assert np.isfinite(p).all()
                error = max(error, float(np.abs(p[:, :3] - xyz).max()))
        print(clip, len(rows), error, flush=True)
        assert error < .001
