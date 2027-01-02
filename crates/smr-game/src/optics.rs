//! Resolve the world once, before drawing weather particles, labels and UI.
use crate::{options::Options, screen};
use macroquad::{miniquad as mq, prelude::*};
use smr_game::direct::Paint;
use smr_game::light::{Night, at_night};

#[derive(Default)]
pub struct Lens {
    scene: Option<RenderTarget>,
    shader: Option<Paint>,
    previous: Option<(Mat4, (u32, u32))>,
    failed: bool,
    /// The card does not copy the depth of the picture: no effect that needs it, the others go on.
    no_depth: bool,
    /// The shader of the effects does not compile: the glare goes on.
    no_shader: bool,
    /// Some(None): this card cannot.
    glare: Option<Option<Glare>>,
}

/// The glare of bright lamps in the dark: what is brighter than all that the moon shines on, each
/// picture half as wide as the one before, and back up over one another.
struct Glare {
    /// Made for the size of the window, when they are needed.
    levels: Vec<RenderTarget>,
    /// The bright parts alone, and half or twice as wide.
    down: Paint,
    up: Paint,
}

const GLARE_VS: &str = "#version 150\nin vec3 position; in vec2 texcoord; out vec2 uv; uniform mat4 Projection, Model; void main(){ uv=texcoord; gl_Position=Projection*Model*vec4(position,1.0); }";

/// Five soft looks at the picture; `least`: how bright something has to be to dazzle.
const GLARE_DOWN: &str = r#"#version 150
uniform sampler2D Texture;
uniform float least;
in vec2 uv;
out vec4 frag;
vec3 bright(vec2 at) {
    vec3 c = texture(Texture, at).rgb;
    float top = max(c.r, max(c.g, c.b));
    return c * clamp((top - least) * 2.5, 0.0, 1.0);
}
void main() {
    vec2 px = 1.0 / vec2(textureSize(Texture, 0));
    vec3 c = 4.0 * bright(uv);
    c += bright(uv + px) + bright(uv - px) + bright(uv + vec2(px.x, -px.y)) + bright(uv + vec2(-px.x, px.y));
    frag = vec4(c / 8.0, 1.0);
}
"#;

const GLARE_UP: &str = r#"#version 150
uniform sampler2D Texture;
uniform float much;
in vec2 uv;
out vec4 frag;
void main() {
    vec2 px = 1.0 / vec2(textureSize(Texture, 0));
    vec3 c = vec3(0.0);
    for (int y = -1; y <= 1; y++) for (int x = -1; x <= 1; x++)
        c += texture(Texture, uv + px * vec2(x, y)).rgb * float((2 - abs(x)) * (2 - abs(y)));
    frag = vec4(c / 16.0 * much, 0.0);
}
"#;

impl Glare {
    fn new() -> anyhow::Result<Self> {
        use mq::{BlendFactor, BlendState, Equation};
        let paint = |fragment, number: &str, blend| {
            let pipeline_params = PipelineParams { color_blend: blend, alpha_blend: blend, ..Default::default() };
            Paint::new(
                GLARE_VS,
                fragment,
                MaterialParams { pipeline_params, uniforms: vec![UniformDesc::new(number, UniformType::Float1)], ..Default::default() },
            )
        };
        Ok(Self {
            levels: Vec::new(),
            down: paint(GLARE_DOWN, "least", None)?,
            up: paint(GLARE_UP, "much", Some(BlendState::new(Equation::Add, BlendFactor::One, BlendFactor::One)))?,
        })
    }

