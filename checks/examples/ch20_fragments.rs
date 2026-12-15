// Chapter 20, Weather: the fragments, checked here. Not a whole program in the book.
use xplm_oxide::prelude::*;

#[xplm_plugin(
    name = "Chapter 20 fragments",
    signature = "com.example.ch20-fragments",
    description = "The chapter's fragments, compiled."
)]
#[derive(Default)]
pub struct MyPlugin {}

/// Fog: little visibility, and the dewpoint at the temperature (saturated air).
const FOG_VISIBILITY_M: f32 = 300.0;
const FOG_TEMPERATURE_C: f32 = 10.0;

fn fog_at(airport: &str) {
    let fog = WeatherInfo {
        temperature_c: Some(FOG_TEMPERATURE_C),
        dewpoint_c: Some(FOG_TEMPERATURE_C),
        visibility_m: FOG_VISIBILITY_M,
        ..WeatherInfo::default()
    };
    // Replace every report this plugin set before, from X-Plane's next recalculation.
    update_weather(WeatherUpdateMode::default(), |batch| {
        if let Err(err) = batch.set_at_airport(airport, &fog) {
            log!("weather: {err}\n");
        }
    });
}

fn clear_fog_at(airport: &str) {
    let now = WeatherUpdateMode {
        incremental: true,
        immediately: true,
    };
    update_weather(now, |batch| {
        // Other sources (downloaded METARs, X-Plane's own) are used there again.
        if let Err(err) = batch.erase_at_airport(airport) {
            log!("weather: {err}\n");
        }
    });
}

fn clouds_and_layers(weather: &WeatherAtLocation) {
    for cloud in &weather.info.cloud_layers {
        if cloud.coverage > 0.0 {
            log!(
                "weather: cloud type {} from {} m to {} m, {:.0}% cover\n",
                cloud.cloud_type,
                cloud.base_msl_m,
                cloud.top_msl_m,
                cloud.coverage * 100.0
            );
        }
    }
    // Temperatures at X-Plane's fixed heights (X-Plane 12.3.0 and later).
    let known = weather.info.temperature_layers_c.iter().flatten().count();
    log!("weather: {known} temperature layers\n");
}

impl Plugin for MyPlugin {
    fn plugin_start(&mut self) {}
    fn plugin_stop(&mut self) {}

    fn plugin_enable(&mut self) {
        fog_at("KSEA");
        clear_fog_at("KSEA");
        clouds_and_layers(&weather_at_location(47.449, -122.309, 1_000.0));
    }

    fn plugin_disable(&mut self) {}
    fn plugin_receive_message(&mut self, _msg: PluginMessage) {}
}
