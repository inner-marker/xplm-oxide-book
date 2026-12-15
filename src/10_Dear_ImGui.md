# Dear ImGui

[Dear ImGui](https://github.com/ocornut/imgui) is a popular C++ library for tool windows, with buttons, text fields, sliders, tables and lists, laid out for you. `xplm-oxide` can run a Dear ImGui user interface inside an X-Plane window. It's the quickest way to give a plugin a settings panel or a debugging window.

This chapter builds on [Windows](./9_Windows.md) and [Menus](./8_Menus.md). The library's matching example is [`ex11_imgui`](https://github.com/inner-marker/xplm-oxide/blob/master/examples/ex11_imgui.rs).

## Turning It On

Dear ImGui is behind the `imgui` Cargo [feature](./Glossary.md#cargo-feature), which is off by default:

```toml
[dependencies]
xplm-oxide = { git = "https://github.com/inner-marker/xplm-oxide", features = ["imgui"] }
```

Three things to know:

- **It needs a C++ compiler.** The feature builds Dear ImGui's C++ source when you build your plugin. Use, for example, Xcode's command-line tools on macOS, or Visual Studio's C++ build tools on Windows. So far it has been built on macOS only.
- **It needs X-Plane 12.4.4** (XPLM 4.4, the `xplm440` feature). A Dear ImGui window is a [Panel Graphics](./Glossary.md#panel-graphics) window, so the `imgui` feature turns on `xplm440`.
- **Use the library's copy of the Rust bindings.** They're the [`dear-imgui-rs`](https://crates.io/crates/dear-imgui-rs) crate (Dear ImGui 1.92), and `xplm-oxide` pins an exact version. Reach them through `xplm_oxide::imgui::dear_imgui` (`dear_imgui` in the [prelude](./Glossary.md#prelude)), not by adding `dear-imgui-rs` to your own `Cargo.toml`, so the versions always match.

The prelude also brings in `ImguiWindow`, `ImguiConfig`, `ImguiError`, `KeyboardFocus` and `focus_ring` when the feature is on.

## The Code

```rust,no_run
use xplm_oxide::prelude::*;

/// The aircraft's indicated airspeed, in knots.
const AIRSPEED_DATAREF: &str = "sim/flightmodel/position/indicated_airspeed";

/// The window's title, and the name of our item in the Plugins menu.
const TITLE: &str = "Flight Notes";

/// The window's size, and its distance from the top-left corner of the screen, in boxels.
const WIDTH: i32 = 320;
const HEIGHT: i32 = 180;
const MARGIN: i32 = 100;

/// The text size, in pixels.
const FONT_SIZE: f32 = 16.0;

#[xplm_plugin(
    name = "Dear ImGui Plugin in Rust",
    signature = "com.example.imgui",
    description = "A Dear ImGui window: a live airspeed, a text field and a button.",
    new = ImguiPlugin::new,
)]
pub struct ImguiPlugin {
    /// Our submenu. Declared (and so dropped) before the window: its handler uses the window.
    menu: Option<Menu>,
    /// The item we added to X-Plane's Plugins menu, which the submenu hangs from.
    plugins_menu_item: Option<(MenuID, MenuItemIndex)>,
    /// The window. Dropping it destroys it.
    window: Option<ImguiWindow>,
}

impl ImguiPlugin {
    fn new() -> Self {
        Self {
            menu: None,
            plugins_menu_item: None,
            window: None,
        }
    }

    /// Create the window. Its UI closure owns everything the UI uses.
    fn create_window() -> Result<ImguiWindow, String> {
        let airspeed = DataRefFloat::find(AIRSPEED_DATAREF).map_err(|err| err.to_string())?;

        let screen = get_screen_bounds_global();
        let left = screen.left.saturating_add(MARGIN);
        let top = screen.top.saturating_sub(MARGIN);
        let options = WindowOptions::new(
            TITLE,
            Rect::new(left, top, left.saturating_add(WIDTH), top.saturating_sub(HEIGHT)),
        );
        // X-Plane's own font: easier to read than Dear ImGui's built-in one.
        let config = ImguiConfig::new().xplane_font(FONT_SIZE);

        // State that lasts from one frame to the next.
        let mut note = String::new();
        let mut saved: u32 = 0;

        ImguiWindow::create_with(&options, config, move |ui| {
            ui.text(format!("Airspeed: {:.0} kt", airspeed.get()));
            ui.separator();

            ui.text("Note");
            ui.same_line();
            // "##note" is a hidden label: Dear ImGui needs one, but shows nothing after "##".
            let _changed = ui.input_text("##note", &mut note).hint("Type here").build();
            focus_ring(ui);

            if ui.button("Save to the log") {
                saved = saved.saturating_add(1);
                log!("imgui: note {saved}: {note}\n");
                note.clear();
            }
            ui.same_line();
            ui.text(format!("{saved} saved"));
        })
        .map_err(|err| err.to_string())
    }

    /// A submenu under Plugins whose only item shows `window` again after the user closes it.
    fn create_menu(&mut self, window: WindowRef) -> Result<(), String> {
        let plugins_menu = get_plugin_menu_id().ok_or("no Plugins menu")?;
        let parent_item = append_item_to(plugins_menu, TITLE).map_err(|err| err.to_string())?;
        self.plugins_menu_item = Some((plugins_menu, parent_item));

        // The handler only needs the window, so it keeps a copy of its `WindowRef`.
        let mut menu = Menu::create_with_handler(
            TITLE,
            Some(plugins_menu),
            parent_item.as_raw(),
            move |_item| {
                window.set_visible(true);
                window.bring_to_front();
            },
        )
        .map_err(|err| err.to_string())?;
        let _item = menu.append_item("Show window").map_err(|err| err.to_string())?;
        self.menu = Some(menu);
        Ok(())
    }
}

impl Plugin for ImguiPlugin {
    fn plugin_start(&mut self) {
        match Self::create_window() {
            Ok(window) => {
                if let Err(err) = self.create_menu(*window) {
                    log!("imgui: couldn't create the menu: {err}\n");
                }
                self.window = Some(window);
            }
            Err(err) => log!("imgui: couldn't create the window: {err}\n"),
        }
    }

    fn plugin_stop(&mut self) {
        // The menu first: its handler uses the window.
        self.menu = None;
        if let Some((plugins_menu, parent_item)) = self.plugins_menu_item.take() {
            remove_item_from(plugins_menu, parent_item);
        }
        self.window = None;
    }

    fn plugin_enable(&mut self) {}
    fn plugin_disable(&mut self) {}
    fn plugin_receive_message(&mut self, _msg: PluginMessage) {}
}
```

In X-Plane, a window called "Flight Notes" appears near the top-left corner. It shows the airspeed, a text field and a button. Type a note and click **Save to the log**, and the note goes to [`Log.txt`](./Glossary.md#logtxt). If you close the window, **Plugins → Flight Notes → Show window** brings it back.

## Immediate Mode

```rust,ignore
ImguiWindow::create_with(&options, config, move |ui| {
    ui.text(format!("Airspeed: {:.0} kt", airspeed.get()));
    // ...
    if ui.button("Save to the log") {
        // ...
    }
})
```

The [closure](./Glossary.md#closure) you give `ImguiWindow` is the user interface. It's called **every frame** while the window is visible, and it describes the whole window from scratch each time. This style is called [immediate mode](./Glossary.md#immediate-mode):

- **A widget exists because the closure calls it.** `ui.text(…)` shows text this frame. To hide something, don't call it.
- **A widget's answer is its return value.** `ui.button("Save to the log")` draws the button and returns `true` on the frame the user clicks it. There are no button objects and no click [callbacks](./Glossary.md#callback).
- **Values are shown fresh each frame.** The sample reads the airspeed every frame, so the window is always up to date.
- **State lives in your variables.** Dear ImGui doesn't keep your text or your counts. The sample keeps `note` and `saved` in the closure. They're made before it, and `move` puts them inside it, so they last as long as the window. A text field edits the `String` you pass it (`&mut note`).

**Every widget needs a label, unique within its window.** It's shown next to the widget, and Dear ImGui uses it to tell widgets apart. Anything after `##` isn't shown, so `"##note"` is a label with no visible text.

The UI API is Dear ImGui's, through `dear-imgui-rs`. See [its documentation](https://docs.rs/dear-imgui-rs/0.23.0) for the widgets, such as checkboxes, sliders, combo boxes, tables, trees and plots.

**The closure runs inside the window's draw callback.** So the same rules apply as in [Windows](./9_Windows.md#drawing). Keep it quick, and don't create fonts or other drawing resources in it. A panic in it is caught and logged, and never reaches X-Plane.

## Creating the Window

| Function | Does |
| --- | --- |
| `ImguiWindow::create(&options, ui)` | A window with the default settings. The UI fills the window, in Dear ImGui's small built-in font. |
| `ImguiWindow::create_with(&options, config, ui)` | The same, set up by an `ImguiConfig`. |

`options` is the `WindowOptions` from the [Windows](./9_Windows.md#creating-a-window) chapter. It holds the title, the position and size in [boxels](./Glossary.md#boxel), the layer and the frame. Both return `Result<ImguiWindow, ImguiError>`. The `ImguiWindow` is the [handle](./Glossary.md#handle). Dropping it destroys the window.

An `ImguiWindow` works like a `WindowRef` (it derefs to one), so `set_visible`, `geometry`, `set_positioning_mode` and the rest work on it. Each window has its own Dear ImGui context, so a plugin can have several.

### `ImguiConfig`

```rust,ignore
ImguiConfig::new()
    .xplane_font(16.0)
    // Take the keyboard only while a text field is being edited.
    .keyboard_focus(KeyboardFocus::WhileTyping)
    // No blue outline while the window has the keyboard.
    .focus_outline(None)
    .setup(|context| {
        // Let Tab, the arrows, Space and Enter reach every widget.
        let io = context.io_mut();
        io.set_config_flags(io.config_flags() | dear_imgui::ConfigFlags::NAV_ENABLE_KEYBOARD);
    })
```

| Method | Default | Does |
| --- | --- | --- |
| `xplane_font(size)` | Built-in font | Use X-Plane's own font (`Resources/fonts/DejaVuSans.ttf`) at `size` pixels. Easier to read than the built-in one. |
| `font(path, size)` | None | Load a `.ttf` or `.otf` font. The first one added is the default. |
| `keyboard_focus(mode)` | `WhileHovered` | When the window takes the keyboard. See [The Keyboard](#the-keyboard). |
| `focus_outline(color)` | `Some(ImguiConfig::FOCUS_BLUE)` | The outline drawn while the window has the keyboard, or `None`. |
| `fill_window(fill)` | `true` | Whether the UI fills the X-Plane window. See below. |
| `setup(closure)` | None | Runs once, before the first frame, with the Dear ImGui context. Use it for the style, colors, extra fonts and flags. |

`xplm-oxide` never writes Dear ImGui's settings file, `imgui.ini`, into the X-Plane folder.

**With `fill_window(false)`, you make your own Dear ImGui windows.** The closure doesn't run inside a window that fills the X-Plane window. Make Dear ImGui windows yourself instead, which the user can move and resize inside it:

```rust,ignore
let config = ImguiConfig::new().fill_window(false);
ImguiWindow::create_with(&options, config, |ui| {
    let _shown = ui
        .window("Tools")
        .size([200.0, 120.0], dear_imgui::Condition::FirstUseEver)
        .build(|| {
            ui.text("A Dear ImGui window inside the X-Plane window");
        });
})
```

## Reaching the Plugin Struct

The sample's UI closure owns everything it uses, which is the [dataref](./Glossary.md#dataref), the note and the count. That's usually easiest.

When the UI does need the [plugin struct](./Glossary.md#plugin-struct), call [`with_state`](./Glossary.md#with_state) and handle `StateError::Busy`, as in [Plugin State and Messages](./7_Plugin_State_and_Messages.md#reaching-the-plugin-struct):

```rust,ignore
if ui.button("Count") {
    let counted = MyPlugin::with_state(|plugin| {
        plugin.clicks = plugin.clicks.saturating_add(1);
        plugin.clicks
    });
    match counted {
        Ok(clicks) => log!("imgui: {clicks} clicks\n"),
        Err(err) => log!("imgui: click not counted: {err}\n"),
    }
}
```

The menu that shows the window again needs only the window, so its [handler](./Glossary.md#handler) keeps a copy of the window's `WindowRef` (`*window`), as in the [Windows](./9_Windows.md#changing-the-window-windowref) chapter. So the menu must go before the window in `plugin_stop`, and is declared before it in the struct.

## The Mouse and Keyboard

The mouse and keys go to Dear ImGui:

- **Clicks over a widget go to Dear ImGui.** Other clicks go through to whatever is behind the window, if it has no frame. A window with X-Plane's frame keeps all the clicks on it.
- **The window takes the [keyboard focus](./Glossary.md#keyboard-focus) while the mouse is over it.** While it has the focus, keys go to Dear ImGui and X-Plane's key commands don't work. A blue outline shows around the window. Moving the mouse away ends any typing and gives the keyboard back to X-Plane.
- **`KeyboardFocus::WhileTyping`** takes the keyboard only while the mouse is over the window and a text field is being edited. X-Plane's keys keep working while the user is only clicking buttons.

### The Keyboard

Text fields understand the usual editing keys and shortcuts, such as Cmd+A, C, V, X, Y and Z on macOS, and Ctrl with the same keys on Windows and Linux.

**Tab moves only between text fields, sliders and drags.** That's Dear ImGui's rule. To Tab through buttons and checkboxes too, and drive the window with the arrows, Space and Enter, turn on keyboard navigation in `setup` (`NAV_ENABLE_KEYBOARD`, in the [`ImguiConfig`](#imguiconfig) fragment above).

**Show which field is being typed in** with `focus_ring(ui)`, called straight after the text field. It draws a thin gray outline around the field while it's active. The ring goes around the whole widget, label included, so the sample gives the field a hidden label (`"##note"`) and draws its visible label with `ui.text` before it. `focus_ring_with_color` takes another color.

### Scrolling

**Sideways scrolling doesn't work on macOS.** X-Plane 12.4.4 passes sideways scrolling (a trackpad swipe, or Shift + wheel) to plugin windows with no amount ([SDK discrepancy 12](https://github.com/inner-marker/xplm-oxide/blob/master/docs/sdk-discrepancies.md#12-mouse-wheel-and-modifiers-in-plugin-windows)). Drag the horizontal scrollbar instead. On Windows and Linux, `xplm-oxide` turns Shift + wheel into sideways scrolling, but that hasn't been tried there.

## When Something Goes Wrong

If a frame fails (a texture can't be made, or X-Plane refuses the drawing), the window logs the first error once and keeps trying. `frame_error()` returns that first error, for checking from your code:

```rust,ignore
if let Some(window) = &self.window
    && let Some(err) = window.frame_error()
{
    log!("imgui: the window's frames fail: {err}\n");
}
```

`ImguiError` says which part failed. It's one of `Setup` (Dear ImGui or a font), `Window` (the X-Plane window), `Frame`, `Texture` or `Draw`.

## Dear ImGui or Widgets?

| | Dear ImGui | Widgets |
| --- | --- | --- |
| Look | Dear ImGui's own style, which you can change | X-Plane's widget style |
| Code | A closure that describes the UI each frame | Widget objects that send messages |
| Needs | The `imgui` feature, a C++ compiler, X-Plane 12.4.4 | Nothing extra, any X-Plane 12 |
| Best for | Tool windows, settings, debugging, lots of controls | A few simple controls, or plugins for X-Plane before 12.4.4 |

[Widgets](./12_Widgets.md) has its own chapter.
