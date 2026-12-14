"""Native hand-only GLB. Export a pose or bake an interval as morph targets."""
import argparse
import json
from pathlib import Path
from struct import pack
import numpy as np
from hand_native import Model, CLIPS


class Glb:
    def __init__(self):
        self.buf = bytearray()
        self.doc = dict(asset=dict(version='2.0', generator='hand-motion'),
                        scene=0, scenes=[dict(nodes=[])], nodes=[], meshes=[],
                        bufferViews=[], accessors=[])

    def data(self, array, bounds=False):
        a = np.ascontiguousarray(array)
        blob = a.tobytes()
        views = self.doc['bufferViews']
        views.append(dict(buffer=0, byteOffset=len(self.buf), byteLength=len(blob)))
        self.buf.extend(blob)
        attr = dict(bufferView=len(views)-1, count=len(a),
                    type='SCALAR' if a.ndim == 1 else 'VEC3',
                    componentType=5125 if a.dtype.kind == 'u' else 5126)
        if bounds:
            attr['min'] = np.atleast_1d(a.min(axis=0)).tolist()
            attr['max'] = np.atleast_1d(a.max(axis=0)).tolist()
        accessors = self.doc['accessors']
        accessors.append(attr)
        return len(accessors)-1

    def save(self, path):
        self.doc['buffers'] = [dict(byteLength=len(self.buf))]
        header = json.dumps(self.doc, separators=(',', ':')).encode()
        header += b' ' * (-len(header) % 4)
        with path.open('wb') as f:
            f.write(pack('<4sIII4s', b'glTF', 2, 28+len(header)+len(self.buf),
                         len(header), b'JSON'))
            f.write(header)
            f.write(pack('<I4s', len(self.buf), b'BIN\0'))
            f.write(self.buf)


def export(model, clip, path, times):
    g = Glb()
    keys = len(times)-1
    if keys:
        # First sample is the base. Each successive shape has one weight of 1.
        t = g.data(np.array(times-times[0], '<f4'), bounds=True)
        weights = np.eye(keys+1, dtype='<f4')[:, 1:].ravel()
        w = g.data(weights)
        channels = []
        g.doc['animations'] = [dict(name=clip, channels=channels,
                                    samplers=[dict(input=t, output=w, interpolation='LINEAR')])]
    base = {}
    for i, time in enumerate(times):
        hands = model.sample(clip, time)
        if i and hands.keys() != base.keys():
            raise ValueError('Changing number of hands')
        for side, mesh in hands.items():
            src = np.frombuffer(mesh.vertices, np.float32).reshape(-1, 10)
            xyz = src[:, :3] * np.float32(.001)
            norm = src[:, 3:6]
            if not i:
                node = len(g.doc['nodes'])
                attrs = dict(POSITION=g.data(xyz.astype('<f4'), True),
                             NORMAL=g.data(norm.astype('<f4')))
                indices = np.frombuffer(mesh.indices, np.uint32).astype('<u4')
                prim = dict(attributes=attrs, indices=g.data(indices))
                obj = dict(name=side, primitives=[prim])
                if keys:
                    obj['weights'] = [0.]*keys
                    prim['targets'] = []
                    channels.append(dict(sampler=0, target=dict(node=node, path='weights')))
                g.doc['meshes'].append(obj)
                instance = dict(name=side, mesh=node)
                # Desktop scenes are Z-up. Map world up to glTF's +Y.
                if clip in ('typing', 'writing', 'phone', 'piano', 'pads', 'mixer'):
                    instance['rotation'] = [-.5**.5, 0., 0., .5**.5]
                g.doc['nodes'].append(instance)
                g.doc['scenes'][0]['nodes'].append(node)
                base[side] = xyz, norm, prim, mesh.indices
            else:
                xyz0, norm0, prim, indices0 = base[side]
                if indices0 != mesh.indices:
                    raise ValueError('Changing topology')
                prim['targets'].append(dict(POSITION=g.data((xyz-xyz0).astype('<f4'), True),
                                            NORMAL=g.data((norm-norm0).astype('<f4'))))
    g.save(path)


if __name__ == '__main__':
    p = argparse.ArgumentParser(description=__doc__)
    p.add_argument('clip', choices=CLIPS)
    p.add_argument('path', type=Path)
    p.add_argument('--start', type=float, default=0)
    p.add_argument('--end', type=float)
    p.add_argument('--fps', type=int, default=12)
    p.add_argument('--detail', type=int, choices=(1, 2, 3), default=1)
    a = p.parse_args()
    if a.end is None:
        times = np.array([a.start])
    else:
        if a.end <= a.start or a.fps <= 0 or a.fps > 240:
            p.error('Expected end > start and fps in 1..240')
        steps = max(1, round((a.end-a.start)*a.fps))
        if steps > 240:
            p.error('Too many morph targets. Reduce fps or split the interval.')
        times = np.linspace(a.start, a.end, steps+1)
    with Model(a.detail) as model:
        export(model, a.clip, a.path, times)
