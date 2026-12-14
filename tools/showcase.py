"""Render three native OpenGL examples from a single sampled hand per frame."""
from pathlib import Path
from subprocess import Popen, PIPE
import sys
import moderngl as gl
import numpy as np
from PIL import Image
from hand_native import Model

shaders = Path(__file__).resolve().parents[1] / 'shaders'
out = Path(sys.argv[1])
ctx = gl.create_standalone_context(backend='egl')
ctx.enable(gl.DEPTH_TEST | gl.PROGRAM_POINT_SIZE)
program = ctx.program(vertex_shader=(shaders / 'hand.vert').read_text(),
                      fragment_shader=(shaders / 'hand.frag').read_text())
w, h = 480, 660
size = (3*w, h)
frame = ctx.simple_framebuffer(size, samples=4)
resolved = ctx.simple_framebuffer(size)
angle = -0.38
x, z = np.cos(angle), np.sin(angle)
rot = np.array([[x, 0, z], [0, 1, 0], [-z, 0, x]])
view = np.eye(4)
view[:3, :3] = rot
view[:3, 3] = -rot @ [9, 81, 19]
clip = np.diag([2/192, 2*w/(192*h), -1/500, 1]) @ view
program['clip_from_hand'].write(clip.T.astype('f4').tobytes())
program['normal_from_hand'].write(rot.T.astype('f4').tobytes())
program['point_size'].value = 1.6

with Model() as model:
    mesh = model.sample('wave', 0)['right']
    idx = ctx.buffer(mesh.indices)
    vbo = ctx.buffer(reserve=len(mesh.vertices), dynamic=True)
    attrs = [(vbo, '3f 3f 4f', 'position', 'normal', 'rest_palm')]
    faces = ctx.vertex_array(program, attrs, idx)
    points = ctx.vertex_array(program, attrs)

    def render(t):
        vbo.write(model.sample('wave', t)['right'].vertices)
        frame.use()
        frame.clear(.045, .057, .075)
        for style in range(3):
            ctx.viewport = (w*style, 0, w, h)
            program['style'].value = style
            if style == 2:
                points.render(gl.POINTS)
            else:
                faces.render()
        ctx.copy_framebuffer(resolved, frame)
        return resolved.read(components=3)

    if out.suffix == '.mp4':
        with Popen(['ffmpeg', '-v', 'error', '-y', '-f', 'rawvideo', '-pix_fmt',
                    'rgb24', '-s', f'{3*w}x{h}', '-framerate', '24', '-i', '-',
                    '-vf', 'vflip', '-c:v', 'libx264', '-threads', '3', '-crf', '16',
                    '-pix_fmt', 'yuv420p', '-movflags', '+faststart', str(out)], stdin=PIPE) as proc:
            for i in range(96):
                proc.stdin.write(render(i/24))
        if proc.returncode:
            raise SystemExit(proc.returncode)
    else:
        rgb = render(float(sys.argv[2]) if len(sys.argv)>2 else 1.05)
        Image.frombytes('RGB', size, rgb).transpose(Image.Transpose.FLIP_TOP_BOTTOM).save(out)
