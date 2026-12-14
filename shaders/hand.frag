#version 330 core
in vec3 n;
in vec4 rest;
uniform int style;
out vec4 color;

float isoline(float distance_mm){
    float phase = distance_mm / 3.5;
    float width = max(fwidth(phase),0.01);
    return 1.0-smoothstep(0.025,0.025+width,abs(fract(phase)-0.5));
}

void main(){
    vec3 N = normalize(n);
    float facing = max(0.0,N.z);
    vec3 light = normalize(vec3(-0.68,0.86,0.49));
    float key = max(dot(N,light),0.0);
    float edge = pow(1.0-facing,3.5);
    float gloss = pow(max(dot(N,normalize(light+vec3(0,0,1))),0.0),22.0);
    vec3 c;
    if(style==0){
        vec3 clay = mix(vec3(0.79,0.72,0.67),vec3(0.93,0.89,0.81),rest.w);
        c = clay*(0.11 + 0.70*key + 0.13*facing) + 0.10*gloss
            + vec3(0.27,0.36,0.47)*edge;
    }else if(style==1){
        // Measured on the undeformed surface so bands stay on the same patch.
        float stripe = isoline(length(rest.xyz-vec3(19.0,28.0,-24.0)));
        vec3 ink = mix(vec3(0.05,0.18,0.24),vec3(0.14,0.72,0.77),stripe);
        c = ink*(0.29+0.66*key+0.24*facing)+vec3(0.05,0.16,0.16)*edge;
    }else{
        if(facing<=0.0 || distance(gl_PointCoord,vec2(0.5))>0.50) discard;
        c = mix(vec3(0.75,0.12,0.03),vec3(1.0,0.79,0.46),key)
            * (0.37+0.60*facing);
    }
    color = vec4(sqrt(c),1.0);
}
