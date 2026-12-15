// Chapter 15, Shared Data: the fragments, checked here. Not a whole program in the book.
use xplm_oxide::prelude::*;

#[xplm_plugin(
    name = "Chapter 15 fragments",
    signature = "com.example.ch15-fragments",
    description = "The chapter's fragments, compiled."
)]
#[derive(Default)]
pub struct MyPlugin {
    shared: Vec<SharedData>,
}

fn with_closure() -> Result<SharedData, ShareError> {
    // A callback that needs nothing from the plugin struct: it finds the counter by name.
    SharedData::share_with_callback("example/shared/counter", DataRefType::Int, || {
        if let Ok(counter) = DataRefInt::find("example/shared/counter") {
            log!("shared: the counter is now {}\n", counter.get());
        }
    })
}

fn shared_array() -> Result<SharedData, String> {
    let shared = SharedData::share("example/shared/levels", DataRefType::FloatArray)
        .map_err(|err| err.to_string())?;
    let levels = DataRefFloatArray::find(shared.name()).map_err(|err| err.to_string())?;
    // A new shared array has one element. Writing three makes it three long.
    levels.set(&[0.25, 0.5, 0.75], 0).map_err(|err| err.to_string())?;
    let values = levels.get(0, 8);
    log!("shared: levels has {} values\n", values.len());
    Ok(shared)
}

impl Plugin for MyPlugin {
    fn plugin_start(&mut self) {
        match with_closure() {
            Ok(shared) => self.shared.push(shared),
            Err(err) => log!("shared: {err}\n"),
        }
        match shared_array() {
            Ok(shared) => self.shared.push(shared),
            Err(err) => log!("shared: {err}\n"),
        }
    }

    fn plugin_stop(&mut self) {
        self.shared.clear();
    }

    fn plugin_enable(&mut self) {}
    fn plugin_disable(&mut self) {}
    fn plugin_receive_message(&mut self, _msg: PluginMessage) {}
}
