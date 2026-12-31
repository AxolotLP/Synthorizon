out vec4 color;

float wave(float x) { return texture(u_wave, vec2(clamp(x, 0.001, 0.999), 0.5)).r * 2.0 - 1.0; }

// The sound itself as shining lines
void main() {
    vec2 uv = u_origin_uv();
    float aspect = u_size.x / u_size.y;
    vec2 p = vec2((uv.x * 2.0 - 1.0) * aspect, uv.y * 2.0 - 1.0);
    vec3 c = u_colors[0] * (0.20 + 0.35 * exp(-abs(p.y) * 1.8)) * (0.6 + 1.1 * u_bass);
    float ends = smoothstep(0.0, 0.22, uv.x) * smoothstep(1.0, 0.78, uv.x);
    float wide = max(3.0, u_size.y / 200.0) * 2.0 / u_size.y;
    for (int i = 0; i < 5; i++) {
        float n = float(i);
        float size = (0.72 - n * 0.11) * ends * (i % 2 == 0 ? 1.0 : -1.0);
        // Distance to the curve: nearest of a few short pieces of it
        float d = 9.0;
        vec2 last = vec2(0.0);
        for (int k = -5; k <= 5; k++) {
            float x = uv.x + float(k) * wide / (2.0 * aspect);
            float swing = sin(x * (3.0 + n * 0.8) + u_time * (0.5 + n * 0.17) + n * 1.3);
            float shift = (n - 2.0) * 0.018;
            vec2 q = vec2((x * 2.0 - 1.0) * aspect, wave(x + shift) * size + swing * ends * (0.06 + 0.12 * u_bass));
            if (k > -5) {
                vec2 a = p - last, b = q - last;
                d = min(d, length(a - b * clamp(dot(a, b) / dot(b, b), 0.0, 1.0)));
            }
            last = q;
        }
        vec3 tint = i == 0 ? u_colors[2] : i == 1 ? u_colors[1] : i == 2 ? u_colors[3]
            : i == 3 ? u_colors[2] : u_colors[1];
        float px = 2.0 / u_size.y;
        float thick = (3.2 - n * 0.4) * u_size.y / 1000.0 * px;
        float core = smoothstep(thick + px, thick - px * 0.5, d);
        float near = exp(-max(d - thick, 0.0) * 42.0) * 0.55 + exp(-d * 11.0) * 0.16;
        float bright = (0.3 + 0.7 * ends) * (1.0 - n * 0.14) * (0.85 + 0.6 * u_beat);
        c += (tint * near + mix(tint, vec3(1.0), 0.45) * core) * bright;
    }
    // Sparks rise with the high notes
    vec2 g = vec2(p.x * 9.0, p.y * 9.0 - u_time * 0.5);
    vec2 cell = floor(g);
    float h = hash(cell);
    if (h > 0.86) {
        vec2 at = fract(g) - 0.5 - (vec2(hash(cell + 1.7), hash(cell + 5.3)) - 0.5) * 0.8;
        c += u_colors[2] * smoothstep(0.05, 0.0, length(at)) * (0.10 + u_treble * 1.6);
    }
    color = vec4(1.0 - exp(-c * 1.35), 1.0);
}
