use bevy::{platform::time::Instant as BevyInstant, prelude::*};
use core::time::Duration as CoreDuration;
use embassy_time::Instant;

static mut START: Option<Instant> = None;

pub fn plugin(app: &mut App) {
    unsafe {
        START = Some(Instant::now());
        BevyInstant::set_elapsed(elapsed);
    }
    app.add_plugins(MinimalPlugins).add_systems(Update, update);
}

fn elapsed() -> CoreDuration {
    unsafe { START.unwrap().elapsed().into() }
}

fn update(time: Res<Time<Virtual>>) {
    log::info!("Update {time:?}");
}
