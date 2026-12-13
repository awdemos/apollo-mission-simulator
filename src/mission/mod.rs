use bevy::prelude::*;
use std::collections::HashSet;

pub struct MissionPlugin;

impl Plugin for MissionPlugin {
    fn build(&self, app: &mut App) {
        app.init_resource::<MissionState>()
            .init_resource::<MissionTimeline>()
            .add_event::<MissionActionEvent>()
            .add_systems(Update, update_mission_timer.run_if(in_state(crate::game_state::AppState::InGame)))
            .add_systems(Update, update_mission_timeline.run_if(in_state(crate::game_state::AppState::InGame)).before(handle_mission_actions))
            .add_systems(Update, handle_mission_actions.run_if(in_state(crate::game_state::AppState::InGame)));
    }
}

#[derive(Resource)]
pub struct MissionState {
    pub mission_id: String,
    pub phase_index: usize,
    pub step_index: usize,
    pub mission_time: f64,
    pub is_running: bool,
    pub log: Vec<LogEntry>,
}

#[derive(Clone)]
pub struct LogEntry {
    pub time: String,
    pub message: String,
}

#[derive(Event)]
pub struct MissionActionEvent {
    pub action: String,
}

impl Default for MissionState {
    fn default() -> Self {
        Self {
            mission_id: "apollo11".to_string(),
            phase_index: 0,
            step_index: 0,
            mission_time: 0.0,
            is_running: false,
            log: vec![],
        }
    }
}

#[derive(Clone)]
pub struct MissionPhase {
    pub name: String,
    pub procedures: Vec<Procedure>,
}

#[derive(Clone)]
pub struct Procedure {
    pub step: usize,
    pub text: String,
    pub action: String,
}

pub fn get_apollo11() -> Vec<MissionPhase> {
    vec![
        MissionPhase {
            name: "PRE-LAUNCH".to_string(),
            procedures: vec![
                Procedure { step: 1, text: "Verify IMU alignment".to_string(), action: "align-imu".to_string() },
                Procedure { step: 2, text: "Enter VERB 37 to select program".to_string(), action: "select-program".to_string() },
                Procedure { step: 3, text: "Load launch azimuth 072.000".to_string(), action: "load-azimuth".to_string() },
                Procedure { step: 4, text: "Confirm all systems GO".to_string(), action: "confirm-go".to_string() },
                Procedure { step: 5, text: "Initiate countdown T-10 minutes".to_string(), action: "start-countdown".to_string() },
            ],
        },
        MissionPhase {
            name: "LAUNCH".to_string(),
            procedures: vec![
                Procedure { step: 1, text: "T-0: Saturn V ignition".to_string(), action: "ignition".to_string() },
                Procedure { step: 2, text: "S-IC burnout at T+168s".to_string(), action: "stage1-sep".to_string() },
                Procedure { step: 3, text: "S-II ignition".to_string(), action: "stage2-ignite".to_string() },
                Procedure { step: 4, text: "S-II burnout at T+480s".to_string(), action: "stage2-sep".to_string() },
                Procedure { step: 5, text: "S-IVB ignition for orbit".to_string(), action: "stage3-ignite".to_string() },
                Procedure { step: 6, text: "Orbit insertion confirmed".to_string(), action: "orbit-insertion".to_string() },
            ],
        },
        MissionPhase {
            name: "TRANS-LUNAR INJECTION".to_string(),
            procedures: vec![
                Procedure { step: 1, text: "S-IVB TLI burn initiation".to_string(), action: "tli-start".to_string() },
                Procedure { step: 2, text: "Monitor burn progress".to_string(), action: "monitor-burn".to_string() },
                Procedure { step: 3, text: "TLI cutoff - 10834 m/s".to_string(), action: "tli-cutoff".to_string() },
                Procedure { step: 4, text: "Transposition and docking".to_string(), action: "transposition".to_string() },
            ],
        },
        MissionPhase {
            name: "LUNAR DESCENT".to_string(),
            procedures: vec![
                Procedure { step: 1, text: "Powered descent initiation P63".to_string(), action: "pdi".to_string() },
                Procedure { step: 2, text: "Braking phase".to_string(), action: "braking".to_string() },
                Procedure { step: 3, text: "Approach phase - manual".to_string(), action: "approach".to_string() },
                Procedure { step: 4, text: "Terminal descent".to_string(), action: "terminal".to_string() },
                Procedure { step: 5, text: "LUNAR CONTACT! Engine cutoff.".to_string(), action: "touchdown".to_string() },
                Procedure { step: 6, text: "Stay/No-Stay decision".to_string(), action: "stay-decision".to_string() },
            ],
        },
        MissionPhase {
            name: "RE-ENTRY & RECOVERY".to_string(),
            procedures: vec![
                Procedure { step: 1, text: "Service module separation".to_string(), action: "sm-sep".to_string() },
                Procedure { step: 2, text: "CM orient for entry".to_string(), action: "orient-entry".to_string() },
                Procedure { step: 3, text: "Entry interface 121.9km".to_string(), action: "entry-interface".to_string() },
                Procedure { step: 4, text: "Max G-load 6.2 Gs".to_string(), action: "max-g".to_string() },
                Procedure { step: 5, text: "Drogue chute at 10.7km".to_string(), action: "drogue".to_string() },
                Procedure { step: 6, text: "Main chute at 3km".to_string(), action: "main-chute".to_string() },
                Procedure { step: 7, text: "Splashdown!".to_string(), action: "splashdown".to_string() },
            ],
        },
    ]
}

