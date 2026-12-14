#version 330 core
layout(location=0) in vec3 position;
layout(location=1) in vec3 normal;
layout(location=2) in vec4 rest_palm;
uniform mat4 clip_from_hand;
uniform mat3 normal_from_hand;
uniform float point_size;
out vec3 n;
out vec4 rest;
void main(){
    gl_Position = clip_from_hand * vec4(position,1.0);
    gl_PointSize = point_size;
    n = normal_from_hand * normal;
    rest = rest_palm;
}
