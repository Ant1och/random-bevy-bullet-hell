#![warn(clippy::all)]

use avian2d::{
    dynamics::solver::SolverConfig,
    prelude::{JointPlugin, PhysicsInterpolationPlugin},
};
use bevy::{prelude::*, window::PresentMode};
use bevy_aseprite_ultra::AsepriteUltraPlugin;
use bevy_ecs_ldtk::prelude::*;
use bevy_inspector_egui::{bevy_egui::EguiPlugin, quick::WorldInspectorPlugin};
use bevy_mod_aseprite::AsepritePlugin;

mod bullet;
mod bullet_pattern;
mod camera;
mod colliders;
mod config;
mod enemy;
mod ground_detection;
mod gui;
mod input;
mod main_menu;
mod physics;
mod player;
mod shared;
mod spell_card;
mod state;
mod walls;
mod world;

fn main() {
    App::new()
        .add_plugins(
            DefaultPlugins
                // Pixel art fix
                .set(ImagePlugin::default_nearest())
                .set(WindowPlugin {
                    primary_window: Some(Window {
                        present_mode: PresentMode::AutoVsync,
                        ..default()
                    }),
                    ..default()
                }),
        )
        .add_plugins(AsepriteUltraPlugin)
        .add_plugins(AsepritePlugin)
        .insert_resource(SolverConfig {
            contact_damping_ratio: 10.0,
            contact_frequency_factor: 1.5,
            max_overlap_solve_speed: 1.,
            warm_start_coefficient: 1.0,
            restitution_threshold: 1.,
            restitution_iterations: 1,
        })
        .add_plugins((
            LdtkPlugin,
            avian2d::PhysicsPlugins::default()
                .with_length_unit(32.)
                .set(PhysicsInterpolationPlugin::interpolate_all())
                .build()
                .disable::<JointPlugin>(),
            avian2d::debug_render::PhysicsDebugPlugin,
        ))
        .insert_resource(LevelSelection::iid("a315ac10-66b0-11ec-9cd7-99f223ad6ade"))
        .insert_resource(LdtkSettings {
            level_spawn_behavior: LevelSpawnBehavior::UseWorldTranslation {
                load_level_neighbors: true,
            },
            set_clear_color: SetClearColor::FromLevelBackground,
            ..Default::default()
        })
        .add_plugins(main_menu::MainMenuPlugin)
        .add_plugins(state::StatePlugin)
        .add_plugins(world::WorldPlugin)
        .add_plugins(walls::WallPlugin)
        .add_plugins(ground_detection::GroundDetectionPlugin)
        .add_plugins(player::PlayerPlugin)
        .add_plugins(physics::PhysicsPlugin)
        .add_plugins(bullet::BulletPlugin)
        .add_plugins(bullet_pattern::PatternPlugin)
        .add_plugins(spell_card::SpellCardPlugin)
        .add_plugins(enemy::EnemyPlugin)
        .add_plugins(camera::CameraPlugin)
        .add_plugins(EguiPlugin::default())
        .add_plugins(WorldInspectorPlugin::new())
        .add_plugins(input::CustomInputPlugin)
        .add_plugins(gui::GuiPlugin)
        .add_plugins(bevy::diagnostic::FrameTimeDiagnosticsPlugin::default())
        .add_plugins(bevy::diagnostic::LogDiagnosticsPlugin::default())
        .run();
}
