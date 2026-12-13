use super::*;

pub struct CsmSystemsPlugin;

impl Plugin for CsmSystemsPlugin {
    fn build(&self, app: &mut App) {
        app.add_systems(Update, update_csm_systems.run_if(in_state(crate::game_state::AppState::InGame)));
    }
}

#[derive(Component)]
pub struct CommandServiceModule {
    pub serial_number: String,
    pub mass_kg: f32,
    pub electrical: ElectricalSystem,
    pub sps: PropulsionSystem,
    pub rcs: RcsSystem,
    pub environmental_control: EnvironmentalControlSystem,
    pub thermal: ThermalControlSystem,
    pub gnc: GuidanceNavigationControl,
    pub abort_mode_active: bool,
    pub dse_powered: bool,
    pub interior_lights_on: bool,
    pub flood_lights_on: bool,
    pub panel_lights_on: bool,
    pub uv_lights_on: bool,
    pub event_timer_powered: bool,
    pub tape_recorder_active: bool,
}

#[derive(Debug, Clone)]
pub struct GuidanceNavigationControl {
    pub imu_aligned: bool,
    pub gimbal_angles: [f32; 3],
    pub accelerometer_bias: f32,
    pub star_tracker_aligned: bool,
    pub agc_memory_words: u16,
    pub standby_mode: bool,
    pub rhc_powered: bool,
    pub thc_powered: bool,
    pub tvc_enabled: bool,
    pub io_a_powered: bool,
    pub io_b_powered: bool,
}

impl Default for GuidanceNavigationControl {
    fn default() -> Self {
        Self {
            imu_aligned: false,
            gimbal_angles: [0.0, 0.0, 0.0],
            accelerometer_bias: 0.0,
            star_tracker_aligned: false,
            agc_memory_words: 2048,
            standby_mode: false,
            rhc_powered: true,
            thc_powered: true,
            tvc_enabled: true,
            io_a_powered: true,
            io_b_powered: true,
        }
    }
}

pub fn create_rcs_quad(id: &str, enabled: bool) -> RcsQuad {
    RcsQuad {
        id: id.to_string(),
        thrusters: [
            RcsThruster { thrust_n: 445.0, status: SystemStatus::Nominal, fired_count: 0 },
            RcsThruster { thrust_n: 445.0, status: SystemStatus::Nominal, fired_count: 0 },
            RcsThruster { thrust_n: 445.0, status: SystemStatus::Nominal, fired_count: 0 },
            RcsThruster { thrust_n: 445.0, status: SystemStatus::Nominal, fired_count: 0 },
        ],
        enabled,
    }
}

fn update_csm_systems(
    time: Res<Time>,
    mut csm_query: Query<&mut CommandServiceModule>,
) {
    let dt = time.delta_seconds();
    
    for mut csm in csm_query.iter_mut() {
        update_electrical_system(&mut csm.electrical, dt);
        let total_power = csm.electrical.total_power_kw;
        update_environmental_control_system(&mut csm.environmental_control, dt);
        update_thermal_control_system(&mut csm.thermal, dt, total_power);
        csm.rcs.propellant_kg = csm.rcs.propellant_kg.max(0.0);
    }
}

pub fn simulate_o2_tank_explosion(
    csm: &mut CommandServiceModule,
) {
    if let Some(tank) = csm.environmental_control.oxygen_supply.primary_tanks.iter_mut().find(|t| t.id == "O2 TANK 2") {
        tank.status = SystemStatus::Failed;
        tank.pressure_psi = 0.0;
        tank.remaining_kg = 0.0;
    }
    
    if let Some(fc) = csm.electrical.fuel_cells.iter_mut().find(|f| f.id == "FC1") {
        fc.status = SystemStatus::Failed;
        fc.output_kw = 0.0;
    }
    
    csm.electrical.main_bus_b = false;
    csm.electrical.total_power_kw = csm.electrical.fuel_cells
        .iter()
        .filter(|fc| fc.status != SystemStatus::Failed)
        .map(|fc| fc.output_kw)
        .sum();
}
