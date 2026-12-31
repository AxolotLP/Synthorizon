out vec4 color;

// Glowing bars with falling peaks and a reflection
void main() {
    vec2 uv = u_origin_uv();
    float floor_y = 0.24;
    vec3 c = u_colors[0] * (0.16 + 0.5 * exp(-abs(uv.y - floor_y) * 5.0)) * (0.7 + 0.8 * u_bass);
    bool mirrored = uv.y < floor_y;
    float y = mirrored ? (floor_y - uv.y) * 1.8 : uv.y - floor_y;
    y /= 0.70;
    float n = 48.0;
    float x = (uv.x - 0.04) / 0.92 * n;
    float light = 0.0;
    vec3 sum = vec3(0.0);
    if (x > 0.0 && x < n) {
        float i = (floor(x) + 0.5) / n;
        float v = band(i);
        float top = peak(i);
        vec2 px = vec2(n / 0.92 / u_size.x, 1.0 / 0.70 / u_size.y);
        float inside = smoothstep(0.38 + px.x, 0.38 - px.x, abs(fract(x) - 0.5));
        // Segments like on an old stereo
        float seg = 34.0;
        float gaps = smoothstep(0.42 + px.y * seg, 0.42 - px.y * seg, abs(fract(y * seg) - 0.5));
        float level = ceil(v * seg) / seg;
        float on = step(y, level);
        vec3 tint = y < 0.5 ? mix(u_colors[1], u_colors[2], y * 2.0) : mix(u_colors[2], u_colors[3], y * 2.0 - 1.0);
        sum += tint * inside * gaps * (on * (1.0 + 0.35 * u_beat) + 0.045);
        float cap = abs(y - (ceil(top * seg) + 0.5) / seg);
        sum += u_colors[3] * inside * step(cap, 0.5 / seg) * gaps * step(0.02, top);
        // Light around the bars
        float over = max(y - v, 0.0);
        sum += tint * exp(-over * 9.0) * v * 0.22;
    }
    if (mirrored) {
        sum *= 0.32 * exp(-y * 2.4);
    }
    c += sum;
    c += u_colors[1] * exp(-abs(uv.y - floor_y) * u_size.y * 0.35) * 0.8;
    color = vec4(c, 1.0);
}
