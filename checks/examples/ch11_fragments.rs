// Chapter 11, Panel Graphics: the fragments, checked here. Not a whole program in the book.
use xplm_oxide::prelude::*;

/// Dash and gap length, and line width, for the dashed line.
const DASH: f32 = 6.0;
const WIDTH: f32 = 2.0;

#[xplm_plugin(
    name = "Chapter 11 fragments",
    signature = "com.example.ch11-fragments",
    description = "The chapter's fragments, compiled."
)]
#[derive(Default)]
pub struct MyPlugin {
    window: Option<Window>,
}

fn colors() -> [Color; 4] {
    [
        Color::from_rgba8(255, 170, 0, 255),
        Color::rgba(1.0, 0.67, 0.0, 1.0),
        Color::WHITE,
        Color::TRANSPARENT,
    ]
}

fn shapes() -> Result<(), PanelGraphicsError> {
    let (a, b, c, d) = (
        Vertex::new(10.0, 10.0),
        Vertex::new(110.0, 10.0),
        Vertex::new(110.0, 60.0),
        Vertex::new(10.0, 60.0),
    );
    // Two separate lines: a pair of points each.
    lines_with_width(Color::WHITE, WIDTH, &[a, c, b, d])?;
    // A dashed outline.
    lines_stipple(LineShape::Loop, Color::WHITE, DASH, WIDTH, &[a, b, c, d])?;
    // Round line ends, until the end of this draw callback.
    set_line_cap(LineCap::Round);
    // A shape shaded from red at the bottom to blue at the top.
    polygon_colored(&[
        ColorVertex::new(10.0, 10.0, Color::RED),
        ColorVertex::new(110.0, 10.0, Color::RED),
        ColorVertex::new(110.0, 60.0, Color::BLUE),
        ColorVertex::new(10.0, 60.0, Color::BLUE),
    ])?;
    Ok(())
}

fn transforms() -> Result<(), PanelGraphicsError> {
    let scope = TransformScope::push();
    scope.translate(50.0, 20.0);
    scope.scale(2.0, 2.0)?;
    // Everything drawn here is moved and doubled in size, until `scope` is dropped.
    polygon(
        Color::WHITE,
        &[
            Vertex::new(0.0, 0.0),
            Vertex::new(10.0, 0.0),
            Vertex::new(5.0, 10.0),
        ],
    )
}

fn text(font: &Font) -> Result<(), FontError> {
    let size = 14.0;
    let metrics = font.metrics(size);
    let width = font.measure(size, "1234")?;
    log!(
        "text: line height {}, \"1234\" is {width} wide\n",
        metrics.line_height
    );

    // Digits that don't shift as the number changes: every character 9 pixels wide.
    font.draw_text(
        TextLayout::FixedSpacing(9),
        Color::WHITE,
        size,
        10.0,
        80.0,
        "1234",
        Justification::Left,
    )?;
    // A paragraph wrapped to 200 pixels, going down from y = 60.
    font.draw_text(
        TextLayout::WordWrapped { width: 200 },
        Color::WHITE,
        size,
        10.0,
        60.0,
        "Panel Graphics wraps long text at word boundaries.",
        Justification::Left,
    )?;
    let lines = font.line_count(
        size,
        "Panel Graphics wraps long text at word boundaries.",
        200.0,
    )?;
    log!("text: {lines} lines\n");
    Ok(())
}

/// A 2 by 2 checkerboard, made from pixels, so no image file is needed. Outside the draw callback.
fn make_atlas() -> Result<(TextureAtlas, AtlasImage), AtlasError> {
    const W: [u8; 4] = [255, 255, 255, 255];
    const B: [u8; 4] = [0, 0, 0, 255];
    let pixels = [W, B, B, W].concat();
    let mut builder = AtlasBuilder::new()?;
    let checker = builder.add_pixels(&pixels, 2, 2)?;
    Ok((builder.bake(), checker))
}

fn draw_image(atlas: &TextureAtlas, checker: AtlasImage) -> Result<(), AtlasError> {
    // At its own size, top-left corner at (10, 50).
    atlas.draw(checker, Color::WHITE, ImageDraw::At { x: 10.0, y: 50.0 })?;
    // Stretched to fill a rectangle.
    atlas.draw(
        checker,
        Color::WHITE,
        ImageDraw::In {
            left: 20.0,
            top: 100.0,
            right: 100.0,
            bottom: 20.0,
        },
    )
}

fn stencil() -> Result<(), PanelGraphicsError> {
    // Record a diamond-shaped mask in stencil bit 1.
    {
        let _recording = StencilRecorder::begin(1, 1)?;
        polygon(
            Color::WHITE,
            &[
                Vertex::new(50.0, 10.0),
                Vertex::new(90.0, 50.0),
                Vertex::new(50.0, 90.0),
                Vertex::new(10.0, 50.0),
            ],
        )?;
    }
    // Draw only where the mask is set.
    Stencil::use_mask(1, 1)?;
    polygon(
        Color::RED,
        &[
            Vertex::new(0.0, 0.0),
            Vertex::new(100.0, 0.0),
            Vertex::new(100.0, 100.0),
            Vertex::new(0.0, 100.0),
        ],
    )?;
    Stencil::stop()?;
    Stencil::clear()
}

fn retained(cache: &mut Option<RetainedDrawing>) -> Result<(), PanelGraphicsError> {
    // Record the parts that never change once, then replay them every frame.
    if cache.is_none() {
        let recorder = RetainedRecorder::begin()?;
        polygon(
            Color::BLACK,
            &[
                Vertex::new(0.0, 0.0),
                Vertex::new(100.0, 0.0),
                Vertex::new(100.0, 100.0),
                Vertex::new(0.0, 100.0),
            ],
        )?;
        *cache = Some(recorder.finish()?);
    }
    if let Some(drawing) = cache {
        drawing.draw()?;
    }
    Ok(())
}

fn command_button(pause: &Command) -> Result<bool, PanelGraphicsError> {
    // Clicking the zone runs the command; no callback needed.
    TouchZone::new(TouchAction::Command(pause), Rect::new(10, 40, 90, 10)).accumulate()
}

fn radar() {
    TextureSource::WeatherRadar1.draw_in(Color::WHITE, Rect::new(0, 200, 200, 0));
}

impl Plugin for MyPlugin {
    fn plugin_start(&mut self) {
        let _colors = colors();
        let atlas = make_atlas();
        let pause = Command::find("sim/operation/pause_toggle");
        let mut cache = None;
        let callbacks = WindowCallbacks::new(move |_window| {
            if let Err(err) = shapes()
                .and_then(|()| transforms())
                .and_then(|()| stencil())
            {
                log!("fragments: {err}\n");
            }
            if let Err(err) = retained(&mut cache) {
                log!("fragments: {err}\n");
            }
            if let Ok((atlas, checker)) = &atlas
                && let Err(err) = draw_image(atlas, *checker)
            {
                log!("fragments: {err}\n");
            }
            if let Ok(pause) = &pause
                && let Err(err) = command_button(pause)
            {
                log!("fragments: {err}\n");
            }
            radar();
        });
        let options = WindowOptions::new("Fragments", Rect::new(100, 500, 400, 200));
        match Window::create(&options, callbacks) {
            Ok(window) => self.window = Some(window),
            Err(err) => log!("fragments: {err}\n"),
        }
        let _ = text;
    }

    fn plugin_stop(&mut self) {
        self.window = None;
    }
    fn plugin_enable(&mut self) {}
    fn plugin_disable(&mut self) {}
    fn plugin_receive_message(&mut self, _msg: PluginMessage) {}
}
