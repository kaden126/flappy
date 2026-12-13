use std::hint::unreachable_unchecked;

use bevy::prelude::*;

use crate::collision::{Collider, CollisionEvent};

use crate::score::Score;
use crate::setup::{WINDOW_HEIGHT, WINDOW_WIDTH};

const SMALL_PIPE_HEIGHT: f32 = WINDOW_HEIGHT / 4.0;
const MEDIUM_PIPE_HEIGHT: f32 = WINDOW_HEIGHT / 2.0;
const LARGE_PIPE_HEIGHT: f32 = WINDOW_HEIGHT * (3.0 / 4.0);

const PIPE_WIDTH: f32 = 64.0;

const PIPE_SPEED: f32 = 250.0;
const PIPE_SPAWN_FREQUENCY: f32 = 3.5;

pub struct PipePlugin;

impl Plugin for PipePlugin {
    fn build(&self, app: &mut App) {
        app.insert_resource(PipeSpawnTimer(Timer::from_seconds(
            PIPE_SPAWN_FREQUENCY,
            TimerMode::Repeating,
        )))
        .add_systems(Update, (spawn, move_pipes))
        .add_observer(reset);
    }
}

#[derive(Resource)]
struct PipeSpawnTimer(Timer);

#[derive(Component, Default, Clone)]
pub struct Pipe;

fn obstacle(top_height: f32, bottom_height: f32) -> impl SceneList {
    let top_location = Vec3 {
        x: WINDOW_WIDTH / 2.0 + PIPE_WIDTH / 2.0,
        y: WINDOW_HEIGHT / 2.0 - top_height / 4.0,
        z: 0.0,
    };
    let top_half_size = Vec2 {
        x: PIPE_WIDTH / 2.0,
        y: top_height / 2.0,
    };

    let bottom_location = Vec3 {
        x: WINDOW_WIDTH / 2.0 + PIPE_WIDTH / 2.0,
        y: -WINDOW_HEIGHT / 2.0 + bottom_height / 4.0,
        z: 0.0,
    };
    let bottom_half_size = Vec2 {
        x: PIPE_WIDTH / 2.0,
        y: bottom_height / 2.0,
    };

    bsn_list! {
        Sprite {
            image: "pipe.png",
            flip_y: true,
            custom_size: { Some(Vec2 { x: PIPE_WIDTH, y: top_height }) }
        }
        Pipe
        Transform {
            translation: {top_location},
        }
        Collider {
            bounds: { Aabb2d::new(top_location.truncate(), top_half_size) }
        }
        --
        Sprite {
            image: "pipe.png",
            custom_size: { Some(Vec2 { x: PIPE_WIDTH, y: bottom_height}) }
        }
        Pipe
        Transform {
            translation: { bottom_location },
        }
        Collider {
            bounds: { Aabb2d::new(bottom_location.truncate(), bottom_half_size) }
        }
    }
}

fn spawn(time: Res<Time>, mut timer: ResMut<PipeSpawnTimer>, mut commands: Commands) {
    if timer.0.tick(time.delta()).is_finished() {
        let pipes = match rand::random_range(0..3) {
            0 => obstacle(MEDIUM_PIPE_HEIGHT, MEDIUM_PIPE_HEIGHT),
            1 => obstacle(LARGE_PIPE_HEIGHT, SMALL_PIPE_HEIGHT),
            2 => obstacle(SMALL_PIPE_HEIGHT, LARGE_PIPE_HEIGHT),
            _ => unsafe { unreachable_unchecked() },
        };
        commands.spawn_scene_list(pipes);
    }
}

fn move_pipes(
    time: Res<Time>,
    mut query: Query<(&mut Transform, Entity, &mut Collider), With<Pipe>>,
    score: Single<&Score, With<Text>>,
    mut commands: Commands,
) {
    for (mut pipe, entity, mut collider) in &mut query {
        if pipe.translation.x > WINDOW_WIDTH / 2.0 + PIPE_WIDTH / 2.0 {
            commands.entity(entity).despawn();
        } else {
            let speed_change = PIPE_SPEED * time.delta_secs() * (score.0 as f32 / 1000.0).ln_1p() + 100.0 * time.delta_secs();
            pipe.translation.x -= speed_change;
            collider.bounds.max.x -= speed_change;
            collider.bounds.min.x -= speed_change;
        }
    }
}

fn reset(
    _: On<CollisionEvent>,
    pipes: Query<Entity, With<Pipe>>,
    mut timer: ResMut<PipeSpawnTimer>,
    mut commands: Commands,
) {
    for pipe in pipes {
        commands.entity(pipe).despawn();
    }
    timer.0.reset();
}