pub fn get_apollo13() -> Vec<MissionPhase> {
    vec![
        MissionPhase {
            name: "PRE-LAUNCH".to_string(),
            procedures: vec![
                Procedure { step: 1, text: "Standard pre-launch checkout".to_string(), action: "prelaunch".to_string() },
            ],
        },
        MissionPhase {
            name: "LAUNCH".to_string(),
            procedures: vec![
                Procedure { step: 1, text: "Normal Saturn V launch".to_string(), action: "launch".to_string() },
            ],
        },
        MissionPhase {
            name: "CRISIS!".to_string(),
            procedures: vec![
                Procedure { step: 1, text: "Houston, we have a problem!".to_string(), action: "explosion".to_string() },
                Procedure { step: 2, text: "O2 tank 2 exploded".to_string(), action: "main-bus-b".to_string() },
                Procedure { step: 3, text: "Shutdown CM systems".to_string(), action: "power-down".to_string() },
                Procedure { step: 4, text: "Use LM as lifeboat".to_string(), action: "lm-lifeboat".to_string() },
                Procedure { step: 5, text: "Free return trajectory".to_string(), action: "free-return".to_string() },
            ],
        },
        MissionPhase {
            name: "CRITICAL RETURN".to_string(),
            procedures: vec![
                Procedure { step: 1, text: "Power up CM from frozen".to_string(), action: "power-up".to_string() },
                Procedure { step: 2, text: "Manual alignment".to_string(), action: "manual-align".to_string() },
                Procedure { step: 3, text: "LM jettison".to_string(), action: "lm-jettison".to_string() },
                Procedure { step: 4, text: "Service module jettison".to_string(), action: "sm-jettison".to_string() },
                Procedure { step: 5, text: "Re-entry and splashdown".to_string(), action: "splashdown".to_string() },
            ],
        },
    ]
}

fn update_mission_timer(
    time: Res<Time>,
    time_scale: Res<crate::TimeScale>,
    mut state: ResMut<MissionState>,
) {
    if state.is_running {
        state.mission_time += time.delta_seconds_f64() * time_scale.multiplier as f64;
    }
}

/// Procedure steps that the README/checklist text promises at specific METs
/// but that previously only happened if the player clicked EXECUTE at the
/// right moment: the Apollo 11 launch-phase steps name their burnout times
/// ("S-IC burnout at T+168s", ...) and the README promises the Apollo 13
/// oxygen-tank explosion "at MET 55:00:00". These fire automatically when
/// mission time crosses the mark. Clicking EXECUTE remains as the manual /
/// early fallback; the step only auto-advances when it is the one on screen.
const TIMED_EVENTS: &[(&str, f64, &str)] = &[
    ("apollo11", 168.0, "stage1-sep"),
    ("apollo11", 170.0, "stage2-ignite"),
    ("apollo11", 480.0, "stage2-sep"),
    ("apollo11", 482.0, "stage3-ignite"),
    ("apollo11", 680.0, "orbit-insertion"),
    ("apollo13", 55.0 * 3600.0, "explosion"),
];

#[derive(Resource, Default)]
pub struct MissionTimeline {
    /// "mission:action" keys already fired by the timeline.
    fired: HashSet<String>,
    /// "mission:action" keys already handled by the action system, so
    /// non-idempotent effects (the O2 explosion) can't run twice.
    handled: HashSet<String>,
    /// Mission the `fired` set belongs to; cleared when the mission changes.
    tracked_mission: String,
}

