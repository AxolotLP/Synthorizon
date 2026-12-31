out vec2 v_cell;
out float v_depth;
out float v_height;

const int COLUMNS = 44;
const int ROWS = 48;

// Valley between mountains that grow with the music
float height(vec2 at, float row) {
    float side = max(abs(at.x) - 2.0, 0.0);
    float shape = hash(vec2(at.x + 60.0, mod(row, 512.0)));
    float v = band(side / 20.0);
    float wall = min(side * 0.55, 1.0) * (1.0 + side * 0.06);
    return wall * (0.18 + shape * 0.55 + v * (0.5 + shape * 2.6)) + u_beat * 0.05 * wall;
}

void main() {
    int quad = gl_VertexID / 6;
    int corner = gl_VertexID % 6;
    vec2 c = corner == 0 ? vec2(0, 0) : corner == 1 || corner == 3 ? vec2(1, 0)
        : corner == 2 || corner == 5 ? vec2(0, 1) : vec2(1, 1);
    // From back to front and from the edges to the middle, so near things cover distant ones
    int column = quad % COLUMNS;
    column = column % 2 == 0 ? column / 2 : COLUMNS - 1 - column / 2;
    float row = float(ROWS - 1 - quad / COLUMNS) + c.y;
    float x = float(column) + c.x - float(COLUMNS) / 2.0;
    float travel = floor(u_travel);
    float z = row - fract(u_travel) + 0.35;
    float h = height(vec2(x, 0.0), row + travel);
    v_cell = vec2(x, row);
    v_depth = z;
    v_height = h;
    float w = max(z, 0.05);
    float aspect = u_size.x / u_size.y;
    gl_Position = vec4(x * 1.25 / aspect, (h - 1.25) * 1.25 + HORIZON * w, 0.0, w);
}
