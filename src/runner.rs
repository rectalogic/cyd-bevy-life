use bevy::prelude::*;
use embassy_time::{Duration, Ticker};

pub async fn run(mut app: App, fps: u8) -> ! {
    app.finish();
    app.cleanup();
    let duration = Duration::from_millis(1000 / fps as u64);
    let mut ticker = Ticker::every(duration);
    loop {
        app.update();
        ticker.next().await;
    }
}