impl MissionTimeline {
    pub fn reset(&mut self) {
        self.fired.clear();
        self.handled.clear();
        self.tracked_mission.clear();
    }

    fn is_handled(&self, mission: &str, action: &str) -> bool {
        self.handled.contains(&format!("{mission}:{action}"))
    }
}

fn update_mission_timeline(
    mut timeline: ResMut<MissionTimeline>,
    mut state: ResMut<MissionState>,
    mut action_events: EventWriter<MissionActionEvent>,
) {
    if !state.is_running {
        return;
    }
    if timeline.tracked_mission != state.mission_id {
        timeline.fired.clear();
        timeline.tracked_mission.clone_from(&state.mission_id);
    }
    let phases = if state.mission_id == "apollo11" {
        get_apollo11()
    } else {
        get_apollo13()
    };

    for &(mission, met, action) in TIMED_EVENTS {
        if mission != state.mission_id || state.mission_time < met {
            continue;
        }
        if !timeline.fired.insert(format!("{mission}:{action}")) {
            continue;
        }
        action_events.send(MissionActionEvent {
            action: action.to_string(),
        });

        // Keep the checklist in sync the same way the EXECUTE button does,
        // but only when this step is the active one — otherwise the player's
        // place in the procedure list is respected.
        if let Some(phase) = phases.get(state.phase_index) {
            if let Some(idx) = phase.procedures.iter().position(|p| p.action == action) {
                if idx == state.step_index {
                    state.step_index += 1;
                    if state.step_index >= phase.procedures.len() {
                        state.step_index = 0;
                        state.phase_index += 1;
                    }
                }
            }
        }
    }
}

