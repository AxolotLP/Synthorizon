in vec2 v_cell;
in float v_depth;
in float v_height;
out vec4 color;

void main() {
    vec2 d = abs(fract(v_cell - 0.5) - 0.5);
    vec2 w = fwidth(v_cell);
    vec2 near = d / max(w, 1e-5);
    float thick = 0.6 + u_size.y / 1400.0;
    vec2 lines = (1.0 - smoothstep(thick - 0.5, thick + 0.8, near)) * clamp(0.55 / max(w, 1e-5) * 0.25, 0.0, 1.0);
    float line = max(lines.x, lines.y);
    float glow = exp(-min(d.x, d.y) * 13.0) * 0.30;
    float fade = exp(-v_depth * 0.055);
    vec3 neon = mix(u_colors[1], u_colors[2], clamp(v_height * 0.55, 0.0, 1.0));
    vec3 ground = u_colors[0] * (0.10 + 0.10 * v_height);
    vec3 c = ground + neon * (line * (0.95 + 0.7 * u_beat) + glow * (0.6 + 1.2 * u_bass)) * fade;
    // Haze at the horizon
    c = mix(c, u_colors[1] * (0.30 + 0.35 * u_bass) + u_colors[0] * 0.6, smoothstep(0.55, 1.0, v_depth / DEPTH) * 0.85);
    color = vec4(c, 1.0);
}
