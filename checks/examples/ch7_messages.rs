// Chapter 7, Plugin State and Messages. Like the message handling in `ex15_planes` in xplm-oxide.
use xplm_oxide::prelude::*;

/// X-Plane's index for the user's aircraft. AI aircraft are 1 and up.
const USER_AIRCRAFT: u32 = 0;

#[xplm_plugin(
    name = "Messages Plugin in Rust",
    signature = "com.example.messages",
    description = "Logs the messages X-Plane sends, and counts loads of the user's aircraft."
)]
#[derive(Default)]
pub struct MessagesPlugin {
    /// How many times the user's aircraft has been loaded.
    user_aircraft_loads: u32,
}

impl Plugin for MessagesPlugin {
    fn plugin_start(&mut self) {}
    fn plugin_stop(&mut self) {}
    fn plugin_enable(&mut self) {}
    fn plugin_disable(&mut self) {}

    fn plugin_receive_message(&mut self, msg: PluginMessage) {
        // Messages from other plugins mean whatever those plugins say they mean.
        if msg.from != XPLM_PLUGIN_XPLANE {
            log!("messages: message {:#x} from plugin {}\n", msg.message, msg.from);
            return;
        }

        match XPLMMessage::from_raw(msg.message, msg.as_ptr()) {
            Some(XPLMMessage::PlaneLoaded(USER_AIRCRAFT)) => {
                self.user_aircraft_loads = self.user_aircraft_loads.saturating_add(1);
                log!(
                    "messages: your aircraft loaded ({} so far)\n",
                    self.user_aircraft_loads
                );
            }
            Some(message) => log!("messages: X-Plane says {message:?}\n"),
            None => log!("messages: X-Plane sent message {:#x}\n", msg.message),
        }
    }
}