    /// Put the glare of `scene` over what is on the screen, as dark as it is. By day a wall is as
    /// bright as a lamp, and neither dazzles.
    fn draw(&mut self, scene: &Texture2D, dark: f32, much: f32) {
        if self.levels.is_empty() {
            let side = |v: f32, k: u32| (v as u32 >> k).max(1);
            self.levels = (1..=6).map(|k| render_target(side(scene.width(), k), side(scene.height(), k))).collect();
            self.levels.iter().for_each(|t| t.texture.set_filter(FilterMode::Linear));
        }
        let whole = |picture: &Texture2D, size: Vec2| {
            draw_texture_ex(picture, 0.0, 0.0, WHITE, DrawTextureParams { dest_size: Some(size), ..Default::default() });
        };
        let onto = |to: &RenderTarget, from: &Texture2D| {
            let size = to.texture.size();
            set_camera(&Camera2D { render_target: Some(to.clone()), ..Camera2D::from_display_rect(Rect::new(0.0, 0.0, size.x, size.y)) });
            whole(from, size);
        };
        gl_use_material(&self.down);
        self.down.set_uniform("least", 1.0 - 0.44 * dark);
        let mut from = scene;
        for to in &self.levels {
            onto(to, from);
            set_default_camera();
            self.down.set_uniform("least", -1.0f32);
            from = &to.texture;
        }
        gl_use_material(&self.up);
        self.up.set_uniform("much", 1.0f32);
        for k in (1..self.levels.len()).rev() {
            onto(&self.levels[k - 1], &self.levels[k].texture);
        }
        set_default_camera();
        self.up.set_uniform("much", much);
        whole(&self.levels[0].texture, vec2(screen_width(), screen_height()));
        gl_use_default_material();
    }
}

/// The light of a low sun: what it does to the colours where it falls, with how strong it is, and
/// where it does not, with the haze of a morning; and the shadows with their view.
pub struct LowSun<'a> {
    pub warm: [f32; 4],
    pub cool: [f32; 4],
    pub shadows: (&'a Texture2D, Mat4),
}

fn enabled(o: &Options) -> bool {
    o.fxaa || o.fog > 0.0 || o.volumetrics > 0 || o.motion_blur > 0.0 || o.focus_blur > 0.0
}

// Motion blur alone has no work on a stationary camera. FXAA only needs colour.
fn needs_depth(o: &Options, moved: bool) -> bool {
    o.fog > 0.0 || o.volumetrics > 0 || o.focus_blur > 0.0 || (moved && o.motion_blur > 0.0)
}

fn material() -> anyhow::Result<Paint> {
    use UniformType::{Float4, Mat4};
    let uniforms = [
        ("back", Mat4),
        ("last", Mat4),
        ("shade", Mat4),
        ("eye", Float4),
        ("sun", Float4),
        ("effects", Float4),
        ("viewport", Float4),
        ("haze", Float4),
        ("warm", Float4),
        ("cool", Float4),
    ]
    .map(|(name, kind)| UniformDesc::new(name, kind))
    .to_vec();
    Paint::new(
        "#version 150\nin vec3 position; uniform mat4 Projection, Model; void main(){ gl_Position=Projection*Model*vec4(position,1.0); }",
        include_str!("optics.glsl"),
        MaterialParams { uniforms, textures: vec!["Depth".into(), "Clouds".into(), "Shade".into()], ..Default::default() },
    )
}

// Macroquad 0.4.16 leaves depth_texture empty even for a depth pass.
// Borrow its backend attachment and match the window's 24+8 format.
fn target(w: u32, h: u32) -> Option<RenderTarget> {
    use mq::gl::*;
    const DEPTH24_STENCIL8: i32 = 0x88F0;
    const DEPTH_STENCIL: u32 = 0x84F9;
    const UNSIGNED_INT_24_8: u32 = 0x84FA;
    let mut scene = render_target_ex(w, h, RenderTargetParams { depth: true, sample_count: 1 });
    scene.texture.set_filter(FilterMode::Linear);
    // SAFETY: called on the render thread before use. Restore the texture binding.
    unsafe {
        let ctx = get_internal_gl().quad_context;
        let id = ctx.render_pass_depth_attachment(scene.render_pass.raw_miniquad_id())?;
        let mut bound = 0;
        #[allow(irrefutable_let_patterns)]
        let mq::RawId::OpenGl(raw) = ctx.texture_raw_id(id) else {
            return None;
        };
        glGetIntegerv(0x8069, &mut bound);
        glBindTexture(GL_TEXTURE_2D, raw);
        glTexImage2D(GL_TEXTURE_2D, 0, DEPTH24_STENCIL8, w as i32, h as i32, 0, DEPTH_STENCIL, UNSIGNED_INT_24_8, std::ptr::null());
        glBindTexture(GL_TEXTURE_2D, bound as u32);
        let depth = Texture2D::from_miniquad_texture(id);
        depth.set_filter(FilterMode::Nearest);
        scene.render_pass.depth_texture = Some(depth);
    }
    Some(scene)
}

