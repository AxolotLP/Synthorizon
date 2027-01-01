out vec4 color;

// Without the bends that the graphics card makes between two bands
float smooth_band(float x) {
    float n = float(textureSize(u_bands, 0).x);
    float at = clamp(x, 0.008, 0.992) * n - 0.5;
    float f = fract(at);
    return band((floor(at) + f * f * (3.0 - 2.0 * f) + 0.5) / n);
}

// Night sky, sun and distant mountains made of the spectrum
void main() {
    vec2 p = (u_origin_uv() * 2.0 - 1.0) * vec2(u_size.x / u_size.y, 1.0);
    float up = p.y - HORIZON;
    vec3 c = mix(u_colors[0] * 1.0, u_colors[0] * 0.25, clamp(up * 0.9, 0.0, 1.0));
    c += u_colors[1] * exp(-abs(up) * 3.6) * (0.30 + 0.35 * u_bass);

    // Stars twinkle with the high notes
    vec2 grid = p * 26.0;
    vec2 cell = floor(grid);
    float h = hash(cell);
    if (h > 0.90) {
        vec2 at = fract(grid) - 0.5 - (vec2(hash(cell + 3.1), hash(cell + 7.7)) - 0.5) * 0.7;
        float blink = 0.45 + 0.35 * sin(u_time * (1.0 + h * 3.0) + h * 90.0) + u_treble * 1.2;
        c += vec3(0.9, 0.95, 1.0) * smoothstep(0.075 * (0.5 + h * 0.5), 0.0, length(at)) * blink
            * smoothstep(0.05, 0.6, up);
    }

    // Sun with stripes, swells with the bass
    float r = 0.47 + 0.05 * u_bass + 0.02 * u_beat;
    vec2 s = p - vec2(0.0, HORIZON + 0.36);
    float d = length(s);
    float px = 2.0 / u_size.y;
    float disc = smoothstep(px, -px, d - r);
    float k = clamp((s.y + r) / (2.0 * r), 0.0, 1.0);
    vec3 sun = mix(u_colors[1], u_colors[3], smoothstep(0.1, 0.85, k)) * (1.0 + 0.25 * u_beat);
    float stripe = fract(k * 11.0 - u_time * 0.12);
    float gap = mix(0.62, 0.0, smoothstep(0.0, 0.62, k));
    float edge = px * 11.0 / (2.0 * r);
    disc *= 1.0 - smoothstep(edge, -edge, abs(stripe - 0.5) - gap * 0.5);
    c = mix(c, sun, disc);
    c += u_colors[1] * exp(-max(d - r, 0.0) * 5.0) * (1.0 - disc) * (0.32 + 0.45 * u_beat);

    // Mountains on the horizon show the spectrum, low notes in the middle
    vec3 haze = u_colors[1] * (0.30 + 0.35 * u_bass) + u_colors[0] * 0.6;
    for (int i = 0; i < 2; i++) {
        float far = float(1 - i);
        // Rounded in the middle, where both sides meet. A sharp bend would show as a line there
        float x = length(vec2(p.x / (u_size.x / u_size.y), 0.05));
        float v = smooth_band(x * (0.95 - 0.25 * far) + 0.2 * far);
        float drift = u_time * (0.10 + 0.06 * far);
        float rough = 0.6 + 0.4 * sin(p.x * 23.0 + far * 9.0 + drift) * sin(p.x * 9.0 + 2.0 + far * 4.0 - drift * 0.7);
        float height = 0.02 + v * (0.30 + 0.12 * far) * rough * smoothstep(-0.12, 0.25, x);
        float e = up - height;
        // The foot disappears in the same haze as the end of the landscape
        vec3 body = mix(u_colors[0] * (0.22 + 0.25 * far), haze, smoothstep(0.05, -0.03, up) * 0.85);
        c = mix(c, body, smoothstep(px, -px, e));
        c += u_colors[2] * (exp(-abs(e) * 190.0) + 0.22 * exp(-abs(e) * 22.0)) * (1.0 - 0.6 * far);
    }
    color = vec4(c, 1.0);
}
