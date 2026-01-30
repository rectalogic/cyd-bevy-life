use bevy::{platform::time::Instant as BevyInstant, prelude::*};
use core::{ops::DerefMut, time::Duration as CoreDuration};
use embassy_time::Instant;
use touchscreen::Touchscreen;

use crate::{display::Display, life::Grid};

static mut START: Option<Instant> = None;

pub fn plugin(app: &mut App) {
    unsafe {
        START = Some(Instant::now());
        BevyInstant::set_elapsed(elapsed);
    }
    let mut grid = Grid::new();
    grid.randomize();
    app.add_plugins(MinimalPlugins)
        .insert_resource(grid)
        .add_systems(PreUpdate, touches)
        .add_systems(Update, update)
        .add_systems(Last, render);
}

fn elapsed() -> CoreDuration {
    unsafe { START.unwrap().elapsed().into() }
}

// XXX need to poll this more frequently
fn touches(mut display: NonSendMut<Display>, mut grid: ResMut<Grid>) -> Result<(), BevyError> {
    while let Some(touch) = display
        .get_touch_event()
        .map_err(|_| BevyError::from("touches failed"))?
    {
        grid.handle_touch((touch.x as u32, touch.y as u32));
    }
    Ok(())
}

fn update(mut grid: ResMut<Grid>) {
    grid.update();
}

fn render(grid: Res<Grid>, mut display: NonSendMut<Display>) -> Result<(), BevyError> {
    grid.render(display.as_deref_mut().deref_mut())
        .map_err(|_| BevyError::from("render failed"))?;
    Ok(())
}
