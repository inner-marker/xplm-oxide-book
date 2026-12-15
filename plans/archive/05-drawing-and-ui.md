# 05: Drawing and UI chapters (11 to 13)

**Status:** approved 2026-12-14; done 2026-12-14.

The Drawing and UI group of [plan 02](../02-cover-the-rest-of-the-crate.md): chapters 11 Panel Graphics, 12 Widgets and 13 Avionics Devices. Written one at a time, in this order, each reviewed and committed on its own. The first adds the "Drawing and UI" part heading to `SUMMARY.md`, after Core and before Additional Topics.

Each chapter follows chapters 7 to 10: a whole plugin first (a copy of `checks/examples/chN_*.rs`), then a section per part of it, then the rest of the API in tables and short fragments (checked in `checks/examples/chN_fragments.rs`). Glossary links at first use; new terms are added to the glossary in the same step.

## Decisions (2026-12-14)

1. **Synthetic vision and map displays** (`SvtDisplay`, `MapDisplay`) go in chapter 13, as a section. No library example uses them, so they're fragments: compiled, not run in X-Plane.
2. **Legacy text** (`draw_string`, `draw_number`, `draw_translucent_box` in `xplmwrap_graphics`): left out. They need an OpenGL draw callback, which xplm-oxide doesn't wrap. (Plan 02 had them in chapter 11.)
3. **The Dear ImGui drawing pieces** (`Texture`, `Mesh`, `DrawCall`, `draw_calls`): a short note in chapter 11, with SDK discrepancy 1 and a link to the library docs. No sample.

## 11: Panel Graphics (`11_Panel_Graphics.md`)

Chapter 9 drew a background and a line of text. This chapter is the full drawing API.

**Sample (`ch11_panel_graphics`):** a round airspeed gauge in a resizable window: a filled face, a ring (`lines` with `LineShape::Loop`), tick marks (`LineShape::Segments`), a needle (a triangle `polygon` turned with `TransformScope::rotate`), a centred readout, and a units button (knots or km/h) made with a `TouchZone` and `on_touch`, its label clipped with `ScissorScope`. Like `ex12_panel_graphics`.

**Sections:**

- Coordinates: panel units, Y up; the origin in a window (discrepancy 13) and `window_local` / `window_top_left`; boxels.
- Colours (`Color::from_rgba8`, `rgba`, `make`, constants) and vertices (`Vertex`, `ColorVertex`).
- Shapes and lines: `polygon` (convex only), `lines`, `lines_with_width`, `lines_stipple`, `quadstrip`, the `_colored` forms, `LineShape`, `LineCap`; the errors for too few or odd vertex counts.
- Transforms: `TransformScope` (`push`, `translate`, `scale`, `rotate`), dropped in reverse order; what a rotation stops (scissors, touch zones).
- Text: `Font` (`CharSet`, faces, made outside draw callbacks, ~16 ms per face), `draw_string` and the baseline, `metrics`, `measure`, `draw_text` with `TextLayout` (fixed spacing, word wrap, rotated), `line_count`, `fit_forward` / `fit_reverse`.
- Images: `AtlasBuilder` (PNG files, pixels, image sets), `TextureAtlas::draw` with `ImageDraw` (`At`, `In`, `Stretched`, `Scaled`, `Mesh`); made outside draw callbacks. A fragment with `add_pixels`, so it needs no asset file.
- Clipping: `ScissorScope`; stencil masks (`StencilRecorder`, `Stencil`), 8 bits.
- Touch zones: `TouchZone`, `TouchAction` (`Nothing`, `Command`, `Identifier`), declared every frame, `accumulate`, `on_touch` and `TouchEvent`.
- Retained drawing: `RetainedRecorder`, `RetainedDrawing`, when it helps, and its rules.
- Weather radar textures (`TextureSource`), briefly.
- The Dear ImGui pieces (decision 3).

