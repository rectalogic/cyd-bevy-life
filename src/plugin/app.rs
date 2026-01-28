use bevy::{platform::time::Instant as BevyInstant, prelude::*};
use core::{ops::DerefMut, time::Duration as CoreDuration};
use embassy_time::Instant;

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
        .add_systems(Update, update)
        .add_systems(Last, render);
}

fn elapsed() -> CoreDuration {
    unsafe { START.unwrap().elapsed().into() }
}

fn update(mut grid: ResMut<Grid>) {
    grid.update();
}

fn render(grid: Res<Grid>, mut display: NonSendMut<Display>) {
    //XXX how do we get the display error type?
    grid.render(display.as_deref_mut().deref_mut()).unwrap();
}
