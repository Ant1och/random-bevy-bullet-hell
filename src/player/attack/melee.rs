use std::time::Duration;

use crate::{
    colliders::SensorBundle,
    player::{
        state::{PlayerState, QueuePlayerState},
        LookingDirection, Player,
    },
};
use bevy::prelude::*;
// use bevy_aseprite_ultra::prelude::{AnimationRepeat, AseAnimation};
use avian2d::prelude::Collider;

#[derive(Event, Message)]
pub struct MeleeEvent {
    area: Rectangle,
    offset: Vec2,
    duration: Duration,
}

impl MeleeEvent {
    pub fn new(area: Rectangle, offset: Vec2, duration: Duration) -> Self {
        MeleeEvent {
            area,
            offset,
            duration,
        }
    }
}

#[derive(Component)]
struct Melee;

#[derive(Component)]
struct MeleeTimer(pub Timer);

fn spawn_attack(
    mut melee_events: MessageReader<MeleeEvent>,
    mut state_event: MessageWriter<QueuePlayerState>,
    mut cmd: Commands,
    player: Single<(Entity, &LookingDirection), With<Player>>,
) {
    let (player, LookingDirection(look_dir)) = player.into_inner();

    for MeleeEvent {
        area,
        offset,
        duration,
    } in melee_events.read()
    {
        let attack = cmd
            .spawn((
                Melee,
                MeleeTimer(Timer::new(*duration, TimerMode::Once)),
                SensorBundle {
                    collider: Collider::rectangle(area.half_size.x, area.half_size.y),
                    ..default()
                },
                Transform::from_xyz(offset.x * Into::<f32>::into(look_dir), offset.y, 10.),
            ))
            .id();

        cmd.entity(player).add_child(attack);
        state_event.write(QueuePlayerState(PlayerState::Attack));
    }
}

fn despawn_attack(
    mut cmd: Commands,
    mut attacks: Query<(Entity, &mut MeleeTimer), With<Melee>>,
    time: Res<Time>,
) {
    for (attack, mut timer) in &mut attacks {
        if timer.0.tick(time.delta()).is_finished() {
            cmd.entity(attack).despawn();
        }
    }
}

pub(super) struct MeleePlugin;

impl Plugin for MeleePlugin {
    fn build(&self, app: &mut App) {
        app.add_message::<MeleeEvent>()
            .add_systems(Update, (spawn_attack, despawn_attack));
    }
}
