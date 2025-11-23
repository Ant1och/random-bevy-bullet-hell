use crate::physics::movement::MovementType;
use crate::physics::{Acceleration, DespawnIfOutOfBounds};
use crate::player::stats::ChangeHealth;
use crate::{colliders::SensorBundle, player::Player};
use bevy::prelude::*;
use bevy_aseprite_ultra::prelude::*;
use bevy_ecs_ldtk::prelude::*;

pub mod config;

mod animation;
use animation::BulletAnimationPlugin;
use avian2d::prelude::{CollisionStart, LinearVelocity};

#[derive(PartialEq, Debug, Default, Component)]
pub struct Bullet;

#[derive(PartialEq, Debug, Default, Component)]
pub struct BulletParams {
    acceleration_scale: f64,
}

#[derive(Default, Bundle, LdtkEntity)]
pub struct BulletBundle {
    pub entity: Bullet,
    pub name: Name,
    pub sprite: Sprite,
    pub animation: AseAnimation,
    #[from_entity_instance]
    pub sensor_bundle: SensorBundle,
    pub linear_velocity: LinearVelocity,
    pub acceleration: Acceleration,
    pub params: BulletParams,
    pub movement: MovementType,
    pub transform: Transform,
    #[from_entity_instance]
    pub entity_instance: EntityInstance,
    pub auto_despawn: DespawnIfOutOfBounds,
}

fn bullet_player_collision(
    mut collision_events: MessageReader<CollisionStart>,
    player_query: Query<Entity, With<Player>>,
    bullet_query: Query<Entity, With<Bullet>>,
    mut health_event: MessageWriter<ChangeHealth>,
) -> Result {
    for collision_event in collision_events.read() {
        let e1 = collision_event
            .body1
            .expect("Colliding bodies should be valid entities.");
        let e2 = collision_event
            .body2
            .expect("Colliding bodies should be valid entities.");
        if (player_query.contains(e1) || player_query.contains(e2))
            && (bullet_query.contains(e2) || bullet_query.contains(e1))
        {
            health_event.write(ChangeHealth(-1));
        }
    }
    Ok(())
}

pub struct BulletPlugin;

impl Plugin for BulletPlugin {
    fn build(&self, app: &mut App) {
        app.register_ldtk_entity::<BulletBundle>("Bullet")
            .add_systems(Update, bullet_player_collision)
            .add_plugins(BulletAnimationPlugin);
    }
}