**Limits:** SDK discrepancies 1 (`XPLMDrawCalls` doesn't flip Y) and 13 (window origin). Rotation directions differ (`rotate` is counterclockwise, `TextLayout::Rotated` and `ImageDraw::Scaled` clockwise); `ImageDraw::At` is placed by the image's top-left, `Scaled`'s pivot from the bottom-left. Tested on macOS only.

## 12: Widgets (`12_Widgets.md`)

**Sample (`ch12_widgets`):** a small "Fuel Planner" dialog: a caption, a text field (a name for the plan), a check box, a slider that drives a caption and a progress bar, and a push button that logs the plan. The close box hides the window; a Plugins menu item shows it again. Events go to the plugin struct with `on_event_plugin_fn`. Like `ex19_widgets`, which keeps its state in captured `WidgetRef`s instead; the chapter shows both.

**Sections:** what widgets are (X-Plane's own controls, a tree of widgets in a root window), and widgets or Dear ImGui (a table, as in chapter 10); `Widget` (owns the root; dropping it destroys the tree) and `WidgetRef` (a `Copy` handle that checks the widget is alive); the builders (`MainWindow`, `SubWindow`, `Caption`, `TextField`, `Button::push` / `check_box` / `radio`, `ScrollBar` and `.slider()`, `ProgressBar`) and `Rect` placement; reading and setting values (`descriptor`, `is_checked`, `scroll_position`, `set_progress_position`, …); events (`on_event`, `WidgetEvent`, events travel up to the window; `on_event_plugin_fn`; `MessageHandled`); radio buttons (the plugin turns the others off); keyboard focus and `defocus_keyboard_on_click`; layout (`move_by`, `keep_children_in_place`); popping out (`underlying_window`, needs `XPLMFeature::UseNativeWidgetWindows` and `xplm440`); raw messages and properties (`on_message`, `WidgetProperty`), briefly.

**Needs:** any X-Plane 12, except `underlying_window` (X-Plane 12.4.4, `xplm440`, for `WindowRef`).

**Limits:** SDK discrepancy 16 (fixed layout keeps the bottom left). The close box doesn't close the window. `on_event_plugin_fn` passes events on unhandled while the plugin struct is in use, so events caused by the plugin's own calls (e.g. `set_checked`) don't reach it. `on_event` and `on_message` take their arguments in different orders. Custom widget classes and `XPUCreateWidgets` aren't wrapped. Tested on macOS only.

## 13: Avionics Devices (`13_Avionics_Devices.md`)

**Sample (`ch13_avionics`):** a device of the plugin's own: a screen showing the airspeed, inside a bezel with two buttons that change a number on the screen, shown as a pop-up from a Plugins menu item. Created in `plugin_enable`, dropped in `plugin_disable`. Like the device part of `ex22_avionics`.

**Sections:** what an avionics device is (a cockpit screen X-Plane draws on a 3D panel and as a pop-up), and its coordinates (texels of the screen or bezel, Y up); creating a device (`DeviceOptions`: id, name, screen and bezel sizes, offset, `draw_on_demand`; `AvionicsDevice::create`; `DeviceCallbacks`: screen, bezel with `BezelLight`, brightness); input (clicks, wheel, cursor, keys, touch zones on screen and bezel; returning `true` consumes); the pop-up (`set_popup_visible`, `pop_out`, bringing it back, keyboard focus, geometry); state (`brightness_rheo`, `bus_volts_ratio`, `is_bound`); enable and disable (why, and the frozen picture otherwise); customising X-Plane's own devices (`CustomizedAvionics::register`, `DeviceId`, `draw_before` with `BuiltInDrawing::Suppress`, `draw_after`; fragment over the G1000 PFD); binding to a 3D object (`bind_object`, `ATTR_cockpit_device` and `ATTR_manip_device` in the OBJ; fragment, pointing to `ex22`'s `screen.obj`); VR (`set_mapped_to_vr`); synthetic vision and map displays (decision 1; fragments).

**Needs:** `DeviceId` and `AvionicsRef::built_in` work on any X-Plane 12; the state and pop-up methods need X-Plane 12.1.0 (`xplm410`); devices, customising, callbacks and object binding need X-Plane 12.4.4 (`xplm440`); `DeviceId::Mcdu3` needs X-Plane 12.4.0 (`xplm430`).

**Limits:** VR untested. No SDK call brings a popped-out device back (hide and show it). `geometry()` reads zero while popped out. `brightness_rheo` read 0 for a device the aircraft doesn't use. The cursor named in `ATTR_manip_device` is ignored. Browser content isn't wrapped. Tested on macOS only. These are in the library's code comments, not in `sdk-discrepancies.md`; the chapter links the source.

## To check while writing

- **Ch 11:** that the gauge's touch zone and scissor work after the window is resized (as `ex12` does); which `Font` claim is right: `ex12` says X-Plane "drops that frame's work" when a font is made while drawing, the `Font` docs say it logs a violation. Chapter 9 follows the docs.
- **Ch 12:** that `on_event_plugin_fn` works for the sample's controls, given the "busy" rule above. If it can't, use captured `WidgetRef`s as `ex19` does and show the helper as a fragment.
- **Ch 13:** that a `WindowRef`-style copy of `AvionicsRef` can outlive its device (see below), and say so in the drop-order section.

## Library problems found while planning

To list in the summary, for xplm-oxide:

1. `AvionicsRef` is `Copy`, and its safe methods assume a live device. A copy taken from an `AvionicsDevice` (as `ex22` does) can outlive it, and then passes a destroyed handle to the SDK. Nothing documents or prevents it. (`WindowRef` has the same shape but says "use it only while the window exists".)
2. `AvionicsRef`'s docs say a `CustomizedAvionics` derefs to one; so does an `AvionicsDevice`.
3. `docs/TODO.md` and `PROGRESS.md` call the touch handler `BuiltInCallbacks::on_touch` only; it's on `DeviceCallbacks` too.
4. The legacy text calls in `xplmwrap_graphics` (`draw_string`, `draw_number`, `draw_translucent_box`) have no wrapped draw callback to be called from. Worth a line in their docs, or reconsidering them.
5. Panel Graphics module docs: the "So far" list is out of date; `AxisAlignedContent` is also set by `SvtDisplay::draw_in` and `MapDisplay::draw_in`, which don't refuse to draw under a rotation themselves; `draw_calls` says "a window's draw callback" where the rest say any Panel Graphics callback.
6. `ex12_panel_graphics` and the `Font` docs disagree on what happens when a font is made while drawing.
7. `Rect` is documented as "global desktop boxels", but avionics code uses it for texels.
8. Typos in `xplmwrap_graphics.rs` ("ant", "vlaues", "nevative", "charecter"); "plan 20" in public widget docs.

## Progress

- [x] Plan approved (2026-12-14)
- [x] 11 Panel Graphics, and the "Drawing and UI" part heading (2026-12-14): `ch11_panel_graphics`, `ch11_fragments`; chapter 9's forward references now link to it. The `Font` question: the chapter follows the `Font` docs (a violation is logged)
- [x] 12 Widgets (2026-12-14): `ch12_widgets` (events through `on_event_plugin_fn`, handler set after the controls are made), `ch12_fragments`; glossary: Widget; chapter 10's forward reference now links here. Whether `on_event_plugin_fn` gets every event the sample needs is reasoned from the source, not tried in-sim
- [x] 13 Avionics Devices (2026-12-14): `ch13_avionics` (a device with a screen, a bezel with two buttons, and a brightness callback, made in `plugin_enable` and dropped in `plugin_disable`), `ch13_fragments` (customising the G1000 PFD, `built_in`, `bind_object`, VR, SVT and map displays); glossary: Avionics device, Bezel, Texel; chapter 11's forward reference now links here. The sample and fragments are compiled, not run in-sim
