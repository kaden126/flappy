use bevy::{prelude::*};

use crate::setup::WINDOW_HEIGHT;

pub struct CollisionPlugin;

impl Plugin for CollisionPlugin {
    fn build(&self, app: &mut App) {
        app
            .add_systems(Update, check_for_collision);
    }
}

#[derive(Component, Clone)]
pub struct Collider {
    pub bounds: Aabb2d,
}

impl Default for Collider {
    fn default() -> Self {
        Self {
            bounds: Aabb2d {
                min: Vec2::ZERO,
                max: Vec2::ZERO,
            },
        }
    }
}

#[derive(Event)]
pub struct CollisionEvent;

fn check_for_collision(
    pipes: Query<&Collider, With<crate::pipe::Pipe>>,
    bird: Single<(&Transform, &Collider), With<crate::bird::Bird>>,
    mut commands: Commands
) {
    //info!("{:?}", bird.0);
    if bird.0.translation.y < -WINDOW_HEIGHT / 2.0 || bird.0.translation.y > WINDOW_HEIGHT / 2.0 {
        commands.trigger(CollisionEvent);
    }
    for pipe in &pipes {
        if pipe.bounds.intersects(&bird.1.bounds) {
            commands.trigger(CollisionEvent);
        }
    }
}