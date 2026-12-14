// Appendix, Building, Installing and Shipping: the fragments, checked here.
use xplm_oxide::prelude::*;

#[xplm_plugin(
    name = "Appendix fragments",
    signature = "com.example.appendix-fragments",
    description = "The appendix's fragments, compiled."
)]
#[derive(Default)]
pub struct MyPlugin;

impl Plugin for MyPlugin {
    // Built with `features = ["xplm420"]`: on X-Plane older than 12.3.0, log why and don't start.
    const MINIMUM_SDK: SdkVersion = SdkVersion::V420;

    fn plugin_start(&mut self) {
        // Use something from XPLM 4.3 only when this X-Plane has it.
        match require_sdk_version(SdkVersion::V430) {
            Ok(()) => log!("appendix: XPLM 4.3 is here\n"),
            Err(err) => log!("appendix: carrying on without XPLM 4.3: {err}\n"),
        }
    }

    fn plugin_stop(&mut self) {}
    fn plugin_enable(&mut self) {}
    fn plugin_disable(&mut self) {}
    fn plugin_receive_message(&mut self, _msg: PluginMessage) {}
}
