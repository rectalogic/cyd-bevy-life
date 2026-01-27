use bevy::prelude::*;

pub fn plugin(app: &mut App) {
    app.add_systems(Update, update);
}

fn update(time: Res<Time>) {
    log::info!("Update {time:?}");
}
