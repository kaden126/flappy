use bevy::{audio::PlaybackMode, input::common_conditions::input_just_pressed, prelude::*};

use crate::collision::CollisionEvent;

pub const WINDOW_HEIGHT: f32 = 512.0;
pub const WINDOW_WIDTH: f32 = 1024.0;

pub struct SoundAndBgPlugin;

impl Plugin for SoundAndBgPlugin {
    fn build(&self, app: &mut App) {
        app.add_systems(Startup, setup)
            .add_observer(died_sound)
            .insert_resource(SetupComplete(false))
            .add_systems(Update, start.run_if(input_just_pressed(KeyCode::Space)));
    }
}

#[derive(Resource)]
pub struct SetupComplete(pub bool);

fn start(mut completion: ResMut<SetupComplete>) {
    completion.0 = true;
}

fn setup(mut commands: Commands, mut window: Single<&mut Window>) {
    window.resolution.set(WINDOW_WIDTH, WINDOW_HEIGHT);
    window.resizable = false;
    
    commands.spawn_scene_list(bsn_list! {
        #Camera
        Camera2d
        --
        #BackgroundMusic
        AudioPlayer("sounds/Flappy.ogg")
        PlaybackSettings {
            mode: PlaybackMode::Loop
        }
        --
        #Background
        Sprite {
            image: "bg.png",
            custom_size: { Some(Vec2 {x: window.width(), y: window.height() }) }
        }
    });
}

fn died_sound(_: On<CollisionEvent>, mut commands: Commands) {
    commands.spawn_scene(bsn! {
        #DeathSound
        AudioPlayer("sounds/udied2.ogg")
        PlaybackSettings {
            mode: PlaybackMode::Despawn
        }
    });
}