fn handle_mission_actions(
    mut events: EventReader<MissionActionEvent>,
    mut state: ResMut<MissionState>,
    mut timeline: ResMut<MissionTimeline>,
    _spacecraft_query: Query<&mut crate::spacecraft::Spacecraft>,
    mut agc: Option<ResMut<crate::agc::AgcState>>,
    mut csm_query: Query<&mut crate::systems::csm::CommandServiceModule>,
    mut saturn_query: Query<&mut crate::systems::saturn_v::SaturnVSystems>,
) {
    for event in events.read() {
        let time_str = format_time(state.mission_time);
        
        match event.action.as_str() {
            "align-imu" => {
                state.log.push(LogEntry {
                    time: time_str.clone(),
                    message: "IMU aligned to launch azimuth 072°".to_string(),
                });
                state.log.push(LogEntry {
                    time: time_str,
                    message: "Gimbal angles: X+0.00°, Y+0.00°, Z+0.00°".to_string(),
                });
            }
            "select-program" => {
                if let Some(ref mut agc_state) = agc {
                    agc_state.program = 1;
                }
                state.log.push(LogEntry {
                    time: time_str,
                    message: "Program 01 (Pre-Launch) selected".to_string(),
                });
            }
            "load-azimuth" => {
                state.log.push(LogEntry {
                    time: time_str,
                    message: "Launch azimuth 072.000° loaded".to_string(),
                });
            }
            "confirm-go" => {
                state.log.push(LogEntry {
                    time: time_str,
                    message: "All systems GO for launch".to_string(),
                });
            }
            "start-countdown" => {
                state.log.push(LogEntry {
                    time: time_str,
                    message: "T-10 minutes and counting".to_string(),
                });
            }
            "ignition" => {
                for mut saturn in saturn_query.iter_mut() {
                    crate::systems::saturn_v::ignite_s_ic(&mut saturn);
                }
                state.log.push(LogEntry {
                    time: time_str,
                    message: "IGNITION! Saturn V engines at 100% thrust".to_string(),
                });
            }
            "stage1-sep" => {
                for mut saturn in saturn_query.iter_mut() {
                    crate::systems::saturn_v::stage_separation(&mut saturn, 1);
                }
                state.log.push(LogEntry {
                    time: time_str,
                    message: "S-IC separation confirmed".to_string(),
                });
            }
            "stage2-ignite" => {
                for mut saturn in saturn_query.iter_mut() {
                    saturn.s_ii.status = crate::systems::SystemStatus::Nominal;
                }
                state.log.push(LogEntry {
                    time: time_str,
                    message: "S-II ignition confirmed".to_string(),
                });
            }
            "stage2-sep" => {
                for mut saturn in saturn_query.iter_mut() {
                    crate::systems::saturn_v::stage_separation(&mut saturn, 2);
                }
                state.log.push(LogEntry {
                    time: time_str,
                    message: "S-II separation confirmed".to_string(),
                });
            }
            "stage3-ignite" => {
                for mut saturn in saturn_query.iter_mut() {
                    saturn.s_ivb.status = crate::systems::SystemStatus::Nominal;
                }
                state.log.push(LogEntry {
                    time: time_str,
                    message: "S-IVB ignition for orbit insertion".to_string(),
                });
            }
            "orbit-insertion" => {
                state.log.push(LogEntry {
                    time: time_str,
                    message: "Orbit insertion confirmed - 185x185 km".to_string(),
                });
            }
            "tli-start" => {
                state.log.push(LogEntry {
                    time: time_str,
                    message: "TLI burn initiated - 5:47 burn time".to_string(),
                });
            }
            "tli-cutoff" => {
                state.log.push(LogEntry {
                    time: time_str,
                    message: "TLI cutoff - 10,834 m/s velocity".to_string(),
                });
            }
            "transposition" => {
                state.log.push(LogEntry {
                    time: time_str,
                    message: "CSM/LM transposition and docking complete".to_string(),
                });
            }
            "pdi" => {
                state.log.push(LogEntry {
                    time: time_str,
                    message: "Powered descent initiation - P63".to_string(),
                });
            }
            "touchdown" => {
                state.log.push(LogEntry {
                    time: time_str,
                    message: "Houston, Tranquility Base here. The Eagle has landed!".to_string(),
                });
            }
            "sm-sep" => {
                state.log.push(LogEntry {
                    time: time_str,
                    message: "Service module separation confirmed".to_string(),
                });
            }
            "splashdown" => {
                state.is_running = false;
                state.log.push(LogEntry {
                    time: time_str,
                    message: "Splashdown confirmed! Recovery underway.".to_string(),
                });
            }
            "explosion" => {
                // The timeline can fire this automatically at MET 55:00 (the
                // README's promise); a later manual EXECUTE must not run the
                // damage a second time.
                if timeline.is_handled("apollo13", "explosion") {
                    state.log.push(LogEntry {
                        time: time_str,
                        message: "O2 tank explosion already occurred".to_string(),
                    });
                    continue;
                }
                timeline.handled.insert("apollo13:explosion".to_string());
                for mut csm in csm_query.iter_mut() {
                    crate::systems::csm::simulate_o2_tank_explosion(&mut csm);
                }
                state.log.push(LogEntry {
                    time: time_str.clone(),
                    message: "MAYDAY! O2 tank 2 has exploded!".to_string(),
                });
                state.log.push(LogEntry {
                    time: time_str,
                    message: "Main Bus B offline - Fuel Cell 1 failed".to_string(),
                });
            }
            "lm-lifeboat" => {
                state.log.push(LogEntry {
                    time: time_str,
                    message: "LM configured as lifeboat - power conservation mode".to_string(),
                });
            }
            _ => {
                state.log.push(LogEntry {
                    time: time_str,
                    message: format!("Executing: {}", event.action),
                });
            }
        }
    }
}

