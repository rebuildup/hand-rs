// Vertex buffer layout, not a storage buffer. Stride 40, offsets 0 / 12 / 24.
struct Camera {
    clip_from_hand: mat4x4f,
    normal_from_hand: mat4x4f,
}
@group(0) @binding(0) var<uniform> camera: Camera;

struct Surface {
    @builtin(position) position: vec4f,
    @location(0) normal: vec3f,
    @location(1) rest_palm: vec4f,
}

@vertex fn vs_main(
    @location(0) position: vec3f,
    @location(1) normal: vec3f,
    @location(2) rest_palm: vec4f,
) -> Surface {
    return Surface(camera.clip_from_hand * vec4f(position, 1.0),
                   (camera.normal_from_hand * vec4f(normal, 0.0)).xyz,
                   rest_palm);
}

@fragment fn fs_main(s: Surface) -> @location(0) vec4f {
    let n = normalize(s.normal);
    let key = max(dot(n, normalize(vec3f(-0.68, 0.86, 0.49))), 0.0);
    let stripe = length(s.rest_palm.xyz - vec3f(19,28,-24)) / 3.5;
    let line = 1.0 - smoothstep(0.025, 0.025 + max(fwidth(stripe),0.01),
                                abs(fract(stripe) - 0.5));
    let ink = mix(vec3f(0.05,0.18,0.24), vec3f(0.14,0.72,0.77), line);
    return vec4f(ink * (0.29 + 0.66 * key + 0.24 * max(n.z, 0.0)), 1.0);
}
