# Widgets

[Widgets](./Glossary.md#widget) are X-Plane's own controls, such as windows, buttons, text fields, check boxes, sliders and progress bars, drawn in X-Plane's widget style. This chapter builds a small fuel planning dialog from them.

It builds on [Menus](./8_Menus.md) and [Plugin State and Messages](./7_Plugin_State_and_Messages.md). The library's matching example is [`ex19_widgets`](https://github.com/inner-marker/xplm-oxide/blob/master/examples/ex19_widgets.rs).

**Widgets work on any X-Plane 12.** Only popping a widget window out (`underlying_window`) needs X-Plane 12.4.4 (XPLM 4.4, the `xplm440` [feature](./Glossary.md#cargo-feature), on by default).

## Widgets or Dear ImGui?

Both make tool windows. [Dear ImGui](./10_Dear_ImGui.md) has more controls and describes the window in code each [frame](./Glossary.md#frame). Widgets are objects you create once, and they need nothing extra.

| | Widgets | Dear ImGui |
| --- | --- | --- |
| Look | X-Plane's widget style | Dear ImGui's own style, which you can change |
| Code | Widget objects, with events arriving in a [callback](./Glossary.md#callback) | A closure that describes the UI each frame |
| Needs | Nothing extra, any X-Plane 12 | The `imgui` feature, a C++ compiler, X-Plane 12.4.4 |
| Best for | A few simple controls, or older X-Plane versions | Tool windows, settings, debugging, lots of controls |

## The Code

```rust,no_run
use xplm_oxide::prelude::*;

/// The window's title, and the name of our item in the Plugins menu.
const TITLE: &str = "Fuel Planner";

/// The window's size, and its distance from the bottom-left corner of the screen, in boxels.
const WIDTH: i32 = 320;
const HEIGHT: i32 = 200;
const MARGIN: i32 = 100;

// Where each control goes, measured from the window's bottom-left corner (y up).
// `Rect::new(left, top, right, bottom)`. The title bar takes the top 20 or so.
const NAME_LABEL: Rect = Rect::new(10, 165, 70, 145);
const NAME: Rect = Rect::new(75, 165, 310, 145);
const RESERVE: Rect = Rect::new(10, 135, 250, 115);
const FUEL_LABEL: Rect = Rect::new(10, 105, 70, 85);
const FUEL: Rect = Rect::new(75, 105, 250, 85);
const FUEL_VALUE: Rect = Rect::new(255, 105, 310, 85);
const FUEL_BAR: Rect = Rect::new(10, 75, 310, 60);
const SAVE: Rect = Rect::new(10, 40, 120, 20);

/// The fuel slider: 0 to 100 percent, starting at half. A click beside the thumb moves it by 10.
const FUEL_MAX: i32 = 100;
const FUEL_START: i32 = 50;
const FUEL_STEP: i32 = 10;

/// The longest plan name, in characters.
const NAME_LENGTH: usize = 40;

/// The controls we read and change. `WidgetRef`s are small handles that can be copied.
#[derive(Debug, Clone, Copy)]
struct Controls {
    name: WidgetRef,
    reserve: WidgetRef,
    fuel: WidgetRef,
    fuel_value: WidgetRef,
    fuel_bar: WidgetRef,
    save: WidgetRef,
}

#[xplm_plugin(
    name = "Widgets Plugin in Rust",
    signature = "com.example.widgets",
    description = "A fuel planning dialog built from X-Plane's widgets.",
    new = WidgetsPlugin::new,
)]
pub struct WidgetsPlugin {
    /// Our submenu, which shows the window again.
    menu: Option<Menu>,
    /// The item we added to X-Plane's Plugins menu, which the submenu hangs from.
    plugins_menu_item: Option<(MenuID, MenuItemIndex)>,
    /// The window. Dropping it destroys the window and every widget in it.
    window: Option<Widget>,
    /// Handles to the controls inside the window.
    controls: Option<Controls>,
}

impl WidgetsPlugin {
    fn new() -> Self {
        Self {
            menu: None,
            plugins_menu_item: None,
            window: None,
            controls: None,
        }
    }

    /// Build the window and its controls.
    fn create_dialog(&mut self) -> Result<(), WidgetError> {
        // Widgets are placed in X-Plane's desktop coordinates, so start from the screen's corner.
        let screen = get_screen_bounds_global();
        let left = screen.left.saturating_add(MARGIN);
        let bottom = screen.bottom.saturating_add(MARGIN);
        let at = |rect: Rect| shift(rect, left, bottom);

        let window = MainWindow::new(TITLE, at(Rect::new(0, HEIGHT, WIDTH, 0)))
            .close_box(true)
            .create()?;

        let _name_label = Caption::new("Name:", at(NAME_LABEL)).create(&window)?;
        let name = TextField::new(at(NAME))
            .max_characters(NAME_LENGTH)
            .create(&window)?;
        let reserve = Button::check_box("Add 45 min reserve", at(RESERVE)).create(&window)?;
        let _fuel_label = Caption::new("Fuel:", at(FUEL_LABEL)).create(&window)?;
        let fuel = ScrollBar::new(at(FUEL), 0, FUEL_MAX)
            .slider()
            .position(FUEL_START)
            .page_amount(FUEL_STEP)
            .create(&window)?;
        let fuel_value = Caption::new(&percent(FUEL_START), at(FUEL_VALUE)).create(&window)?;
        let fuel_bar = ProgressBar::new(at(FUEL_BAR), 0, FUEL_MAX)
            .position(FUEL_START)
            .create(&window)?;
        let save = Button::push("Log the plan", at(SAVE)).create(&window)?;

        // Clicking the window's background stops typing in the name field.
        window.defocus_keyboard_on_click(Some(false))?;

        // Last of all, send the window's events to `on_dialog`. Every control's events travel
        // up to the window, so this one handler hears them all.
        window.on_event_plugin_fn::<Self>(Self::on_dialog)?;

        self.controls = Some(Controls {
            name,
            reserve,
            fuel,
            fuel_value,
            fuel_bar,
            save,
        });
        self.window = Some(window);
        Ok(())
    }

    /// Every event from the window and its controls arrives here, with the plugin struct.
    fn on_dialog(&mut self, event: WidgetEvent, window: WidgetRef) -> MessageHandled {
        let Some(controls) = self.controls else {
            return MessageHandled::NotHandled;
        };
        let result = match event {
            WidgetEvent::ScrollBarMoved { scroll_bar } if scroll_bar == controls.fuel => {
                show_fuel(controls)
            }
            WidgetEvent::PushButtonPressed { button } if button == controls.save => {
                log_plan(controls)
            }
            // The close box doesn't close the window by itself.
            WidgetEvent::CloseButtonPushed => window.hide(),
            // Anything else: let X-Plane carry on as usual (typing, drawing, ...).
            _ => return MessageHandled::NotHandled,
        };
        if let Err(err) = result {
            log!("widgets: {err}\n");
        }
        MessageHandled::Handled
    }

    /// Runs when the user chooses our menu item: show the window again.
    fn on_menu(&mut self, _item: Option<MenuItemIndex>) {
        if let Some(window) = &self.window
            && let Err(err) = window.show().and_then(|()| window.bring_to_front())
        {
            log!("widgets: couldn't show the window: {err}\n");
        }
    }

    /// A submenu under Plugins with one item, "Show window".
    fn create_menu(&mut self) -> Result<(), String> {
        let plugins_menu = get_plugin_menu_id().ok_or("no Plugins menu")?;
        let parent_item = append_item_to(plugins_menu, TITLE).map_err(|err| err.to_string())?;
        self.plugins_menu_item = Some((plugins_menu, parent_item));
        let mut menu = Menu::create_with_plugin_handler::<Self>(
            TITLE,
            Some(plugins_menu),
            parent_item.as_raw(),
            Self::on_menu,
        )
        .map_err(|err| err.to_string())?;
        let _item = menu
            .append_item("Show window")
            .map_err(|err| err.to_string())?;
        self.menu = Some(menu);
        Ok(())
    }
}

/// Copy the slider's value to the caption and the progress bar.
fn show_fuel(controls: Controls) -> Result<(), WidgetError> {
    let fuel = controls.fuel.scroll_position()?;
    controls.fuel_value.set_descriptor(&percent(fuel))?;
    controls.fuel_bar.set_progress_position(fuel)
}

/// Write the plan to `Log.txt`.
fn log_plan(controls: Controls) -> Result<(), WidgetError> {
    log!(
        "widgets: plan {:?}: fuel {}, reserve {}\n",
        controls.name.descriptor()?,
        percent(controls.fuel.scroll_position()?),
        controls.reserve.is_checked()?
    );
    Ok(())
}

fn percent(value: i32) -> String {
    format!("{value}%")
}

/// `rect`, moved right by `dx` and up by `dy`.
fn shift(rect: Rect, dx: i32, dy: i32) -> Rect {
    Rect::new(
        rect.left.saturating_add(dx),
        rect.top.saturating_add(dy),
        rect.right.saturating_add(dx),
        rect.bottom.saturating_add(dy),
    )
}

impl Plugin for WidgetsPlugin {
    fn plugin_start(&mut self) {
        if let Err(err) = self.create_dialog() {
            log!("widgets: couldn't create the window: {err}\n");
        }
        if let Err(err) = self.create_menu() {
            log!("widgets: couldn't create the menu: {err}\n");
        }
    }

    fn plugin_stop(&mut self) {
        self.menu = None;
        if let Some((plugins_menu, parent_item)) = self.plugins_menu_item.take() {
            remove_item_from(plugins_menu, parent_item);
        }
        self.controls = None;
        self.window = None;
    }

    fn plugin_enable(&mut self) {}
    fn plugin_disable(&mut self) {}
    fn plugin_receive_message(&mut self, _msg: PluginMessage) {}
}
```

In X-Plane, a "Fuel Planner" window appears near the bottom-left of the screen. Drag the slider, and the percentage and the bar follow it. Type a name, check the reserve box, and click **Log the plan**. [`Log.txt`](./Glossary.md#logtxt) then shows a line like this:

```text
widgets: plan "Morning hop": fuel 70%, reserve true
```

The close box hides the window. **Plugins → Fuel Planner → Show window** shows it again.

## A Tree of Widgets

A widget dialog is a tree. The **root** is a window (`MainWindow`). Everything else is a **child** inside it, such as captions, text fields and buttons. A child can have children of its own, such as a `SubWindow` panel with buttons on it.

`xplm-oxide` has two [handle](./Glossary.md#handle) types:

- **`Widget`** owns a root window. Keep it (the sample keeps it in the [plugin struct](./Glossary.md#plugin-struct)). **Dropping it destroys the window and every widget in it.** `MainWindow`'s `create()` returns one.
- **`WidgetRef`** is a small handle to any widget, which doesn't own it. You can copy it freely. Before each call, it checks that the widget still exists, and returns `WidgetError::Destroyed` if not, so an old handle can't reach the wrong widget. The other builders' `create(&parent)` return one.

A `Widget` works as a `WidgetRef` (it derefs to one), so `&window` can be the parent of a child.

Most widget methods return a `Result`, because the widget may have been destroyed.

## Placing Widgets

```rust,ignore
let at = |rect: Rect| shift(rect, left, bottom);
```

Every widget is placed with a `Rect`, `Rect::new(left, top, right, bottom)`, in X-Plane's desktop [boxels](./Glossary.md#boxel), with y up. These are the same coordinates as [windows](./9_Windows.md#where-a-window-goes) use. A child's `Rect` is also in desktop coordinates, not relative to its window.

So the sample writes each control's place relative to the window's bottom-left corner (the `NAME`, `FUEL` and other constants), and moves it with `shift` to wherever the window is. Without that, a dialog laid out for one screen can land off another.

A main window's title bar takes about 20 boxels at its top, so the sample's controls start below that.

## The Controls

Each control has a builder. Make it with `new` (or a shortcut), set options, then call `create(&parent)`.

| Builder | Makes | Options |
| --- | --- | --- |
| `MainWindow::new(title, rect)` | A window with a title bar. `create()` takes no parent. | `.close_box(true)`, `.style(MainWindowStyle::Translucent)`, `.hidden()` |
| `SubWindow::new(rect)` | A panel to group controls. | `.style(SubWindowStyle::Panel / Screen / ListView)` |
| `Caption::new(text, rect)` | A label. | `.lit(true)`, for captions on a `Screen` panel |
| `TextField::new(rect)` | A one-line text box. | `.text(..)`, `.max_characters(n)`, `.password(true)`, `.style(..)` |
| `Button::push(label, rect)` | A push button. | |
| `Button::check_box(label, rect)` | A check box. | `.checked(true)` |
| `Button::radio(label, rect)` | A radio button. | `.checked(true)` |
| `ScrollBar::new(rect, min, max)` | A scroll bar, or with `.slider()`, a slider. | `.position(n)`, `.page_amount(n)` (how far a click beside the thumb moves it) |
| `ProgressBar::new(rect, min, max)` | A progress bar. | `.position(n)` |

```rust,ignore
fn more_controls(window: &Widget) -> Result<(), WidgetError> {
    // A password field shows dots; a sub-window draws a panel behind a group of controls.
    let _password = TextField::new(Rect::new(110, 360, 300, 340))
        .password(true)
        .create(window)?;
    let _panel = SubWindow::new(Rect::new(105, 335, 305, 250))
        .style(SubWindowStyle::Panel)
        .create(window)?;
    let save = Button::push("Save", Rect::new(110, 240, 200, 220)).create(window)?;
    // Gray the button out until there's something to save.
    save.set_enabled(false)
}
```

To read and change them:

| Method | On | Does |
| --- | --- | --- |
| `descriptor()`, `set_descriptor(text)` | any widget | The text, such as a window's title, a button's label, a caption's text or a text field's contents. |
| `is_checked()`, `set_checked(bool)` | check boxes, radio buttons | Whether it's checked. `set_checked` sends no event. |
| `scroll_position()`, `set_scroll_position(n)`, `set_scroll_range(min, max)` | scroll bars | The thumb's position, and the range. |
| `set_progress_position(n)`, `set_progress_range(min, max)` | progress bars | How full it is. |
| `text_selection()`, `set_text_selection(start, end)` | text fields | The selected text. |
| `show()`, `hide()`, `is_visible()` | any widget | Whether it's shown. |
| `set_enabled(bool)`, `is_enabled()` | any widget | Grayed out or not. |
| `geometry()`, `set_geometry(rect)` | any widget | Its place. `set_geometry` doesn't move its children, but `move_by(dx, dy)` does. |
| `bring_to_front()` | a window | In front of other windows. |

## Events

```rust,ignore
window.on_event_plugin_fn::<Self>(Self::on_dialog)?;
```

When the user uses a control, it sends an event **up the tree**, to its parent and then to the window. So one [handler](./Glossary.md#handler) on the window hears every control.

The events arrive as a `WidgetEvent`:

| `WidgetEvent` | When |
| --- | --- |
| `PushButtonPressed { button }` | A push button was clicked. |
| `ButtonStateChanged { button, checked }` | A check box or radio button changed. |
| `TextFieldChanged { field }` | The user changed a text field's text. |
| `ScrollBarMoved { scroll_bar }` | A scroll bar or slider moved (often, while it's dragged). |
| `CloseButtonPushed` | The window's close box was clicked. |
| `Other(raw)` | Anything else, such as drawing and mouse movement. |

Each event names the control it's about, as a `WidgetRef`. Compare it with yours to see which one it was, as the sample's `on_dialog` does with `controls.fuel` and `controls.save`.

The handler returns `MessageHandled::Handled` for events it dealt with, and `MessageHandled::NotHandled` for the rest, so X-Plane carries on with them as usual. **Return `NotHandled` for events you don't use,** or typing, drawing and dragging can stop working.

**The close box doesn't close the window.** It sends `CloseButtonPushed`, and you hide the window (or drop it) yourself.

### Where the Handler Runs

There are two ways to set the handler:

- **`on_event_plugin_fn::<Self>(Self::on_dialog)`** calls a method of the plugin struct, as the sample does. The method gets `&mut self`, so it can use the plugin's fields.
- **`on_event(closure)`** calls a [closure](./Glossary.md#closure) that keeps its own state. That's copies of the controls' `WidgetRef`s, and an `Rc<Cell<_>>` for anything that changes. `ex19_widgets` works this way.

```rust,ignore
fn captured_state(window: &Widget) -> Result<(), WidgetError> {
    let button = Button::push("Count", Rect::new(110, 400, 200, 380)).create(window)?;
    // The closure's own state: no plugin struct, so it's never busy.
    let clicks = Rc::new(Cell::new(0_u32));
    window.on_event(move |event, _window| match event {
        WidgetEvent::PushButtonPressed { button: pressed } if pressed == button => {
            clicks.set(clicks.get().saturating_add(1));
            log!("widgets: {} clicks\n", clicks.get());
            MessageHandled::Handled
        }
        _ => MessageHandled::NotHandled,
    })
}
```

**A widget has one handler.** Setting another (with `on_event`, `on_event_plugin_fn` or `on_message`) replaces it.

**With `on_event_plugin_fn`, watch for [re-entrant calls](./Glossary.md#re-entrant-call).** X-Plane sends widget messages while your own code is running, for example as you create widgets, or when you change a text field with `set_descriptor`. That code may already be using the plugin struct (in `plugin_start`, or in the handler itself). Then the handler can't have it, so the event doesn't reach it. It's passed on as `NotHandled`, and logged unless it's an `Other` event. So follow these rules:

- Set the handler **after** creating the controls, as the sample does, so it doesn't see whatever creating them sends.
- In the handler, change only what doesn't send an event back up. Captions and progress bars are fine, as the sample shows.

If your dialog changes its own text fields or buttons often, use `on_event` with a closure instead. It doesn't need the plugin struct, so it's never busy.

### Radio Buttons

X-Plane turns a radio button on when it's clicked, but **doesn't turn the others off**. Do that in the handler:

```rust,ignore
fn radio_buttons(window: &Widget) -> Result<(), WidgetError> {
    let vfr = Button::radio("VFR", Rect::new(110, 530, 200, 510))
        .checked(true)
        .create(window)?;
    let ifr = Button::radio("IFR", Rect::new(210, 530, 300, 510)).create(window)?;

    // X-Plane turns a radio button on when it's clicked, but leaves the others on too.
    window.on_event(move |event, _window| match event {
        WidgetEvent::ButtonStateChanged {
            button,
            checked: true,
        } if button == vfr || button == ifr => {
            let other = if button == vfr { ifr } else { vfr };
            if let Err(err) = other.set_checked(false) {
                log!("widgets: {err}\n");
            }
            MessageHandled::Handled
        }
        _ => MessageHandled::NotHandled,
    })
}
```

### Raw Messages

Under the events are X-Plane's widget messages. `on_message` gets them all, as a `RawWidgetMessage` (`message`, `param1`, `param2`). `known()` turns the message number into a `WidgetMessage` such as `Shown`, `KeyPress` or `MouseDown`, where it's one X-Plane defines. Most plugins never need them.

```rust,ignore
fn raw_messages(window: &Widget) -> Result<(), WidgetError> {
    window.on_message(|_widget, message| {
        if message.known() == Some(WidgetMessage::Shown) {
            log!("widgets: the window was shown\n");
        }
        MessageHandled::NotHandled
    })
}
```

Widgets also have properties, read and set with `property` and `set_property`. Each takes a `WidgetProperty`, or a number of your own from `WIDGET_PROPERTY_USER_START` up.

## The Keyboard

A text field takes the [keyboard focus](./Glossary.md#keyboard-focus) when it's clicked, so typing goes to it and X-Plane's key commands stop. Give the keyboard back in one of these ways:

- `window.defocus_keyboard_on_click(Some(false))` gives it back when the user clicks the window's background, as in the sample. With `Some(true)`, the click goes no further. `None` turns it off.
- `give_keyboard_focus_to_xplane()` gives it back from your code.
- `take_keyboard_focus()` on a text field gives it the keyboard.

## Popping Out

```rust,ignore
fn pop_out(window: &Widget) -> Result<(), WidgetError> {
    // Needs `XPLMFeature::UseNativeWidgetWindows`, turned on before the window is made.
    match window.underlying_window()? {
        Some(native) => native.set_positioning_mode(WindowPositioningMode::PopOut, None),
        None => log!("widgets: no native window to pop out\n"),
    }
    // The popped-out window can be resized: keep the controls in place.
    window.keep_children_in_place()
}
```

A widget window can be moved out of X-Plane into a window of the operating system, like a [pop-out window](./Glossary.md#pop-out-window):

1. In `plugin_start`, **before creating any widget**, turn on X-Plane's modern widget windows with `XPLMFeature::UseNativeWidgetWindows.set_enabled(true)`.
2. `underlying_window()` then returns the X-Plane window behind the widget window, as a `WindowRef`. It's `None` without step 1.
3. Use the [`WindowRef` methods](./9_Windows.md#changing-the-window-windowref). `set_positioning_mode(WindowPositioningMode::PopOut, None)` pops it out, and `Free` brings it back.

**`underlying_window` needs X-Plane 12.4.4** (XPLM 4.4, the `xplm440` feature, on by default), because it returns a `WindowRef`.

**The user can resize a popped-out window,** and the controls don't follow it by themselves. `keep_children_in_place()` keeps them where they are, measured from the window's **bottom-left** corner, so making the window taller adds space above them. X-Plane's header doesn't say which corner ([SDK discrepancy 16](https://github.com/inner-marker/xplm-oxide/blob/master/docs/sdk-discrepancies.md#16-xpufixedlayout-keeps-the-bottom-left)).

`ex19_widgets` pops its window out and brings it back.

## Removing the Dialog

```rust,ignore
fn plugin_stop(&mut self) {
    // ...
    self.controls = None;
    self.window = None;
}
```

Dropping the `Widget` destroys the window, its children, and their handlers. Unlike a [`Window`](./9_Windows.md#removing-the-window), a widget may be dropped from inside its own handler. `xplm-oxide` frees the handler only after X-Plane says the widget is gone.

A handler also isn't called again while it's running. A message X-Plane sends from inside it, to the same widget, is passed on as `NotHandled`. So the sample's `window.hide()`, called in the window's own handler, works without the handler seeing its own messages.

## What Isn't Wrapped

`xplm-oxide` doesn't wrap custom widget classes (`XPCreateCustomWidget`), X-Plane's general graphics widget, or `XPUCreateWidgets` (building a dialog from a table). Mouse, key and resize messages arrive as raw numbers in `RawWidgetMessage`, not decoded.

## What Hasn't Been Tried

`ex19_widgets` has been run in X-Plane 12.4.4 on macOS. This chapter's sample and fragments have been compiled, not run. Widgets haven't been tried on Windows or Linux.
