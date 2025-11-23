use bevy::prelude::*;
use bevy_ecs_ldtk::prelude::*;

// use bevy_rapier2d::dynamics::GravityScale;
use avian2d::prelude::*;

use crate::player::config::collision::*;

#[derive(Default, Bundle, LdtkIntCell)]
pub struct ColliderBundle {
    pub collider: Collider,
    pub restitution: Restitution,
    pub rigid_body: RigidBody,
    pub linear_velocity: LinearVelocity,
    pub angular_velocity: AngularVelocity,
    pub rotation_constraints: LockedAxes,
    pub gravity_scale: GravityScale,
    pub friction: Friction,
    pub density: ColliderDensity,
    pub collision_events: CollisionEventsEnabled,
    pub linear_damping: LinearDamping,
    pub angular_damping: AngularDamping,
}

#[derive(Default, Bundle, LdtkIntCell)]
pub struct SensorBundle {
    pub collider: Collider,
    // pub rigid_body: RigidBody,
    // pub linear_velocity: LinearVelocity,
    // pub angular_velocity: AngularVelocity,
    pub rotation_constraints: LockedAxes,
    pub gravity_scale: GravityScale,
    pub sensor: Sensor,
}

impl From<&EntityInstance> for SensorBundle {
    fn from(entity_instance: &EntityInstance) -> SensorBundle {
        let rotation_constraints = LockedAxes::ROTATION_LOCKED;
        match (
            entity_instance.identifier.as_ref(),
            entity_instance.width as f32,
            entity_instance.height as f32,
        ) {
            ("Bullet", width, height) => SensorBundle {
                collider: Collider::rectangle(width, height),
                // rigid_body: RigidBody::Kinematic,
                rotation_constraints,
                gravity_scale: GravityScale(0.),
                ..Default::default()
            },
            _ => SensorBundle::default(),
        }
    }
}

impl From<&EntityInstance> for ColliderBundle {
    fn from(entity_instance: &EntityInstance) -> ColliderBundle {
        let rotation_constraints = LockedAxes::ROTATION_LOCKED;
        // let mut player_shape = Vec::new();
        // player_shape.push((
        //     Vec2::new(
        //         PLAYER_WIDTH / 2. * PLAYER_OFFSET_X.signum(),
        //         PLAYER_HEIGHT / 2. * PLAYER_OFFSET_Y.signum(),
        //     ),
        //     1.,
        //     Collider::cuboid(
        //         PLAYER_WIDTH / 2. - PLAYER_OFFSET_X.abs(),
        //         PLAYER_HEIGHT / 2. - PLAYER_OFFSET_Y.abs(),
        //     ),
        // ));
        match entity_instance.identifier.as_ref() {
            "Player" => ColliderBundle {
                collider: Collider::rectangle(PLAYER_WIDTH, PLAYER_HEIGHT),
                // collider: Collider::compound(player_shape),
                rigid_body: RigidBody::Dynamic,
                restitution: Restitution::ZERO,
                friction: Friction::ZERO,
                gravity_scale: GravityScale(0.),
                rotation_constraints,
                density: ColliderDensity(10.),
                linear_damping: LinearDamping(0.),
                angular_damping: AngularDamping(0.),
                ..Default::default()
            },
            _ => ColliderBundle::default(),
        }
    }
}
