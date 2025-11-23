use std::time::Duration;

use super::SpellCardList;
use crate::colliders::SensorBundle;
use crate::spell_card::circle_of_fifth::CirclesOfFifthBundle;
use crate::spell_card::SpellCard;
use bevy::prelude::*;
use bevy_aseprite_ultra::prelude::*;
use bevy_ecs_ldtk::prelude::*;

#[derive(Component, Default)]
pub struct Yuyuko;

#[derive(Bundle, Default, LdtkEntity)]
pub struct YuyukoBundle {
    pub entity: Yuyuko,
    pub sprite: Sprite,
    pub animation: AseAnimation,
    #[with(SpellCardList::from_field)]
    pub spell_card_list: SpellCardList,
    #[from_entity_instance]
    pub sensor_bundle: SensorBundle,
    #[worldly]
    pub worldly: Worldly,
    #[from_entity_instance]
    pub entity_instance: EntityInstance,
}

#[derive(Event, Message)]
struct SpawnCardEvent {
    parent: Entity,
    card: SpellCard,
}

impl SpawnCardEvent {
    pub fn new(parent: Entity, card: SpellCard) -> Self {
        SpawnCardEvent { parent, card }
    }
}

impl Yuyuko {
    fn fight(
        mut bosses: Query<(Entity, &mut SpellCardList), Added<Yuyuko>>,
        mut card_events: MessageWriter<SpawnCardEvent>,
    ) {
        for (yuyuko, mut card_list) in &mut bosses {
            let Some(card) = card_list.random() else {
                println!("No more spell cards!");
                return;
            };

            card_events.write(SpawnCardEvent::new(yuyuko, card));
            println!("Yuyuko added!");
        }
    }

    fn spawn_card(mut card_events: MessageMutator<SpawnCardEvent>, mut cmd: Commands) {
        for event in card_events.read() {
            use SpellCard::*;
            match event.card {
                CirclesOfFifth => cmd
                    .spawn(Yuyuko::circle_of_fifth())
                    .insert(ChildOf(event.parent)),
            };
        }
    }

    fn circle_of_fifth() -> CirclesOfFifthBundle {
        let frequency = Duration::from_secs_f64(1.2);
        let length = Duration::from_secs_f64(100.);

        CirclesOfFifthBundle::new(frequency, length)
    }

    fn animation(mut yuyuko: Query<&mut AseAnimation, With<Yuyuko>>, server: Res<AssetServer>) {
        for mut animation in &mut yuyuko {
            animation.aseprite = server.load("yuyuko.aseprite");
            animation.animation = Animation::tag("idle");
        }
    }
}

pub struct YuyukoPlugin;

impl Plugin for YuyukoPlugin {
    fn build(&self, app: &mut App) {
        app.register_ldtk_entity::<YuyukoBundle>("Yuyuko")
            .add_message::<SpawnCardEvent>()
            .add_systems(
                Update,
                (Yuyuko::fight, Yuyuko::spawn_card, Yuyuko::animation),
            );
    }
}
