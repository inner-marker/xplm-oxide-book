// Chapter 17, Camera. Like `ex9_camera_control` in xplm-oxide, starting from the current view.
use xplm_oxide::prelude::*;

/// The sim's clock, in seconds since X-Plane started.
const CLOCK: &str = "sim/time/total_running_time_sec";
const MENU_NAME: &str = "Camera Tour";

/// How fast the camera turns, in degrees a second, and rises, in metres a second.
const TURN_RATE: f32 = 20.0;
const RISE_RATE: f32 = 2.0;
/// How far it rises before it stops, in metres.
const MAX_RISE: f32 = 50.0;

#[xplm_plugin(
    name = "Camera Plugin in Rust",
    signature = "com.example.camera",
    description = "Takes the camera from the current view and turns it slowly.",
    new = CameraPlugin::new,
)]
pub struct CameraPlugin {
    /// Controls the camera while `Some`. Dropping it gives the camera back.
    camera: Option<CameraControlHandle>,
    /// Where the view was when we took the camera, and when.
    start: CameraPosition,
    start_time: f32,
    clock: Option<DataRefFloat>,
    menu: Option<Menu>,
    plugins_menu_item: Option<(MenuID, MenuItemIndex)>,
    take_item: Option<MenuItemIndex>,
    release_item: Option<MenuItemIndex>,
}

impl CameraPlugin {
    fn new() -> Self {
        Self {
            camera: None,
            start: CameraPosition::default(),
            start_time: 0.0,
            clock: None,
            menu: None,
            plugins_menu_item: None,
            take_item: None,
            release_item: None,
        }
    }

    /// Take the camera where the view is now. It's ours until the user picks another view.
    fn take_camera(&mut self) {
        let Some(clock) = &self.clock else {
            log!("camera: no clock, so no tour\n");
            return;
        };
        self.start = read_camera_position();
        self.start_time = clock.get();
        // A new handle replaces any old one; the old one's drop then leaves the camera alone.
        self.camera = Some(CameraControlHandle::create_plugin_fn::<Self>(
            CameraControlDuration::UntilViewChanges,
            Self::on_camera,
        ));
        log!("camera: took the camera\n");
    }

    /// The camera callback: X-Plane calls it every frame while we have the camera. Fill in the
    /// whole position and return `true` to keep it, or return `false` to give it back.
    fn on_camera(&mut self, position: &mut CameraPosition, is_losing_control: bool) -> bool {
        if is_losing_control {
            // The user picked another view. The return value is ignored now.
            log!("camera: X-Plane took the camera back\n");
            return false;
        }
        let Some(clock) = &self.clock else {
            return false;
        };
        let seconds = clock.get() - self.start_time;
        *position = CameraPosition {
            y: self.start.y + (seconds * RISE_RATE).min(MAX_RISE),
            heading: (self.start.heading + seconds * TURN_RATE).rem_euclid(360.0),
            // The rest as it was: place, pitch, roll and zoom.
            ..self.start
        };
        true
    }

    fn on_menu(&mut self, item: Option<MenuItemIndex>) {
        if item.is_some() && item == self.take_item {
            self.take_camera();
        } else if item.is_some() && item == self.release_item {
            // Dropping the handle gives the camera back, if it still has it.
            self.camera = None;
            log!("camera: gave the camera back\n");
        }
    }

    fn create_menu(&mut self) -> Result<(), String> {
        let plugins_menu = get_plugin_menu_id().ok_or("no Plugins menu")?;
        let parent_item = append_item_to(plugins_menu, MENU_NAME).map_err(|err| err.to_string())?;
        self.plugins_menu_item = Some((plugins_menu, parent_item));
        let mut menu = Menu::create_with_plugin_handler::<Self>(
            MENU_NAME,
            Some(plugins_menu),
            parent_item.as_raw(),
            Self::on_menu,
        )
        .map_err(|err| err.to_string())?;
        self.take_item = Some(
            menu.append_item("Take the camera")
                .map_err(|err| err.to_string())?,
        );
        self.release_item = Some(
            menu.append_item("Give the camera back")
                .map_err(|err| err.to_string())?,
        );
        self.menu = Some(menu);
        Ok(())
    }
}

impl Plugin for CameraPlugin {
    fn plugin_start(&mut self) {
        match DataRefFloat::find(CLOCK) {
            Ok(clock) => self.clock = Some(clock),
            Err(err) => log!("camera: couldn't find {CLOCK}: {err}\n"),
        }
        if let Err(err) = self.create_menu() {
            log!("camera: couldn't create the menu: {err}\n");
        }
    }

    fn plugin_stop(&mut self) {
        // Give the camera back while X-Plane is still running.
        self.camera = None;
        self.menu = None;
        if let Some((plugins_menu, item)) = self.plugins_menu_item.take() {
            remove_item_from(plugins_menu, item);
        }
    }

    fn plugin_enable(&mut self) {}
    fn plugin_disable(&mut self) {}
    fn plugin_receive_message(&mut self, _msg: PluginMessage) {}
}
