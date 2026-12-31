//! Draws the scenes on the graphics card.
use eframe::glow::{self, HasContext};

use crate::analysis::{BANDS, State, WAVE};

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Scene {
    Horizon,
    Bars,
    Waves,
}

/// Dark, first and second neon color, sun
pub type Colors = [[f32; 3]; 4];

pub const THEMES: [Colors; 5] = [
    // Synthwave
    [
        [0.16, 0.03, 0.30],
        [1.00, 0.10, 0.62],
        [0.10, 0.85, 1.00],
        [1.00, 0.82, 0.25],
    ],
    // Matrix
    [
        [0.00, 0.14, 0.06],
        [0.02, 0.75, 0.25],
        [0.35, 1.00, 0.45],
        [0.75, 1.00, 0.55],
    ],
    // Fire
    [
        [0.22, 0.03, 0.02],
        [1.00, 0.16, 0.04],
        [1.00, 0.58, 0.08],
        [1.00, 0.90, 0.40],
    ],
    // Ocean
    [
        [0.01, 0.09, 0.24],
        [0.05, 0.42, 1.00],
        [0.15, 1.00, 0.85],
        [0.80, 1.00, 0.95],
    ],
    // Candy
    [
        [0.20, 0.08, 0.26],
        [0.72, 0.38, 1.00],
        [1.00, 0.52, 0.76],
        [1.00, 0.90, 0.80],
    ],
];

/// What to draw this time
#[derive(Clone)]
pub struct View {
    pub scene: Scene,
    pub colors: Colors,
    pub state: State,
    pub time: f32,
    /// How far we have flown over the landscape
    pub travel: f32,
}

pub struct Renderer {
    sky: glow::Program,
    land: glow::Program,
    bars: glow::Program,
    waves: glow::Program,
    empty: glow::VertexArray,
    bands: glow::Texture,
    wave: glow::Texture,
}

const LAND: i32 = 44 * 48 * 6;

impl Renderer {
    pub fn new(gl: &glow::Context) -> Result<Self, String> {
        const FULL: &str = include_str!("fullscreen.vert");
        // SAFETY: eframe has made the context current
        unsafe {
            let program = |v, f| program(gl, v, f);
            Ok(Self {
                sky: program(FULL, include_str!("sky.frag"))?,
                land: program(include_str!("land.vert"), include_str!("land.frag"))?,
                bars: program(FULL, include_str!("bars.frag"))?,
                waves: program(FULL, include_str!("waves.frag"))?,
                empty: gl.create_vertex_array()?,
                bands: texture(gl)?,
                wave: texture(gl)?,
            })
        }
    }

    /// `area` is left, bottom, width and height in pixels
    pub fn draw(&self, gl: &glow::Context, area: [i32; 4], v: &View) {
        let byte = |v: &f32| (v.clamp(0.0, 1.0) * 255.0).round() as u8;
        let bands: Vec<u8> = v
            .state
            .bands
            .iter()
            .chain(&v.state.peaks)
            .map(byte)
            .collect();
        let wave: Vec<u8> = v
            .state
            .wave
            .iter()
            .map(|v| byte(&(v * 0.5 + 0.5)))
            .collect();
        // SAFETY: called by egui with a current context, sizes match the data
        unsafe {
            gl.disable(glow::BLEND);
            gl.disable(glow::CULL_FACE);
            gl.disable(glow::DEPTH_TEST);
            gl.bind_vertex_array(Some(self.empty));
            gl.pixel_store_i32(glow::UNPACK_ALIGNMENT, 1);
            upload(gl, 0, self.bands, BANDS, 2, &bands);
            upload(gl, 1, self.wave, WAVE, 1, &wave);
            let run = |p: glow::Program, count: i32| {
                gl.use_program(Some(p));
                let at = |name: &str| gl.get_uniform_location(p, name);
                gl.uniform_1_i32(at("u_bands").as_ref(), 0);
                gl.uniform_1_i32(at("u_wave").as_ref(), 1);
                gl.uniform_2_f32(at("u_origin").as_ref(), area[0] as f32, area[1] as f32);
                gl.uniform_2_f32(at("u_size").as_ref(), area[2] as f32, area[3] as f32);
                gl.uniform_1_f32(at("u_time").as_ref(), v.time);
                gl.uniform_1_f32(at("u_travel").as_ref(), v.travel);
                gl.uniform_1_f32(at("u_bass").as_ref(), v.state.bass);
                gl.uniform_1_f32(at("u_treble").as_ref(), v.state.treble);
                gl.uniform_1_f32(at("u_beat").as_ref(), v.state.beat);
                let colors = at("u_colors[0]").or_else(|| at("u_colors"));
                gl.uniform_3_f32_slice(colors.as_ref(), v.colors.as_flattened());
                gl.draw_arrays(glow::TRIANGLES, 0, count);
            };
            match v.scene {
                Scene::Horizon => {
                    run(self.sky, 3);
                    run(self.land, LAND);
                }
                Scene::Bars => run(self.bars, 3),
                Scene::Waves => run(self.waves, 3),
            }
            gl.bind_vertex_array(None);
            gl.active_texture(glow::TEXTURE0);
            gl.enable(glow::BLEND);
        }
    }

