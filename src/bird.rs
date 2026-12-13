use crate::{
    collision::{Collider, CollisionEvent},
    setup::SetupComplete,
};
use bevy::prelude::*;
use std::time::Duration;

const BIRD_FALL_SPEED: f32 = 2.0;
const BIRD_JUMP_SPEED: f32 = 10.0;
const BIRD_SIZE: f32 = 40.0;

pub struct BirdPlugin;

impl Plugin for BirdPlugin {
    fn build(&self, app: &mut App) {
        app.insert_resource(FlapTimer(Timer::new(
            Duration::from_millis(500),
            TimerMode::Once,
        )))
        .add_systems(Startup, init)
        .add_systems(Update, (flap, gravity))
        .add_observer(reset);
    }
}

#[derive(Component, Clone, Default)]
pub struct Bird;

#[derive(Resource)]
struct FlapTimer(Timer);

fn init(
    mut commands: Commands
) {
    commands.spawn_scene(bsn! {
        #Player
       Sprite {
           image: "static-bird.png",
           custom_size: { Some(Vec2::splat(BIRD_SIZE)) }
       }
       Collider {
           bounds: { Aabb2d::new(Vec2::ZERO, Vec2::splat(BIRD_SIZE / 2.0)) }
       }
       Transform {
           translation: { Vec3 { x: 0.0, y: 0.0, z: 1.0 } }
       }
       Bird
    });
}

fn flap(
    time: Res<Time>,
    mut flap_timer: ResMut<FlapTimer>,
    key_press: Res<ButtonInput<KeyCode>>,
    mut query: Single<(&mut Transform, &mut Collider), With<Bird>>,
    setup_complete: Res<SetupComplete>,
) {
    if setup_complete.0 {
        if key_press.just_pressed(KeyCode::Space) {
            flap_timer.0.reset();
        } else if !flap_timer.0.tick(time.delta()).is_finished() {
            query.0.translation.y += flap_timer.0.remaining_secs() * BIRD_JUMP_SPEED;
            query.1.bounds.translate_by(Vec2 {
                x: 0.0,
                y: flap_timer.0.remaining_secs() * BIRD_JUMP_SPEED,
            });
        }
    }
}

fn gravity(
    mut bird: Single<(&mut Transform, &mut Collider), With<Bird>>,
    setup_complete: Res<SetupComplete>,
) {
    if setup_complete.0 {
        bird.0.translation.y -= BIRD_FALL_SPEED;
        bird.1.bounds.translate_by(Vec2 {
            x: 0.0,
            y: -BIRD_FALL_SPEED,
        });
    }
}

fn reset(
    _: On<CollisionEvent>,
    mut bird: Single<(&mut Transform, &mut Collider), With<Bird>>,
    mut flap_timer: ResMut<FlapTimer>,
) {
    bird.0.translation = Vec3::ZERO;
    bird.1.bounds = Aabb2d::new(Vec2::ZERO, Vec2::splat(BIRD_SIZE / 2.0));
    flap_timer.0.reset();
}