fn resolve(scene: &RenderTarget, w: i32, h: i32, depth: bool) -> bool {
    use mq::gl::*;
    // SAFETY: the default camera flushed the world. Both buffers have the same
    // dimensions. Use NEAREST for a multisample resolve including depth.
    unsafe {
        let mut source = 0;
        // (several may be waiting)
        for _ in 0..8 {
            let prior = glGetError();
            if prior == GL_NO_ERROR {
                break;
            }
            eprintln!("GL error before optics: {prior:#x}");
        }
        glGetIntegerv(GL_FRAMEBUFFER_BINDING, &mut source);
        let gl = get_internal_gl();
        gl.quad_context.begin_pass(Some(scene.render_pass.raw_miniquad_id()), mq::PassAction::Nothing);
        glBindFramebuffer(GL_READ_FRAMEBUFFER, source as u32);
        let mask = GL_COLOR_BUFFER_BIT | if depth { GL_DEPTH_BUFFER_BIT } else { 0 };
        glBlitFramebuffer(0, 0, w, h, 0, 0, w, h, mask, GL_NEAREST);
        let result = glGetError();
        gl.quad_context.end_render_pass();
        if result != GL_NO_ERROR {
            eprintln!("Optics: framebuffer resolve failed ({result:#x})");
            return false;
        }
    }
    true
}

impl Lens {
    /// Give back its pictures; the shaders stay.
    fn forget_glare(&mut self) {
        if let Some(Some(g)) = &mut self.glare {
            g.levels.clear();
        }
    }

    // Motion-only frames can skip target allocation, so track the viewport independently.
    fn previous_matrix(&mut self, matrix: Mat4, pixels: (u32, u32)) -> Mat4 {
        match self.previous.replace((matrix, pixels)) {
            Some((last, size)) if size == pixels => last,
            _ => {
                self.scene = None;
                self.forget_glare();
                matrix
            }
        }
    }

