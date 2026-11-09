//! The machine plate: every system this crate adds is in [`SocietySystems`], the settings resources are
//! reflected and saveable, and the public components are reflected as components.
//!
//! The app is the whole group (`SocietyPlugins`), with `SpeechBubblesPlugin` beside it so the dialogue
//! plugin's systems exist too.
//!
//! System names are the full path only with Bevy's `debug` feature, which the dev-dependency turns on;
//! the test asserts it found crate systems so a build without the feature cannot pass vacuously.

use std::any::TypeId;

use bevy::ecs::schedule::Schedules;
use bevy::prelude::*;
use bevy_society::{
    Autonomous, Away, AwaySince, BoundPlaces, Chronotype, Deceased, Destination, Doing, Dormant,
    Emotions, Home, Knowledge, Memberships, Memories, Mood, Needs, Opinions, Person, PersonId,
    PersonKey, Personality, Place, PlaceKey, PlaceTags, Signals, SocietyPlugins, SocietySettings,
    SocietySystems, Status, Stock, Ties,
};
#[cfg(feature = "steering")]
use bevy_society::{Obstacle, SocialMover, SocialVelocity};

const CRATE: &str = "bevy_society::";

#[cfg(feature = "dialogue")]
#[derive(Component)]
struct TestCamera;

fn app() -> App {
    let mut app = App::new();
    app.add_plugins((MinimalPlugins, AssetPlugin::default(), TransformPlugin))
        .init_asset::<Image>()
        .init_asset::<Mesh>()
        .init_asset::<StandardMaterial>()
        .init_resource::<ButtonInput<KeyCode>>()
        .init_resource::<ButtonInput<MouseButton>>();
    #[cfg(feature = "dialogue")]
    app.add_plugins(bevy_speech_bubbles::SpeechBubblesPlugin::<TestCamera>::default());
    app.add_plugins(SocietyPlugins);
    app.finish();
    app.cleanup();
    app.update();
    // A schedule that has not run (`FixedUpdate` has not accumulated a step after one `update`) has no
    // systems to read until it is built, so build every schedule first.
    let labels: Vec<_> = app
        .world()
        .resource::<Schedules>()
        .iter()
        .map(|(_, schedule)| schedule.label())
        .collect();
    for label in labels {
        app.world_mut().schedule_scope(label, |world, schedule| {
            if let Err(error) = schedule.initialize(world) {
                panic!("schedule {label:?} does not build: {error}");
            }
        });
    }
    app
}

#[test]
fn machine_plate_every_system_is_in_the_root_set() {
    let app = app();
    let sets = [
        SocietySystems::Clock,
        SocietySystems::Perceive,
        SocietySystems::Mind,
        SocietySystems::Decide,
        SocietySystems::Interact,
        SocietySystems::Propagate,
        SocietySystems::Relate,
        SocietySystems::Rules,
        SocietySystems::Setup,
        SocietySystems::Report,
        SocietySystems::Motion,
        SocietySystems::Apply,
        SocietySystems::Dialogue,
    ]
    .map(|set| set.intern());
    let schedules = app.world().resource::<Schedules>();
    let mut seen = 0;
    let mut stray = Vec::new();
    for (_label, schedule) in schedules.iter() {
        let Ok(systems) = schedule.systems() else {
            continue;
        };
        let members: Vec<_> = sets
            .iter()
            .filter_map(|set| schedule.graph().systems_in_set(*set).ok())
            .collect();
        for (key, system) in systems {
            let name = system.name().to_string();
            if !name.starts_with(CRATE) {
                continue;
            }
            seen += 1;
            if !members.iter().any(|m| m.contains(&key)) {
                stray.push(name);
            }
        }
    }
    assert!(
        seen > 0,
        "no system named `{CRATE}*` found; is Bevy's `debug` feature on?"
    );
    assert!(
        stray.is_empty(),
        "systems outside SocietySystems: {stray:?}"
    );
}

fn assert_settings(app: &App, name: &str, id: TypeId) {
    let registry = app.world().resource::<AppTypeRegistry>().read();
    assert!(
        registry.get_type_data::<ReflectResource>(id).is_some(),
        "{name} has no ReflectResource"
    );
    assert!(
        registry.get_type_data::<ReflectDefault>(id).is_some(),
        "{name} has no ReflectDefault"
    );
    #[cfg(feature = "serde")]
    {
        assert!(
            registry.get_type_data::<ReflectSerialize>(id).is_some(),
            "{name} has no ReflectSerialize"
        );
        assert!(
            registry.get_type_data::<ReflectDeserialize>(id).is_some(),
            "{name} has no ReflectDeserialize"
        );
    }
}

#[test]
fn machine_plate_settings_are_reflected_and_saveable() {
    let app = app();
    assert_settings(&app, "SocietySettings", TypeId::of::<SocietySettings>());
    #[cfg(feature = "fields")]
    assert_settings(
        &app,
        "SocialFieldSettings",
        TypeId::of::<bevy_society::SocialFieldSettings>(),
    );
}

#[test]
fn machine_plate_components_are_reflected() {
    let app = app();
    let registry = app.world().resource::<AppTypeRegistry>().read();
    for (name, id) in [
        ("Ties", TypeId::of::<Ties>()),
        ("Personality", TypeId::of::<Personality>()),
        ("Chronotype", TypeId::of::<Chronotype>()),
        ("Mood", TypeId::of::<Mood>()),
        ("Emotions", TypeId::of::<Emotions>()),
        ("Needs", TypeId::of::<Needs>()),
        ("Signals", TypeId::of::<Signals>()),
        ("Memories", TypeId::of::<Memories>()),
        ("Memberships", TypeId::of::<Memberships>()),
        ("Status", TypeId::of::<Status>()),
        ("PersonId", TypeId::of::<PersonId>()),
        ("PersonKey", TypeId::of::<PersonKey>()),
        ("PlaceKey", TypeId::of::<PlaceKey>()),
        ("Person", TypeId::of::<Person>()),
        ("Autonomous", TypeId::of::<Autonomous>()),
        ("Dormant", TypeId::of::<Dormant>()),
        ("Deceased", TypeId::of::<Deceased>()),
        ("Away", TypeId::of::<Away>()),
        ("AwaySince", TypeId::of::<AwaySince>()),
        ("Home", TypeId::of::<Home>()),
        ("BoundPlaces", TypeId::of::<BoundPlaces>()),
        ("Place", TypeId::of::<Place>()),
        ("PlaceTags", TypeId::of::<PlaceTags>()),
        ("Doing", TypeId::of::<Doing>()),
        ("Destination", TypeId::of::<Destination>()),
        ("Stock", TypeId::of::<Stock>()),
        ("Opinions", TypeId::of::<Opinions>()),
        ("Knowledge", TypeId::of::<Knowledge>()),
        #[cfg(feature = "steering")]
        ("Obstacle", TypeId::of::<Obstacle>()),
        #[cfg(feature = "steering")]
        ("SocialMover", TypeId::of::<SocialMover>()),
        #[cfg(feature = "steering")]
        ("SocialVelocity", TypeId::of::<SocialVelocity>()),
    ] {
        assert!(
            registry.get_type_data::<ReflectComponent>(id).is_some(),
            "{name} has no ReflectComponent"
        );
    }
}
