// Chapter 12, Widgets: the fragments, checked here. Not a whole program in the book.
use std::cell::Cell;
use std::rc::Rc;

use xplm_oxide::prelude::*;

#[xplm_plugin(
    name = "Chapter 12 fragments",
    signature = "com.example.ch12-fragments",
    description = "The chapter's fragments, compiled."
)]
#[derive(Default)]
pub struct MyPlugin {
    window: Option<Widget>,
}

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

fn more_controls(window: &Widget) -> Result<(), WidgetError> {
    // A password field shows dots; a sub-window draws a panel behind a group of controls.
    let _password = TextField::new(Rect::new(110, 360, 300, 340))
        .password(true)
        .create(window)?;
    let _panel = SubWindow::new(Rect::new(105, 335, 305, 250))
        .style(SubWindowStyle::Panel)
        .create(window)?;
    let save = Button::push("Save", Rect::new(110, 240, 200, 220)).create(window)?;
    // Grey the button out until there's something to save.
    save.set_enabled(false)
}

fn pop_out(window: &Widget) -> Result<(), WidgetError> {
    // Needs `XPLMFeature::UseNativeWidgetWindows`, turned on before the window is made.
    match window.underlying_window()? {
        Some(native) => native.set_positioning_mode(WindowPositioningMode::PopOut, None),
        None => log!("widgets: no native window to pop out\n"),
    }
    // The popped-out window can be resized: keep the controls in place.
    window.keep_children_in_place()
}

fn raw_messages(window: &Widget) -> Result<(), WidgetError> {
    window.on_message(|_widget, message| {
        if message.known() == Some(WidgetMessage::Shown) {
            log!("widgets: the window was shown\n");
        }
        MessageHandled::NotHandled
    })
}

impl Plugin for MyPlugin {
    fn plugin_start(&mut self) {
        // Before any widget is made, so widget windows are modern X-Plane windows.
        if let Err(err) = XPLMFeature::UseNativeWidgetWindows.set_enabled(true) {
            log!("widgets: {err}\n");
        }
        let created = MainWindow::new("Fragments", Rect::new(100, 620, 460, 200)).create();
        match created {
            Ok(window) => {
                let results = [
                    radio_buttons(&window),
                    captured_state(&window),
                    more_controls(&window),
                    pop_out(&window),
                    window.move_by(10, 0),
                    raw_messages(&window),
                ];
                for result in results {
                    if let Err(err) = result {
                        log!("widgets: {err}\n");
                    }
                }
                self.window = Some(window);
            }
            Err(err) => log!("widgets: {err}\n"),
        }
    }

    fn plugin_stop(&mut self) {
        self.window = None;
    }
    fn plugin_enable(&mut self) {}
    fn plugin_disable(&mut self) {}
    fn plugin_receive_message(&mut self, _msg: PluginMessage) {}
}
