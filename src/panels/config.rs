use crate::panels::{SwitchId, SwitchState, BreakerId, LightColor};

pub struct SwitchDef {
    pub id: SwitchId,
    pub state: SwitchState,
}

pub struct BreakerDef {
    pub id: BreakerId,
}

pub struct IndicatorDef {
    pub color: LightColor,
    pub blink: bool,
}

pub const LEFT_PANEL_SWITCHES: &[SwitchDef] = &[
    SwitchDef { id: SwitchId::RcsQuadA, state: SwitchState::On },
    SwitchDef { id: SwitchId::RcsQuadB, state: SwitchState::On },
    SwitchDef { id: SwitchId::RcsQuadC, state: SwitchState::On },
    SwitchDef { id: SwitchId::RcsQuadD, state: SwitchState::On },
    SwitchDef { id: SwitchId::ScsMode, state: SwitchState::Auto },
    SwitchDef { id: SwitchId::TvCEnable, state: SwitchState::Off },
    SwitchDef { id: SwitchId::EngineArm, state: SwitchState::Off },
    SwitchDef { id: SwitchId::SpsEnable, state: SwitchState::Off },
    SwitchDef { id: SwitchId::ImuCage, state: SwitchState::Off },
    SwitchDef { id: SwitchId::ImuAlign, state: SwitchState::Off },
    SwitchDef { id: SwitchId::GncMode, state: SwitchState::Auto },
    SwitchDef { id: SwitchId::RhcPower, state: SwitchState::On },
];

pub const RIGHT_PANEL_SWITCHES: &[SwitchDef] = &[
    SwitchDef { id: SwitchId::FuelCell1, state: SwitchState::On },
    SwitchDef { id: SwitchId::FuelCell2, state: SwitchState::On },
    SwitchDef { id: SwitchId::FuelCell3, state: SwitchState::On },
    SwitchDef { id: SwitchId::MainBusA, state: SwitchState::On },
    SwitchDef { id: SwitchId::MainBusB, state: SwitchState::On },
    SwitchDef { id: SwitchId::ScePower, state: SwitchState::On },
    SwitchDef { id: SwitchId::SBandPower, state: SwitchState::On },
    SwitchDef { id: SwitchId::VhfPower, state: SwitchState::Off },
    SwitchDef { id: SwitchId::O2Fan1, state: SwitchState::Auto },
    SwitchDef { id: SwitchId::O2Fan2, state: SwitchState::Auto },
    SwitchDef { id: SwitchId::CryoPumps, state: SwitchState::Auto },
    SwitchDef { id: SwitchId::CabinFan, state: SwitchState::On },
];

pub const OVERHEAD_BREAKERS: &[BreakerDef] = &[
    BreakerDef { id: BreakerId::FuelCell1MainBusA },
    BreakerDef { id: BreakerId::FuelCell2MainBusA },
    BreakerDef { id: BreakerId::FuelCell3MainBusB },
    BreakerDef { id: BreakerId::BatteryRelayBus },
    BreakerDef { id: BreakerId::Inverter1 },
    BreakerDef { id: BreakerId::Inverter2 },
    BreakerDef { id: BreakerId::RcsQuadAProp },
    BreakerDef { id: BreakerId::RcsQuadBProp },
    BreakerDef { id: BreakerId::RcsQuadCProp },
    BreakerDef { id: BreakerId::RcsQuadDProp },
    BreakerDef { id: BreakerId::SpsPropellant },
    BreakerDef { id: BreakerId::SpsHelium },
    BreakerDef { id: BreakerId::O2Tank1 },
    BreakerDef { id: BreakerId::O2Tank2 },
    BreakerDef { id: BreakerId::CabinFan1 },
    BreakerDef { id: BreakerId::SceA },
    BreakerDef { id: BreakerId::CmcPower },
    BreakerDef { id: BreakerId::SBandTransmitter },
];

pub const MAIN_INDICATORS: &[IndicatorDef] = &[
    IndicatorDef { color: LightColor::Amber, blink: false },
    IndicatorDef { color: LightColor::Green, blink: false },
    IndicatorDef { color: LightColor::Green, blink: false },
    IndicatorDef { color: LightColor::Amber, blink: false },
    IndicatorDef { color: LightColor::Green, blink: false },
    IndicatorDef { color: LightColor::Red, blink: true },
    IndicatorDef { color: LightColor::Amber, blink: true },
    IndicatorDef { color: LightColor::Red, blink: false },
];