// Shared by all scenes
uniform vec2 u_size;
uniform float u_time;
uniform float u_travel;
uniform float u_bass;
uniform float u_treble;
uniform float u_beat;
// Dark, first and second neon color, sun
uniform vec3 u_colors[4];
// Row 0: bands, row 1: peaks
uniform sampler2D u_bands;
uniform sampler2D u_wave;

const float HORIZON = -0.06;
const float DEPTH = 46.0;

float band(float x) { return texture(u_bands, vec2(clamp(x, 0.008, 0.992), 0.25)).r; }
float peak(float x) { return texture(u_bands, vec2(clamp(x, 0.008, 0.992), 0.75)).r; }
float hash(vec2 p) {
    p = fract(p * vec2(123.34, 456.21));
    p += dot(p, p + 45.32);
    return fract(p.x * p.y);
}
