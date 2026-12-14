//! Windowless runtime playthrough harness.
//!
//! The unit tests exercise subsystem functions in isolation; nothing before
//! this round proved the *assembled* game runs. This module boots the real
//! plugin stack without a window (MinimalPlugins: no winit, no wgpu, no
//! render world) on a deterministic fixed 1/60 s frame clock, and flies a
//! nominal Apollo 11 mission through the actual Bevy schedules at 100x warp.
//!
//! Boundary: `ui::UiPlugin` and `ui::menu::MenuPlugin` are excluded because
//! they draw through egui contexts that only exist with a primary window,
//! and `lib::run()`'s camera/cursor systems are likewise window-bound.
//! AgcPlugin's own egui DSKY overlay is gated on CameraMode::Interior and
//! returns before touching a context, so the AGC stack runs unmodified.
//! Everything else in `run()` is included here.

use std::time::Duration;

use bevy::prelude::*;
use bevy::asset::AssetPlugin;
use bevy::hierarchy::HierarchyPlugin;
use bevy::input::ButtonState;
use bevy::input::InputPlugin;
use bevy::input::keyboard::{Key, KeyboardInput};
use bevy::state::app::StatesPlugin;
use bevy::time::TimeUpdateStrategy;
use bevy::transform::TransformPlugin;

use crate::agc::{AgcPlugin, AgcState};
use crate::game_state::{AppState, GameStatePlugin};
use crate::mission::{MissionActionEvent, MissionState};
use crate::spacecraft::{LaunchController, LaunchStage, LaunchState, Spacecraft, VesselType};
use crate::systems::{saturn_v::SaturnVSystems, SystemStatus};
use crate::virtual_agc::{DskyKey, BLANK};
use crate::{CameraMode, TimeScale};

/// Records every MissionActionEvent in fire order (the collector pattern
/// from the round-3 timeline unit tests; Bevy 0.14 has no World::read_message).
#[derive(Resource, Default)]
struct FiredActions(Vec<String>);

fn collect_actions(mut events: EventReader<MissionActionEvent>, mut fired: ResMut<FiredActions>) {
    for event in events.read() {
        fired.0.push(event.action.clone());
    }
}

/// The game's full plugin stack minus the window-bound presentation layer
/// (see module docs), on a deterministic fixed 1/60 s frame clock.
fn playthrough_app() -> App {
    let mut app = App::new();
    app.add_plugins(MinimalPlugins)
        .add_plugins(AssetPlugin::default())
        // EguiPlugin (pulled in by AgcPlugin) loads its shader through
        // load_internal_asset!, which needs Assets<Shader>; with no render
        // world nothing else registers that asset type.
        .init_asset::<bevy::render::render_resource::Shader>()
        .init_asset::<bevy::render::texture::Image>()
        .init_asset::<bevy::render::mesh::Mesh>()
        .init_asset::<bevy::pbr::StandardMaterial>()
        .add_plugins(TransformPlugin)
        .add_plugins(HierarchyPlugin)
        .add_plugins(InputPlugin)
        .add_plugins(StatesPlugin)
        // bevy_egui's input/output systems read window events that
        // WindowPlugin registers; with no window they must be added by hand.
        .add_event::<bevy::window::CursorMoved>()
        .add_event::<bevy::window::RequestRedraw>()
        .add_event::<bevy::input::touch::TouchInput>()
        // No render world to ping TimeSender, so pin the frame delta: every
        // app.update() advances Time by exactly 1/60 s, wall-clock independent.
        .insert_resource(TimeUpdateStrategy::ManualDuration(Duration::from_secs_f64(1.0 / 60.0)))
        .init_resource::<CameraMode>()
        .init_resource::<TimeScale>()
        .add_plugins(GameStatePlugin)
        .add_plugins(crate::sky::SkyPlugin)
        .add_plugins(crate::world::WorldPlugin)
        .add_plugins(crate::weather::WeatherPlugin)
        .add_plugins(crate::spacecraft::SpacecraftPlugin)
        .add_plugins(AgcPlugin)
        .add_plugins(crate::mission::MissionPlugin)
        .add_plugins(crate::physics::PhysicsPlugin)
        .add_plugins(crate::communications::CommunicationsPlugin)
        .add_plugins(crate::systems::SystemsPlugin)
        .add_plugins(crate::planning::PlanningPlugin)
        .add_plugins(crate::faults::FaultsPlugin)
        .add_plugins(crate::panels::PanelsPlugin)
        .add_plugins(crate::panel_wiring::PanelWiringPlugin)
        .add_plugins(crate::intro::IntroPlugin)
        .add_plugins(crate::crew::CrewPlugin)
        .add_plugins(crate::npc::NpcPlugin)
        .add_plugins(crate::lvdc::LvdcPlugin)
        .add_plugins(crate::gn2::Gn2Plugin)
        .add_plugins(crate::solar_system::SolarSystemPlugin)
        .add_plugins(crate::staging_animation::StagingAnimationPlugin)
        .add_plugins(crate::damage::DamagePlugin)
        .add_plugins(crate::effects::EngineEffectsPlugin)
        .add_plugins(crate::cm_equipment::CmEquipmentPlugin)
        .add_systems(
            Update,
            crate::cooling::update_cooling_systems.run_if(in_state(AppState::InGame)),
        )
        .init_resource::<FiredActions>()
        .add_systems(Update, collect_actions);
    app
}

