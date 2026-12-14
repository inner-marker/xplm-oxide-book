// Chapter 4, Datarefs: the fragments marked `ignore` in the chapter that aren't part of the whole
// sample, checked here. Not shown in the book as a whole program.
use xplm_oxide::prelude::*;

#[xplm_plugin(
    name = "Datarefs Fragments",
    signature = "com.example.datarefs_fragments",
    description = "Compile check for chapter 4's fragments."
)]
#[derive(Default)]
pub struct FragmentsPlugin;

/// `sim/aircraft/view/acf_ICAO` is `byte[40]`.
const ICAO_LEN: usize = 40;

fn arrays() {
    // Arrays.
    if let Ok(n1) = DataRefFloatArray::find("sim/flightmodel/engine/ENGN_N1_") {
        // Read two values, starting at index 0: engines 1 and 2.
        let values: Vec<f32> = n1.get(0, 2);
        log!("N1: {values:?}\n");
    }

    // Strings.
    if let Ok(icao) = DataRefByteArray::find("sim/aircraft/view/acf_ICAO") {
        let bytes = icao.get(0, ICAO_LEN);
        // The string ends at the first NUL byte, if there is one.
        let text_bytes = bytes.split(|&b| b == 0).next().unwrap_or_default();
        let text = String::from_utf8_lossy(text_bytes);
        log!("ICAO: {text}\n");
    }
}

fn any_type() {
    match DataRef::find("sim/flightmodel/position/elevation") {
        Ok(dataref) => log!("{} is a {:?}\n", dataref.name(), dataref.data_type()),
        Err(err) => log!("not found: {err}\n"),
    }
}

impl Plugin for FragmentsPlugin {
    fn plugin_start(&mut self) {
        arrays();
        any_type();
    }
    fn plugin_stop(&mut self) {}
    fn plugin_enable(&mut self) {}
    fn plugin_disable(&mut self) {}
    fn plugin_receive_message(&mut self, _msg: PluginMessage) {}
}
