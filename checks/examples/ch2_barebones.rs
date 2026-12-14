// Chapter 2, Barebones. Matches `ex1_bare_bones` in xplm-oxide.
use xplm_oxide::prelude::*;

#[xplm_plugin(
    name = "Barebones Plugin in Rust",
    signature = "com.example.barebones",
    description = "A plugin that loads and logs a line, and nothing else."
)]
#[derive(Default)]
pub struct BareBonesPlugin;

impl Plugin for BareBonesPlugin {
    fn plugin_start(&mut self) {
        log!("barebones: started\n");
    }
    fn plugin_stop(&mut self) {}
    fn plugin_enable(&mut self) {}
    fn plugin_disable(&mut self) {}
    fn plugin_receive_message(&mut self, _msg: PluginMessage) {}
}