/// Boot the stack and walk the real Loading -> InGame transition (which runs
/// spawn_game_world); returns the app once the game world exists.
fn boot_to_ingame() -> App {
    let mut app = playthrough_app();
    // First frame runs Startup: Comanche055 init, mesh caches, subsystem setup.
    app.update();
    app.world_mut()
        .resource_mut::<NextState<AppState>>()
        .set(AppState::Loading);
    let mut frames = 1;
    while *app.world().resource::<State<AppState>>().get() != AppState::InGame {
        app.update();
        frames += 1;
        assert!(frames < 300, "Loading -> InGame transition never completed");
    }
    app
}

/// Feed a key through the real Events<KeyboardInput> path (the same channel
/// winit uses); InputPlugin's keyboard_input_system turns it into ButtonInput.
fn send_key(app: &mut App, key_code: KeyCode, state: ButtonState) {
    app.world_mut()
        .resource_mut::<Events<KeyboardInput>>()
        .send(KeyboardInput {
            key_code,
            // logical_key is only consumed by the (excluded) egui input
            // layer; the game reads key_code through ButtonInput.
            logical_key: Key::Character(" ".into()),
            state,
            window: Entity::PLACEHOLDER,
        });
}

/// First entity with component T, or a hard failure naming the component.
fn first<'a, T: Component>(app: &'a mut App, what: &str) -> &'a T {
    // QueryState does not retain the world borrow, so iter() can re-borrow.
    app.world_mut()
        .query::<&T>()
        .iter(app.world())
        .next()
        .unwrap_or_else(|| panic!("no entity with {what}"))
}

/// Append the current (state, stage) to the trajectory unless unchanged.
fn sample_trajectory(app: &mut App, trajectory: &mut Vec<(LaunchState, LaunchStage)>) {
    let controller = first::<LaunchController>(app, "LaunchController");
    let entry = (controller.state, controller.stage);
    if trajectory.last() != Some(&entry) {
        trajectory.push(entry);
    }
}