pub fn format_time(seconds: f64) -> String {
    let hrs = (seconds / 3600.0) as u32;
    let mins = ((seconds % 3600.0) / 60.0) as u32;
    let secs = (seconds % 60.0) as u32;
    format!("T+{:02}:{:02}:{:02}", hrs, mins, secs)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn timed_events_cover_the_promised_marks() {
        // README promises the Apollo 13 explosion at MET 55:00:00; the A11
        // launch checklist names its own stage marks (T+168s, T+480s, ...).
        let a13: Vec<_> = TIMED_EVENTS.iter().filter(|e| e.0 == "apollo13").collect();
        assert_eq!(a13.len(), 1);
        assert!((a13[0].1 - 55.0 * 3600.0).abs() < 1e-9);
        assert_eq!(a13[0].2, "explosion");

        let a11: Vec<f64> = TIMED_EVENTS
            .iter()
            .filter(|e| e.0 == "apollo11")
            .map(|e| e.1)
            .collect();
        assert_eq!(a11, vec![168.0, 170.0, 480.0, 482.0, 680.0]);
    }

    #[test]
    fn timeline_fires_each_promised_event_exactly_once() {
        let mut app = App::new();
        app.add_event::<MissionActionEvent>()
            .init_resource::<MissionState>()
            .init_resource::<MissionTimeline>()
            .add_systems(Update, update_mission_timeline);
        app.insert_resource(MissionState {
            mission_id: "apollo13".to_string(),
            phase_index: 2, // crisis
            step_index: 0,  // "Houston, we have a problem!" -> action "explosion"
            mission_time: 197_999.0,
            is_running: true,
            log: vec![],
        });

        // Just before the mark: nothing fires, checklist untouched.
        app.update();
        assert!(app.world().resource::<MissionTimeline>().fired.is_empty());
        assert_eq!(app.world().resource::<MissionState>().step_index, 0);

        // Crossing MET 55:00:00 fires the explosion exactly once and advances
        // the on-screen checklist step the same way EXECUTE would; later
        // frames must not re-fire or re-advance.
        app.world_mut().resource_mut::<MissionState>().mission_time = 198_000.0;
        for _ in 0..3 {
            app.update();
        }
        let timeline = app.world().resource::<MissionTimeline>();
        assert_eq!(timeline.fired.len(), 1);
        assert!(timeline.fired.contains("apollo13:explosion"));
        assert_eq!(app.world().resource::<MissionState>().step_index, 1);

        // Mission switch re-arms the timeline for the new mission (the menu's
        // mission combo also resets phase/step, as here); a step that is NOT
        // the on-screen one fires its action without stealing the player's
        // place in the checklist.
        let mut state = app.world_mut().resource_mut::<MissionState>();
        state.mission_id = "apollo11".to_string();
        state.mission_time = 168.0;
        state.phase_index = 0;
        state.step_index = 0;
        app.update();
        let timeline = app.world().resource::<MissionTimeline>();
        assert!(timeline.fired.contains("apollo11:stage1-sep"));
        assert!(!timeline.fired.contains("apollo13:explosion"));
        // phase 0 step 0 is "align-imu", not "stage1-sep" -> untouched
        assert_eq!(app.world().resource::<MissionState>().step_index, 0);
    }

    #[test]
    fn timeline_fires_full_apollo11_sequence_in_order() {
        // Every MET mark the launch checklist promises (T+168s stage sep,
        // T+170s S-II ignite, T+480s staging, T+482s S-IVB ignite, T+680s
        // orbit insertion) fires exactly once, in order, and the action
        // events carry the same sequence.
        let mut app = App::new();
        // Collector drains the timeline's action events each frame so the
        // test can assert on fire order (Bevy 0.14 has no World::read_message).
        fn collect(
            mut events: EventReader<MissionActionEvent>,
            mut order: ResMut<FiredOrder>,
        ) {
            for e in events.read() {
                order.0.push(e.action.clone());
            }
        }
        #[derive(Resource, Default)]
        struct FiredOrder(Vec<String>);
        app.add_event::<MissionActionEvent>()
            .init_resource::<MissionState>()
            .init_resource::<MissionTimeline>()
            .init_resource::<FiredOrder>()
            .add_systems(Update, (update_mission_timeline, collect));
        app.insert_resource(MissionState {
            mission_id: "apollo11".to_string(),
            phase_index: 0,
            step_index: 0,
            mission_time: 167.0,
            is_running: true,
            log: vec![],
        });

        // Sweep MET 167 -> 681 in 1-second frames so each mark is crossed
        // exactly once; record every action event the timeline emits.
        for met in 167..=681u32 {
            app.world_mut().resource_mut::<MissionState>().mission_time = met as f64;
            app.update();
        }
        let fired_order = app.world().resource::<FiredOrder>().0.clone();

        assert_eq!(
            fired_order,
            vec![
                "stage1-sep",
                "stage2-ignite",
                "stage2-sep",
                "stage3-ignite",
                "orbit-insertion",
            ],
            "each promised mark must fire exactly once, in MET order"
        );
        assert_eq!(app.world().resource::<MissionTimeline>().fired.len(), 5);

        // Frames past the last mark must not re-fire anything.
        for met in 682..=700u32 {
            app.world_mut().resource_mut::<MissionState>().mission_time = met as f64;
            app.update();
        }
        assert_eq!(app.world().resource::<FiredOrder>().0.len(), 5);
        assert_eq!(app.world().resource::<MissionTimeline>().fired.len(), 5);
    }
}
