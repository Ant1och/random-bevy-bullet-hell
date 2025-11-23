use super::controls_enabled;
use crate::{
    ground_detection::GroundDetection,
    input::Action,
    physics::looking_direction::LookDir,
    player::{physics_disabled, physics_enabled, DashTimer, LookingDirection, Player},
    shared::{move_toward_f32, move_toward_vec2},
};
use avian2d::prelude::LinearVelocity;
use bevy::prelude::*;
use leafwing_input_manager::prelude::ActionState;

use crate::player::config::physics::*;

use super::stats::PlayerStats;

#[derive(Event, Default, Message)]
pub struct Dash;

fn apply_dash(looking_direction: &LookDir, direction: &Vec2) -> Vec2 {
    let dash_direction = match direction {
        &Vec2::ZERO => looking_direction.into(),
        _ => direction.normalize_or_zero(),
    };
    dash_direction * PLAYER_DASH_STRENGTH
}

fn dash(
    player: Single<
        (
            &ActionState<Action>,
            &LookingDirection,
            &PlayerStats,
            &mut LinearVelocity,
        ),
        With<Player>,
    >,
    mut event_writer: MessageWriter<Dash>,
    mut dash_timer: ResMut<DashTimer>,
) {
    let (input, looking_direction, PlayerStats { stamina, .. }, mut velocity) = player.into_inner();

    let direction = input.axis_pair(&Action::Direction);

    if *stamina > 0 && input.just_pressed(&Action::Dash) {
        velocity.0 = apply_dash(&looking_direction.0, &direction);
        dash_timer.0.reset();
        event_writer.write(Dash);
    }
}

fn gravity(
    mut player: Single<&mut LinearVelocity, With<Player>>,
    time: Res<Time>,
    mut dash_timer: ResMut<DashTimer>,
) {
    let delta = time.delta_secs_f64();
    let velocity = &mut player.0;

    if dash_timer.0.tick(time.delta()).is_finished() {
        velocity.y -= (PLAYER_GRAVITY * delta) as f32;
    }
}

fn decelleration(mut player: Single<&mut LinearVelocity, With<Player>>, time: Res<Time>) {
    let delta = time.delta().as_secs_f64();
    let velocity = &mut player.0;
    let decelleration_x = PLAYER_DECELLERATION * (velocity.x.abs().sqrt() + 1.) as f64 * delta;
    let decelleration_y = PLAYER_DECELLERATION * (velocity.y.abs().sqrt() + 1.) as f64 * delta;
    let decelleration_y_down = PLAYER_DECELLERATION / PLAYER_GRAVITY * delta;

    velocity.y = match velocity.y > 0. {
        true => move_toward_f32(velocity.y, 0., decelleration_y),
        false => move_toward_f32(velocity.y, 0., decelleration_y_down),
    };

    velocity.x = move_toward_f32(velocity.x, 0., decelleration_x);
}

fn jump(
    player: Single<(&ActionState<Action>, &mut LinearVelocity, &GroundDetection), With<Player>>,
) {
    let (input, mut velocity, GroundDetection { grounded, .. }) = player.into_inner();
    if input.pressed(&Action::Jump) && *grounded {
        velocity.0.y = PLAYER_JUMP_STRENGTH;
    }
}

fn horizontal_movement(
    player: Single<(&ActionState<Action>, &mut LinearVelocity), With<Player>>,
    time: Res<Time>,
) {
    let (input, mut velocity) = player.into_inner();
    let velocity = &mut velocity.0;
    let direction = input.axis_pair(&Action::Direction);

    let delta = time.delta().as_secs_f64();
    let new_vel_x = direction.x * PLAYER_SPEED;
    let acceleration = PLAYER_ACELLERATION * delta;

    if direction.x != 0. && new_vel_x.abs() > velocity.x.abs() {
        velocity.x = move_toward_f32(velocity.x, new_vel_x, acceleration);
    }
}

fn looking_direction(player: Single<(&ActionState<Action>, &mut LookingDirection), With<Player>>) {
    let (input, mut looking_direction) = player.into_inner();
    let direction = input.axis_pair(&Action::Direction);

    if direction.x != 0. {
        looking_direction.0 = LookDir::from(direction.x);
    }
}

fn stop(player: Single<&mut LinearVelocity, With<Player>>) {
    let mut velocity = player.into_inner();
    velocity.0 = move_toward_vec2(velocity.0, Vec2::ZERO, PLAYER_DECELLERATION / 5.);
}

pub struct PlayerPhysicsPlugin;

impl Plugin for PlayerPhysicsPlugin {
    fn build(&self, app: &mut App) {
        app.add_message::<Dash>()
            .insert_resource(DashTimer(Timer::from_seconds(
                PLAYER_DASH_BUFFER,
                TimerMode::Once,
            )))
            .add_systems(
                Update,
                (
                    jump.run_if(controls_enabled),
                    (
                        dash.run_if(controls_enabled),
                        gravity.run_if(physics_enabled),
                    )
                        .chain(),
                    horizontal_movement.run_if(controls_enabled),
                    looking_direction.run_if(controls_enabled),
                    decelleration.run_if(physics_enabled),
                    stop.run_if(physics_disabled),
                ),
            );
    }
}

#[cfg(test)]
#[test]
fn dash_direction() {
    const PRECCISION: f32 = 1000000.;
    const DIRECTIONS: &[Vec2] = &[
        Vec2::new(1., 1.),
        Vec2::new(-1., -1.),
        Vec2::new(0., 1.),
        Vec2::new(0., -1.),
        Vec2::new(1., 0.),
        Vec2::new(-1., 0.),
        Vec2::new(-1., 1.),
        Vec2::new(1., -1.),
    ];

    let dir = Vec2::new(0., 0.);
    assert_eq!(
        apply_dash(&LookDir::Left, &dir).normalize_or_zero(),
        Vec2::NEG_X
    );
    assert_eq!(
        apply_dash(&LookDir::Right, &dir).normalize_or_zero(),
        Vec2::X
    );

    for dir in DIRECTIONS {
        assert_eq!(
            (apply_dash(&LookDir::Right, dir).normalize_or_zero() * PRECCISION).round(),
            (dir.normalize_or_zero() * PRECCISION).round()
        );
        assert_eq!(
            (apply_dash(&LookDir::Left, dir).normalize_or_zero() * PRECCISION).round(),
            (dir.normalize_or_zero() * PRECCISION).round()
        );
    }
}
