"""Cross-check the contact plan, rendered skin measurements and nail overlaps."""
from pathlib import Path
import sys
import numpy as np

prefix = Path(sys.argv[1])
def read(suffix, skip=0):
    return np.loadtxt(str(prefix)+suffix+'.csv', delimiter=',', skiprows=skip)

trace = read('-trace', 1)
loads = read('-loads', 1).reshape(176, 3, 17)
gap = read('-clearance')
patch = read('-patch')
bones = read('-bones').reshape(176, 5, 4, 3)
barrel = read('')
if trace.shape != (176, 13) or gap.shape != (176, 3) or patch.shape != (176, 5):
    raise ValueError('Unexpected frame or column count')
forces = trace[:, 6:9]
active = forces > 0
np.testing.assert_array_equal(patch[:,0], np.arange(176))
np.testing.assert_array_equal(np.isfinite(patch[:,1:4]), active)
np.testing.assert_allclose(np.linalg.norm(loads[:,:,5:8], axis=2), forces, atol=1e-8)
np.testing.assert_allclose(trace[:,3:6],barrel[:,:3]+4*barrel[:,3:],atol=1e-6)
np.testing.assert_allclose(trace[-1,1],2*np.pi,atol=1e-6)
assert (trace[54,3]-trace[22,3]) > 35
np.testing.assert_allclose(barrel[-1],barrel[0],atol=1e-7)
assert np.all(active[54:].sum(axis=1)>=2)
assert np.ptp(trace[:,2]) > .62
assert np.all(active[:,0])
assert np.array_equal(np.flatnonzero(~active[:,1:].any(axis=1)),np.arange(29,47))
assert np.max(np.ptp(np.linalg.norm(np.diff(bones,axis=2),axis=3),axis=0)) < 1e-6
assert gap[active].min() > -.35 and gap[active].max() < .06
assert gap[~active].min() > 0
assert np.nanmax(patch[:,1:4]) < .55
assert np.all(patch[:,4] == 0)
print('Active skin clearance (mm)', gap[active].min(), gap[active].max())
print('Max load-point errors (mm)', np.nanmax(patch[:,1:4], axis=0))
print('Tilt range (degrees)', np.degrees([trace[:,2].min(), trace[:,2].max()]))