#[test]
fn nominal_apollo11_playthrough_from_pad_to_orbit() {
    let mut app = boot_to_ingame();

    // --- the boot path actually spawned the game world ---
    let controller = first::<LaunchController>(&mut app, "LaunchController");
    assert_eq!(controller.state, LaunchState::OnPad);
    assert_eq!(controller.stage, LaunchStage::FullStack);
    assert_eq!(controller.mission_time, 0.0);

    let ship = first::<Spacecraft>(&mut app, "Spacecraft");
    assert_eq!(ship.vessel_type, VesselType::SaturnV);

    let crew_count = app
        .world_mut()
        .query::<&crate::crew::CrewMember>()
        .iter(app.world())
        .count();
    assert_eq!(crew_count, 3, "spawn_game_world must spawn the Apollo 11 crew");

    let saturn = first::<SaturnVSystems>(&mut app, "SaturnVSystems");
    assert_eq!(saturn.s_ic.status, SystemStatus::Nominal);

    let agc = app.world().resource::<AgcState>();
    assert!(
        agc.virtual_agc.is_some(),
        "AGC bridge must init (assets/agc/Comanche055.bin ships in the repo)"
    );

    let mission = app.world().resource::<MissionState>();
    assert!(mission.is_running);
    assert_eq!(mission.mission_id, "apollo11");

    // --- launch: a real KeyboardInput event down the winit-equivalent path ---
    let mut trajectory = vec![(LaunchState::OnPad, LaunchStage::FullStack)];
    send_key(&mut app, KeyCode::Space, ButtonState::Pressed);
    app.update();
    assert_eq!(
        first::<LaunchController>(&mut app, "LaunchController").state,
        LaunchState::Countdown,
        "Space on the pad must start the swing-arm countdown"
    );
    sample_trajectory(&mut app, &mut trajectory);
    send_key(&mut app, KeyCode::Space, ButtonState::Released);
    app.update();
    sample_trajectory(&mut app, &mut trajectory);

    // --- fly the nominal profile at 100x warp ---
    app.world_mut().resource_mut::<TimeScale>().multiplier = 100.0;
    let mut reached_orbit = false;
    for frame in 0..1500 {
        app.update();

        // Pump DSKY keys through the real buffer -> queue_key -> ChannelInput
        // path every ~50 frames so the interrupt machinery is exercised too.
        if frame % 50 == 25 {
            app.world_mut().resource_mut::<AgcState>().key_buffer.extend([
                DskyKey::Enter,
                DskyKey::Zero,
                DskyKey::Proceed,
            ]);
        }

        sample_trajectory(&mut app, &mut trajectory);
        let state = first::<LaunchController>(&mut app, "LaunchController").state;
        if state == LaunchState::OrbitInsertion {
            reached_orbit = true;
            break;
        }
    }
    assert!(
        reached_orbit,
        "nominal flight must reach orbit insertion; trajectory: {trajectory:?}"
    );

    // --- launch state machine: the pad-to-orbit anchors, in order. Ignition
    // is not asserted present: the swing-arm animation and the physics step
    // share an Update frame, and if the arm system runs first, Ignition and
    // Liftoff land in the same frame and only the latter is observable.
    let mut states: Vec<LaunchState> = Vec::new();
    let mut stages: Vec<LaunchStage> = Vec::new();
    for &(state, stage) in trajectory.iter() {
        if !states.contains(&state) {
            states.push(state);
        }
        if !stages.contains(&stage) {
            stages.push(stage);
        }
    }
    let expected_states = [
        LaunchState::OnPad,
        LaunchState::Countdown,
        LaunchState::Liftoff,
        LaunchState::OrbitInsertion,
    ];
    let mut cursor = 0;
    for state in &states {
        if cursor < expected_states.len() && *state == expected_states[cursor] {
            cursor += 1;
        }
    }
    assert_eq!(
        cursor,
        expected_states.len(),
        "launch states must appear in order, got {states:?}"
    );
    // Stage names are set only by the physics step, one threshold per frame,
    // so the full sequence is observable.
    assert_eq!(
        stages,
        vec![
            LaunchStage::FullStack,
            LaunchStage::SIC_Burn,
            LaunchStage::SII_Burn,
            LaunchStage::SIVB_Burn1,
            LaunchStage::Coast,
        ],
        "staging sequence must follow the Saturn V profile"
    );

    // --- timeline: every promised MET mark fires exactly once, in order ---
    assert_eq!(
        app.world().resource::<FiredActions>().0,
        vec![
            "stage1-sep",
            "stage2-ignite",
            "stage2-sep",
            "stage3-ignite",
            "orbit-insertion"
        ],
        "MissionTimeline must fire the promised marks exactly once, in MET order"
    );

    // --- action side effects landed on the systems entity ---
    let saturn = first::<SaturnVSystems>(&mut app, "SaturnVSystems");
    assert_eq!(saturn.s_ic.status, SystemStatus::Off, "stage1-sep shuts down S-IC");
    assert_eq!(saturn.s_ii.status, SystemStatus::Off, "stage2-sep shuts down S-II");
    assert_eq!(
        saturn.s_ivb.status,
        SystemStatus::Nominal,
        "stage3-ignite leaves S-IVB running"
    );

    let mission = app.world().resource::<MissionState>();
    assert!(
        mission.mission_time >= 680.0,
        "mission clock must reach the orbit-insertion MET"
    );
    let messages: Vec<&str> = mission
        .log
        .iter()
        .map(|entry| entry.message.as_str())
        .collect();
    for expected in [
        "S-IC separation confirmed",
        "S-II separation confirmed",
        "S-IVB ignition for orbit insertion",
        "Orbit insertion confirmed - 185x185 km",
    ] {
        assert!(
            messages.contains(&expected),
            "missing mission log entry: {expected}"
        );
    }

    // --- AGC bridge: pumped millions of cycles + keypresses, stayed sane ---
    let agc = app.world().resource::<AgcState>();
    assert!(agc.key_buffer.is_empty(), "step_agc must drain injected DSKY keys");
    let snapshot = agc.virtual_agc.as_ref().unwrap().dsky_snapshot();
    let digits = snapshot
        .prog
        .iter()
        .chain(snapshot.verb.iter())
        .chain(snapshot.noun.iter())
        .chain(snapshot.r1.iter())
        .chain(snapshot.r2.iter())
        .chain(snapshot.r3.iter());
    for digit in digits {
        assert!(
            *digit <= 9 || *digit == BLANK,
            "DSKY channel output out of range after a real ROM run: {digit}"
        );
    }

    // --- nominal flight stays alive: no accidental game over, physics ran ---
    assert_eq!(
        *app.world().resource::<State<AppState>>().get(),
        AppState::InGame,
        "nominal flight must not trigger game over"
    );
    let ship = first::<Spacecraft>(&mut app, "Spacecraft");
    assert!(
        ship.velocity.length() > 0.05,
        "guidance must have built up velocity"
    );
    assert!(ship.altitude > 0.0, "the stack must have left the pad");
}
#[test]
fn apollo13_o2_explosion_fires_once_under_full_stack() {
    let mut app = boot_to_ingame();

    // Move the mission state to the crisis point the README promises:
    // MET 55:00:00, standing on the "Houston, we have a problem!" step.
    {
        let mut mission = app.world_mut().resource_mut::<MissionState>();
        mission.mission_id = "apollo13".to_string();
        mission.phase_index = 2; // CRISIS phase
        mission.step_index = 0; // -> action "explosion"
        mission.mission_time = 198_000.0;
    }
    app.update();

    let mission = app.world().resource::<MissionState>();
    let messages: Vec<&str> = mission
        .log
        .iter()
        .map(|entry| entry.message.as_str())
        .collect();
    assert!(messages.contains(&"MAYDAY! O2 tank 2 has exploded!"));
    assert!(messages.contains(&"Main Bus B offline - Fuel Cell 1 failed"));
    assert_eq!(
        mission.step_index, 1,
        "auto-fire must advance the on-screen checklist like EXECUTE"
    );

    // The damage landed on the real CSM systems entity.
    let csm = first::<crate::systems::csm::CommandServiceModule>(
        &mut app,
        "CommandServiceModule",
    );
    assert!(
        !csm.electrical.main_bus_b,
        "the explosion must knock out Main Bus B"
    );

    // Later frames must not re-fire (the timeline's handled set).
    for _ in 0..5 {
        app.update();
    }
    let explosions = app
        .world()
        .resource::<FiredActions>()
        .0
        .iter()
        .filter(|action| *action == "explosion")
        .count();
    assert_eq!(explosions, 1, "the O2 explosion must fire exactly once");
}
