use std::{io::Write, time::Duration};

use bevy::prelude::*;

use crate::collision::CollisionEvent;

pub struct ScorePlugin;

impl Plugin for ScorePlugin {
    fn build(&self, app: &mut App) {
        app.insert_resource(ScoreTimer(Timer::new(
            Duration::from_millis(10),
            TimerMode::Repeating,
        )))
        .add_systems(Startup, init)
        .add_systems(Update, update_score)
        .add_observer(reset);
    }
}

#[derive(Component, Clone, Default)]
pub struct Score(pub u64);

#[derive(Component, Clone, Default)]
struct HighScore(u64);

#[derive(Resource)]
struct ScoreTimer(Timer);

fn init(mut commands: Commands) {
    let high_score = HighScore::new();
    commands.spawn_scene(bsn! {
        #ScoreUi
        Node {
            flex_direction: FlexDirection::Column,
            padding: { UiRect::all(Val::Px(10.0)) }
        }
        Children [
            #ScoreDisplay
            Text("Score: 0")
            Score
            --
            #HighScoreDisplay
            Text({ format!("High Score: {}", high_score.0) })
            HighScore({high_score.0})
        ]
    });
}

fn update_score(
    time: Res<Time>,
    mut timer: ResMut<ScoreTimer>,
    mut display: Single<(&mut Text, &mut Score), Without<HighScore>>,
    mut high_display: Single<(&mut Text, &mut HighScore), Without<Score>>,
) {
    if timer.0.tick(time.delta()).is_finished() {
        display.1.0 += 1;
        display.0.0 = format!("Score: {}", display.1.0);
        if high_display.1.0 < display.1.0 {
            high_display.1.0 = display.1.0;
            high_display.0.0 = format!("High Score: {}", display.1.0);
        }
    }
}

fn reset(
    _: On<CollisionEvent>,
    mut timer: ResMut<ScoreTimer>,
    mut display: Single<(&mut Text, &mut Score)>,
) {
    timer.0.reset();

    display.0.0 = "Score: 0".into();
    display.1.0 = 0;
}

impl HighScore {
    fn new() -> Self {
        info!("Loading high score");
        match std::fs::read_to_string("high-score.txt") {
            Ok(file) => match file.trim().parse() {
                Ok(score) => Self(score),
                Err(e) => {
                    warn!("Not loading high score: {e}");
                    Default::default()
                }
            }
            Err(e) => {
                warn!("Not loading high score: {e}");
                Default::default()
            }
        }
    }
}

impl Drop for HighScore {
    fn drop(&mut self) {
        match std::fs::File::create("high-score.txt") {
            Ok(mut file) => {
                let _ = write!(file, "{}", self.0);
            },
            Err(_) => return
        };
    }
}