    pub fn destroy(&self, gl: &glow::Context) {
        // SAFETY: the context is still current, nothing is used afterwards
        unsafe {
            for p in [self.sky, self.land, self.bars, self.waves] {
                gl.delete_program(p);
            }
            gl.delete_vertex_array(self.empty);
            gl.delete_texture(self.bands);
            gl.delete_texture(self.wave);
        }
    }
}

unsafe fn program(gl: &glow::Context, vert: &str, frag: &str) -> Result<glow::Program, String> {
    let version = if gl.version().is_embedded {
        "#version 300 es\nprecision highp float;\nprecision highp int;\n"
    } else {
        "#version 330\n"
    };
    // The picture does not have to begin in the corner of the window
    let origin = "uniform vec2 u_origin;\n\
                  vec2 u_origin_uv() { return (gl_FragCoord.xy - u_origin) / u_size; }\n";
    unsafe {
        let p = gl.create_program()?;
        for (kind, extra, source) in [
            (glow::VERTEX_SHADER, "", vert),
            (glow::FRAGMENT_SHADER, origin, frag),
        ] {
            let s = gl.create_shader(kind)?;
            let shared = include_str!("scene.glsl");
            gl.shader_source(s, &format!("{version}{shared}{extra}{source}"));
            gl.compile_shader(s);
            if !gl.get_shader_compile_status(s) {
                return Err(gl.get_shader_info_log(s));
            }
            gl.attach_shader(p, s);
            gl.delete_shader(s);
        }
        gl.link_program(p);
        if gl.get_program_link_status(p) {
            Ok(p)
        } else {
            Err(gl.get_program_info_log(p))
        }
    }
}

unsafe fn texture(gl: &glow::Context) -> Result<glow::Texture, String> {
    unsafe {
        let t = gl.create_texture()?;
        gl.bind_texture(glow::TEXTURE_2D, Some(t));
        for (key, value) in [
            (glow::TEXTURE_MIN_FILTER, glow::LINEAR),
            (glow::TEXTURE_MAG_FILTER, glow::LINEAR),
            (glow::TEXTURE_WRAP_S, glow::CLAMP_TO_EDGE),
            (glow::TEXTURE_WRAP_T, glow::CLAMP_TO_EDGE),
        ] {
            gl.tex_parameter_i32(glow::TEXTURE_2D, key, value as i32);
        }
        Ok(t)
    }
}

unsafe fn upload(gl: &glow::Context, unit: u32, t: glow::Texture, w: usize, h: usize, data: &[u8]) {
    unsafe {
        gl.active_texture(glow::TEXTURE0 + unit);
        gl.bind_texture(glow::TEXTURE_2D, Some(t));
        gl.tex_image_2d(
            glow::TEXTURE_2D,
            0,
            glow::R8 as i32,
            w as i32,
            h as i32,
            0,
            glow::RED,
            glow::UNSIGNED_BYTE,
            glow::PixelUnpackData::Slice(Some(data)),
        );
    }
}