    /// True if the light of the `low` sun is in the picture.
    #[allow(clippy::too_many_arguments)]
    pub fn draw(
        &mut self,
        o: &Options,
        camera: &Camera3D,
        sun: [f32; 3],
        night: Night,
        clouds: &Texture2D,
        time: f32,
        dt: f32,
        low: Option<LowSun>,
    ) -> bool {
        let (w, h) = screen::pixels();
        // the glare of lamps needs the picture too, whether the lens is on or not
        let glare = night.windows > 0.0;
        if !(enabled(o) || glare || low.is_some()) || self.failed || w == 0 || h == 0 {
            self.scene = None;
            self.forget_glare();
            self.previous = None;
            return false;
        }
        let matrix = camera.matrix();
        let last = self.previous_matrix(matrix, (w, h));
        let depth = (low.is_some() || needs_depth(o, last != matrix)) && !self.no_depth && !self.no_shader;
        let lens = depth || o.fxaa && !self.no_shader;
        if !lens && !glare {
            return false;
        }
        if lens && self.shader.is_none() {
            match material() {
                Ok(shader) => self.shader = Some(shader),
                Err(e) => {
                    eprintln!("Optics: {e:#}");
                    self.no_shader = true;
                    return false;
                }
            }
        }
        if self.scene.is_none() {
            self.scene = target(w, h);
        }
        let Some(scene) = self.scene.as_ref() else {
            self.failed = true;
            eprintln!("Optics: depth attachment unavailable");
            return false;
        };
        if !resolve(scene, w as i32, h as i32, depth) {
            // without the depth it may still do; the next frame tries
            (self.no_depth, self.failed) = (self.no_depth || depth, !depth);
            return false;
        }
        crate::perf::mark("resolve");
        if let Some(shader) = self.shader.as_ref().filter(|_| lens) {
            let focus = camera.position.distance(camera.target);
            let shutter = if last == matrix { 0.0 } else { (1.0 / (120.0 * dt.max(0.001))).min(1.0) };
            let drift = smr_game::clouds::Clouds::drift(time);
            shader.set_texture("Depth", scene.render_pass.depth_texture.as_ref().unwrap().clone());
            shader.set_texture("Clouds", clouds.clone());
            shader.set_uniform("back", matrix.inverse());
            shader.set_uniform("last", last);
            shader.set_uniform("eye", camera.position.extend(focus));
            let deep = if self.no_depth { 0.0 } else { 1.0 };
            shader.set_uniform("sun", Vec3::from(sun).extend([0., 4., 10.][o.volumetrics.min(2)] * deep));
            shader.set_uniform("effects", vec4(o.focus_blur * deep, o.motion_blur * shutter * deep, o.fog * deep, o.fxaa as u8 as f32));
            shader.set_uniform("viewport", vec4(1. / w as f32, 1. / h as f32, drift.x, drift.y));
            let [r, g, b] = at_night([0.76, 0.84, 0.91], night.dark);
            shader.set_uniform("haze", vec4(r, g, b, 1.0 - 0.85 * night.dark));
            let (warm, cool) = low.as_ref().filter(|_| depth).map_or(([0.0; 4], [0.0; 4]), |l| (l.warm, l.cool));
            shader.set_uniform("warm", warm);
            shader.set_uniform("cool", cool);
            shader.set_uniform("shade", low.as_ref().map_or(Mat4::IDENTITY, |l| l.shadows.1));
            shader.set_texture("Shade", low.as_ref().map_or(clouds, |l| l.shadows.0).clone());
            gl_use_material(shader);
            draw_texture_ex(
                &scene.texture,
                0.,
                0.,
                WHITE,
                DrawTextureParams { dest_size: Some(vec2(screen_width(), screen_height())), ..Default::default() },
            );
            gl_use_default_material();
        }
        let lit = depth && low.is_some();
        if !glare {
            self.forget_glare();
            return lit;
        }
        // (one that failed once would fail every frame)
        let made = self.glare.get_or_insert_with(|| Glare::new().map_err(|e| eprintln!("Glare: {e:#}")).ok());
        if let Some(g) = made {
            g.draw(&scene.texture, night.dark, 0.42 * (night.windows * 4.0).min(1.0) * night.dark);
        }
        lit
    }
}

#[test]
fn optional_pass_is_idle_by_default() {
    let mut o = Options::default();
    assert!(!enabled(&o));
    o.volumetrics = 1;
    assert!(enabled(&o));
    o.volumetrics = 0;
    o.fxaa = true;
    assert!(enabled(&o));
    assert!(!needs_depth(&o, true));
    o.motion_blur = 0.5;
    assert!(!needs_depth(&o, false));
    assert!(needs_depth(&o, true));
    o.fog = 0.2;
    assert!(needs_depth(&o, false));
}

#[test]
fn motion_only_ignores_resize_then_detects_pan() {
    let mut o = Options::default();
    o.motion_blur = 0.5;
    let mut lens = Lens::default();
    let first = Mat4::perspective_rh_gl(1., 960. / 640., 1., 1000.);
    let resized = Mat4::perspective_rh_gl(1., 1000. / 640., 1., 1000.);
    let pan = resized * Mat4::from_translation(Vec3::X);
    assert!(!needs_depth(&o, lens.previous_matrix(first, (960, 640)) != first));
    assert!(lens.scene.is_none());
    assert!(!needs_depth(&o, lens.previous_matrix(resized, (1000, 640)) != resized));
    assert!(needs_depth(&o, lens.previous_matrix(pan, (1000, 640)) != pan));
}
