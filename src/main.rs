mod bird;
mod pipe;
mod collision;
mod setup;
mod score;

use bevy::prelude::*;

fn main() {
    App::new()
        .add_plugins(DefaultPlugins.set(ImagePlugin::default_nearest()))
        .add_plugins(pipe::PipePlugin)
        .add_plugins(collision::CollisionPlugin)
        .add_plugins(score::ScorePlugin)
        .add_plugins(setup::SoundAndBgPlugin)
        .add_plugins(bird::BirdPlugin)
        .run();
}