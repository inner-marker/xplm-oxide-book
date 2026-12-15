// Chapter 12, Widgets. Like `ex19_widgets` in xplm-oxide, but events go to the plugin struct.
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
