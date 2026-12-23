use crate::canvas::{Area, Canvas, TALL, WIDE};
use crate::palette::Colour;
use miniquad::{
    Bindings, BufferId, BufferLayout, BufferSource, BufferType, BufferUsage, PassAction, Pipeline,
    PipelineParams, RenderingBackend, ShaderId, ShaderMeta, ShaderSource, UniformBlockLayout,
    VertexAttribute, VertexFormat,
};

const QUADS: u16 = 8192;

const VERTEX: &str = "#version 100
attribute vec2 point;
attribute vec4 tint;
varying lowp vec4 shade;
void main() {
    shade = tint;
    gl_Position = vec4(point, 0.0, 1.0);
}";

const FRAGMENT: &str = "#version 100
varying lowp vec4 shade;
void main() {
    gl_FragColor = shade;
}";

#[repr(C)]
#[derive(Debug, Clone, Copy)]
pub(crate) struct Corner {
    point: [f32; 2],
    tint: Colour,
}

pub(crate) struct Gpu {
    backend: Box<dyn RenderingBackend>,
    pipeline: Pipeline,
    bindings: Bindings,
}

fn shader(backend: &mut dyn RenderingBackend) -> Option<ShaderId> {
    let source = ShaderSource::Glsl { vertex: VERTEX, fragment: FRAGMENT };
    let uniforms = UniformBlockLayout { uniforms: Vec::new() };
    backend.new_shader(source, ShaderMeta { uniforms, images: Vec::new() }).ok()
}

fn pipeline(backend: &mut dyn RenderingBackend) -> Option<Pipeline> {
    let shader = shader(backend)?;
    let attributes = [
        VertexAttribute::new("point", VertexFormat::Float2),
        VertexAttribute::new("tint", VertexFormat::Float4),
    ];
    let layout = [BufferLayout::default()];
    Some(backend.new_pipeline(&layout, &attributes, shader, PipelineParams::default()))
}

fn indices(backend: &mut dyn RenderingBackend) -> BufferId {
    let order = |quad: u16| [0, 1, 2, 0, 2, 3].map(|corner| quad * 4 + corner);
    let held: Vec<u16> = (0..QUADS).flat_map(order).collect();
    let source = BufferSource::slice(&held);
    backend.new_buffer(BufferType::IndexBuffer, BufferUsage::Immutable, source)
}

fn bindings(backend: &mut dyn RenderingBackend) -> Bindings {
    let size = usize::from(QUADS) * 4 * size_of::<Corner>();
    let empty = BufferSource::empty::<Corner>(size / size_of::<Corner>());
    let vertex = backend.new_buffer(BufferType::VertexBuffer, BufferUsage::Stream, empty);
    let index_buffer = indices(backend);
    Bindings { vertex_buffers: vec![vertex], index_buffer, images: Vec::new() }
}

#[derive(Debug, Clone, Copy)]
pub(crate) struct Fit {
    scale: (f32, f32),
}

pub(crate) fn fit(window: (f32, f32)) -> Fit {
    let pixel = (window.0 / WIDE).min(window.1 / TALL);
    let clip = |size: f32| 2.0 * pixel / size.max(1.0);
    Fit { scale: (clip(window.0), clip(window.1)) }
}

impl Fit {
    pub(crate) fn corners(self, at: Area) -> [[f32; 2]; 4] {
        let left = (at.x - WIDE / 2.0) * self.scale.0;
        let right = (at.x + at.wide - WIDE / 2.0) * self.scale.0;
        let top = (TALL / 2.0 - at.y) * self.scale.1;
        let low = (TALL / 2.0 - at.y - at.tall) * self.scale.1;
        [[left, top], [right, top], [right, low], [left, low]]
    }
}

pub(crate) fn corners(canvas: &Canvas, fit: Fit) -> Vec<Corner> {
    let quads = canvas.quads.iter().take(usize::from(QUADS));
    quads
        .flat_map(|(at, tint)| fit.corners(*at).map(|point| Corner { point, tint: *tint }))
        .collect()
}

impl Gpu {
    pub(crate) fn new() -> Option<Self> {
        let mut backend = miniquad::window::new_rendering_backend();
        let pipeline = pipeline(backend.as_mut())?;
        let bindings = bindings(backend.as_mut());
        Some(Self { backend, pipeline, bindings })
    }

    pub(crate) fn show(&mut self, canvas: &Canvas) {
        let held = corners(canvas, fit(miniquad::window::screen_size()));
        if let Some(buffer) = self.bindings.vertex_buffers.first() {
            self.backend.buffer_update(*buffer, BufferSource::slice(&held));
        }
        self.submit(i32::try_from(held.len() / 4 * 6).unwrap_or(0));
    }

    fn submit(&mut self, elements: i32) {
        self.backend.begin_default_pass(PassAction::clear_color(0.0, 0.0, 0.0, 1.0));
        self.backend.apply_pipeline(&self.pipeline);
        self.backend.apply_bindings(&self.bindings);
        self.backend.draw(0, elements, 1);
        self.backend.end_render_pass();
        self.backend.commit_frame();
    }
}
