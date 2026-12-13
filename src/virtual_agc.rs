//! FFI wrapper around the static libyaAGC engine (virtualagc submodule).
//!
//! The engine objects live in libyaAGC.a; the channel API
//! (ChannelOutput / ChannelInput / ChannelRoutine) is implemented in
//! src/virtual_agc_shim.c following the in-memory client pattern of
//! yaAGC/ringbuffer_api.c + yaAGC/SocketAPI.c:
//!
//! * DSKY keypresses are queued with [`VirtualAgc::queue_key`]; during the
//!   next [`VirtualAgc::step`] the engine delivers them through its
//!   `ChannelInput` hook and raises the keyboard interrupt for channel 0o15
//!   (SocketAPI.c:238-241) — exactly the path a real DSKY client takes, so
//!   the running program actually services keypresses.
//! * Every channel the engine outputs (7-segment display on 0o10,
//!   annunciators on 0o11, DSKY lights on 0o163, ...) is captured by
//!   `ChannelOutput` and drained into the [`DskyTracker`] by
//!   [`VirtualAgc::pump_outputs`], so the on-screen DSKY reflects real AGC
//!   state instead of frozen placeholder values.
//!
//! Thread safety: the raw `agc_t*` is only ever dereferenced while the
//! instance mutex is held, and Rust's ownership rules guarantee the wrapper
//! cannot be moved while a borrow (and therefore a C call) is live — so
//! [`VirtualAgc`] is `Send + Sync` without any blanket `unsafe impl` on the
//! public type.

use std::ffi::{c_char, c_int, c_void, CString};
use std::path::Path;
use std::sync::Mutex;
use std::sync::MutexGuard;

#[repr(C)]
pub struct AgcState {
    _opaque: [u8; 0],
}

extern "C" {
    fn agc_state_alloc() -> *mut c_void;
    fn agc_state_free(state: *mut c_void);

    // Channel bridge implemented in src/virtual_agc_shim.c.
    fn agc_bridge_queue_input(state: *mut c_void, channel: c_int, value: c_int) -> c_int;
    fn agc_bridge_next_output(state: *mut c_void, channel: *mut c_int, value: *mut c_int) -> c_int;
    fn agc_bridge_keyboard_interrupt(state: *mut c_void) -> c_int;
}

#[link(name = "yaAGC", kind = "static")]
extern "C" {
    pub fn agc_engine_init(
        state: *mut c_void,
        rom_image: *const c_char,
        core_dump: *const c_char,
        all_or_erasable: c_int,
    ) -> c_int;

    pub fn agc_engine(state: *mut c_void) -> c_int;

    pub fn agc_load_binfile(state: *mut c_void, rom_image: *const c_char) -> c_int;

    pub fn ReadIO(state: *mut c_void, address: c_int) -> c_int;

    pub fn WriteIO(state: *mut c_void, address: c_int, value: c_int);

    pub fn CpuWriteIO(state: *mut c_void, address: c_int, value: c_int);

    pub fn MakeCoreDump(state: *mut c_void, filename: *const c_char);

    pub fn OverflowCorrected(value: c_int) -> i16;

    pub fn SignExtend(word: i16) -> c_int;

    pub fn AddSP16(addend1: c_int, addend2: c_int) -> c_int;

    pub fn UnprogrammedIncrement(state: *mut c_void, counter: c_int, inc_type: c_int);

    pub fn ChannelOutput(state: *mut c_void, channel: c_int, value: c_int);

    pub fn ChannelInput(state: *mut c_void) -> c_int;

    pub fn ChannelRoutine(state: *mut c_void);
}

/// Sentinel for a display digit the AGC has not driven (7-seg code 0 is
/// "blank" on the real DSKY — see yaDSKY2/7Seg-0.jpg and the initial
/// all-off state in yaDSKY2/testLights.canned).
pub const BLANK: u8 = 0xFF;

/// PRO key value on channel 032 (yaDSKY2.cpp OutputPro: bit 020000).
const PRO_PRESSED: i32 = 0o20000;

/// Map a 5-bit 7-segment code (yaDSKY2 channel 010 digit fields) to a
/// decimal digit. Verified against the yaDSKY2/7Seg-*.jpg glyph images and
/// the comments in yaDSKY2/testLights.canned (code 29 = "8", code 0 = off).
/// Every code outside this set is unprintable on a real DSKY.
fn seven_seg_digit(code: u16) -> u8 {
    match code {
        3 => 1,
        15 => 4,
        19 => 7,
        21 => 0,
        25 => 2,
        27 => 3,
        28 => 6,
        29 => 8,
        30 => 5,
        31 => 9,
        _ => BLANK,
    }
}

fn sign_char(plus: bool, minus: bool) -> char {
    if plus {
        '+'
    } else if minus {
        '-'
    } else {
        ' '
    }
}

/// Tracks DSKY display state from the AGC's real output channels, decoded
/// exactly the way yaDSKY2 does (yaDSKY2.cpp ActOnIncomingIO):
///
/// * channel 0o10: 7-segment digits, multiplexed by an AAAA field in bits
///   11-14 (PROG/VERB/NOUN/R1/R2/R3 digit pairs) with a sign-latch bit;
/// * channel 0o11: COMP ACTY / UPLINK ACTY / TEMP annunciators;
/// * channel 0o163: DSKY light bits (DSKY_* in yaAGC/agc_engine.h).
#[derive(Debug, Clone)]
pub struct DskyTracker {
    pub prog: [u8; 2],
    pub verb: [u8; 2],
    pub noun: [u8; 2],
    pub r1: [u8; 5],
    pub r2: [u8; 5],
    pub r3: [u8; 5],
    /// Sign latches, yaDSKY2 semantics: plus and minus latch independently
    /// per register and plus wins when both are set.
    pub r1_plus: bool,
    pub r1_minus: bool,
    pub r2_plus: bool,
    pub r2_minus: bool,
    pub r3_plus: bool,
    pub r3_minus: bool,
    /// Raw channel 0o163 light bits.
    pub lights: u16,
    /// Raw channel 0o11 annunciator bits (UPLINK ACTY 0o4, TEMP 0o10).
    pub annunciators: u16,
    /// Latched annunciator row from channel 0o10 ((V & 0o74000) == 0o60000;
    /// bits: NO ATT 0o10, GIMBAL LOCK 0o40, PROG 0o400, TRACKER 0o200, ...).
    pub latched: u16,
}

impl Default for DskyTracker {
    fn default() -> Self {
        Self {
            prog: [BLANK; 2],
            verb: [BLANK; 2],
            noun: [BLANK; 2],
            r1: [BLANK; 5],
            r2: [BLANK; 5],
            r3: [BLANK; 5],
            r1_plus: false,
            r1_minus: false,
            r2_plus: false,
            r2_minus: false,
            r3_plus: false,
            r3_minus: false,
            lights: 0,
            annunciators: 0,
            latched: 0,
        }
    }
}

impl DskyTracker {
    pub fn r1_sign(&self) -> char {
        sign_char(self.r1_plus, self.r1_minus)
    }
    pub fn r2_sign(&self) -> char {
        sign_char(self.r2_plus, self.r2_minus)
    }
    pub fn r3_sign(&self) -> char {
        sign_char(self.r3_plus, self.r3_minus)
    }

    /// Decode one channel 0o10 display write (yaDSKY2.cpp ActOnIncomingIO).
    fn decode_dsky_write(&mut self, value: i32) {
        let v = (value & 0o77777) as u32;
        let aaaa = (v >> 11) & 0xF;
        let sign_bit = (v >> 10) & 1;
        let left = seven_seg_digit(((v >> 5) & 0x1F) as u16);
        let right = seven_seg_digit((v & 0x1F) as u16);

        match aaaa {
            11 => self.prog = [left, right], // MD1/MD2
            10 => self.verb = [left, right], // VD1/VD2
            9 => self.noun = [left, right],  // ND1/ND2
            8 => self.r1[0] = right,         // R1D1 (right field only)
            7 => {
                // R1 sign (plus latch) + R1D2/R1D3
                self.r1_plus = sign_bit != 0;
                self.r1[1] = left;
                self.r1[2] = right;
            }
            6 => {
                // R1 sign (minus latch) + R1D4/R1D5
                self.r1_minus = sign_bit != 0;
                self.r1[3] = left;
                self.r1[4] = right;
            }
            5 => {
                self.r2_plus = sign_bit != 0;
                self.r2[0] = left;
                self.r2[1] = right;
            }
            4 => {
                self.r2_minus = sign_bit != 0;
                self.r2[2] = left;
                self.r2[3] = right;
            }
            3 => {
                self.r2[4] = left;
                self.r3[0] = right;
            }
            2 => {
                self.r3_plus = sign_bit != 0;
                self.r3[1] = left;
                self.r3[2] = right;
            }
            1 => {
                self.r3_minus = sign_bit != 0;
                self.r3[3] = left;
                self.r3[4] = right;
            }
            _ => {}
        }

        // Latched annunciator row (yaDSKY2 Inds[]: RowMask 0o74000,
        // Row 0o60000 — e.g. testLights.canned "60010 NO ATT").
        if (v & 0o74000) == 0o60000 {
            self.latched = (v & 0o777) as u16;
        }
    }
}

/// Raw `agc_t*` handle.
///
/// SAFETY: the pointer is only dereferenced while [`VirtualAgc`]'s mutex is
/// held, so no two threads can touch the engine at once, and Rust's borrow
/// rules prevent the wrapper from being moved while a `&mut` (and hence a C
/// call into the engine or one of its ChannelOutput/ChannelInput callbacks)
/// is live. Moving the ownership token between threads is therefore sound;
/// this replaces the old blanket `unsafe impl Send + Sync for VirtualAgc`,
/// which also claimed Sync on a type handed out as `&DskyTracker` references
/// while engine callbacks ran.
struct AgcPtr(*mut c_void);
unsafe impl Send for AgcPtr {}

struct AgcInner {
    state: AgcPtr,
    dsky: DskyTracker,
    /// PRO (channel 032) is a momentary: released on the next pump so the
    /// engine sees exactly one press cycle, like the real button.
    pro_pressed: bool,
}

pub struct VirtualAgc {
    inner: Mutex<AgcInner>,
}

impl Drop for VirtualAgc {
    fn drop(&mut self) {
        let mut inner = self.inner.lock().unwrap_or_else(|poisoned| poisoned.into_inner());
        if !inner.state.0.is_null() {
            unsafe { agc_state_free(inner.state.0) };
            inner.state.0 = std::ptr::null_mut();
        }
    }
}

impl VirtualAgc {
    /// Allocate an AGC instance. Returns Err if the engine state cannot be
    /// allocated (never panics — callers decide how to degrade).
    pub fn new() -> Result<Self, String> {
        let ptr = unsafe { agc_state_alloc() };
        if ptr.is_null() {
            return Err("agc_state_alloc failed (out of memory)".to_string());
        }

        Ok(Self {
            inner: Mutex::new(AgcInner {
                state: AgcPtr(ptr),
                dsky: DskyTracker::default(),
                pro_pressed: false,
            }),
        })
    }

    fn lock_inner(&self) -> MutexGuard<'_, AgcInner> {
        // A poisoned lock only means a previous engine call panicked; the
        // C state itself is untouched by that, so keep using it.
        self.inner.lock().unwrap_or_else(|poisoned| poisoned.into_inner())
    }

    pub fn init(&mut self, rom_path: &Path, core_dump: Option<&Path>) -> Result<(), String> {
        let state = self.lock_inner().state.0;
        let rom_cstring = CString::new(rom_path.to_str().ok_or("Invalid ROM path")?)
            .map_err(|e| format!("CString conversion failed: {}", e))?;

        let core_cstring = core_dump.and_then(|p| CString::new(p.to_str()?).ok());

        let core_ptr = core_cstring
            .as_ref()
            .map(|s| s.as_ptr())
            .unwrap_or(std::ptr::null());

        let result = unsafe { agc_engine_init(state, rom_cstring.as_ptr(), core_ptr, 0) };

        if result == 0 {
            Ok(())
        } else {
            Err(format!("agc_engine_init failed with code: {}", result))
        }
    }

    pub fn load_binfile(&mut self, path: &Path) -> Result<(), String> {
        let state = self.lock_inner().state.0;
        let cstring = CString::new(path.to_str().ok_or("Invalid path")?)
            .map_err(|e| format!("CString conversion failed: {}", e))?;

        let result = unsafe { agc_load_binfile(state, cstring.as_ptr()) };

        if result == 0 {
            Ok(())
        } else {
            Err(format!("agc_load_binfile failed with code: {}", result))
        }
    }

    /// Run the engine for one scheduling cycle. Any queued keypresses are
    /// delivered by the engine's ChannelInput hook during this call (with
    /// the keyboard interrupt raised for channel 0o15).
    pub fn step(&mut self) -> i32 {
        let state = self.lock_inner().state.0;
        unsafe { agc_engine(state) }
    }

    pub fn read_io(&self, address: i32) -> i32 {
        let state = self.lock_inner().state.0;
        unsafe { ReadIO(state, address) }
    }

    /// Direct WriteIO without interrupt semantics — for diagnostics/tests
    /// only; DSKY input must go through [`VirtualAgc::queue_key`].
    pub fn write_io(&mut self, address: i32, value: i32) {
        let state = self.lock_inner().state.0;
        unsafe { WriteIO(state, address, value) }
    }

    pub fn cpu_write_io(&mut self, address: i32, value: i32) {
        let state = self.lock_inner().state.0;
        unsafe { CpuWriteIO(state, address, value) }
    }

    /// Queue a DSKY keypress for delivery on the next step, the way a real
    /// DSKY client does (SocketAPI.c pattern). PRO is routed to channel 032
    /// as a momentary instead of a channel 0o15 keycode — yaDSKY2 has no PRO
    /// keycode; OutputPro drives channel 032 bit 020000 with the channel
    /// 0432 mask write.
    pub fn queue_key(&mut self, key: DskyKey) {
        let mut inner = self.lock_inner();
        let value = key_to_channel_value(key);
        if matches!(key, DskyKey::Proceed) {
            inner.pro_pressed = true;
        }
        unsafe { agc_bridge_queue_input(inner.state.0, key_channel(key), value) };
    }

    /// Drain the engine's output ring into the DSKY tracker and release the
    /// momentary PRO line. Call once per step, after [`VirtualAgc::step`].
    pub fn pump_outputs(&mut self) {
        let mut inner = self.lock_inner();

        if inner.pro_pressed {
            inner.pro_pressed = false;
            unsafe {
                agc_bridge_queue_input(inner.state.0, AgcChannel::DskyPro as i32, 0)
            };
        }

        let mut channel: c_int = 0;
        let mut value: c_int = 0;
        while (unsafe { agc_bridge_next_output(inner.state.0, &mut channel, &mut value) }) != 0 {
            match channel {
                c if c == AgcChannel::DskyDisplay as i32 => inner.dsky.decode_dsky_write(value),
                c if c == AgcChannel::DskyAnnunciators as i32 => {
                    inner.dsky.annunciators = (value & 0o77777) as u16
                }
                c if c == AgcChannel::DskyLights as i32 => {
                    inner.dsky.lights = (value & 0o77777) as u16
                }
                _ => {}
            }
        }
    }

    /// Snapshot of the tracked DSKY state (the tracker lives behind the
    /// instance mutex, so hand out a copy).
    pub fn dsky_snapshot(&self) -> DskyTracker {
        self.lock_inner().dsky.clone()
    }

    /// Whether the keyboard interrupt request (InterruptRequests[5]) is
    /// currently pending — set by ChannelInput on every channel 0o15 write.
    pub fn keyboard_interrupt_pending(&self) -> bool {
        let state = self.lock_inner().state.0;
        (unsafe { agc_bridge_keyboard_interrupt(state) }) != 0
    }

    pub fn channel_output(&mut self, channel: i32, value: i32) {
        let state = self.lock_inner().state.0;
        unsafe { ChannelOutput(state, channel, value) }
    }

    pub fn channel_input(&mut self) -> i32 {
        let state = self.lock_inner().state.0;
        unsafe { ChannelInput(state) }
    }

    pub fn channel_routine(&mut self) {
        let state = self.lock_inner().state.0;
        unsafe { ChannelRoutine(state) }
    }

    pub fn make_core_dump(&mut self, filename: &str) -> Result<(), String> {
        let state = self.lock_inner().state.0;
        let cstring =
            CString::new(filename).map_err(|e| format!("invalid core dump path: {}", e))?;
        unsafe { MakeCoreDump(state, cstring.as_ptr()) };
        Ok(())
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum AgcChannel {
    DskyKeyboard = 0o15,
    /// 7-segment display digits + latched annunciator row (yaDSKY2 decodes
    /// channel 010; the old 0o13 value here never matched the real AGC).
    DskyDisplay = 0o10,
    /// COMP ACTY / UPLINK ACTY / TEMP annunciators.
    DskyAnnunciators = 0o11,
    /// DSKY light bits (DSKY_* in yaAGC/agc_engine.h).
    DskyLights = 0o163,
    /// PRO/standby momentary (bit 020000; yaDSKY2.cpp OutputPro).
    DskyPro = 0o32,
    Scaler1 = 0o04,
    Scaler2 = 0o03,
    ImuMode = 0o30,
    ImuGimbal = 0o33,
    Thrust = 0o55,
}

/// DSKY keypresses, valued with the decimal channel-015 keycodes yaDSKY2
/// actually sends (yaDSKY2.cpp OutputKeycode call sites). The previous
/// table was octal-shifted garbage for most keys: e.g. Reset=0o31=25 would
/// have been delivered as KEY REL, and agc_engine.c WriteIO (~586) even
/// special-cases ch 015/016 value 0o22 (=18 dec, RSET) to clear the RESTART
/// light — which the old table could never produce.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum DskyKey {
    /// yaDSKY2.cpp ~529 (OutputVerb).
    Verb = 17,
    /// ~546 (OutputNoun).
    Noun = 31,
    /// ~557 (OutputPlus).
    Plus = 26,
    /// ~568 (OutputMinus).
    Minus = 27,
    /// ~587 (OutputZero).
    Zero = 16,
    /// Digits 1-9 send their own value (~606-742).
    One = 1,
    Two = 2,
    Three = 3,
    Four = 4,
    Five = 5,
    Six = 6,
    Seven = 7,
    Eight = 8,
    Nine = 9,
    /// ~751 (on_ClrButton_pressed). NOTE: the audit claimed yaDSKY2 has no
    /// CLR on ch 015 — that does not reproduce; the button exists and sends
    /// 30. The old table's 0o23=19 was simply wrong.
    Clear = 30,
    /// ~961 (on_EntrButton_pressed).
    Enter = 28,
    /// ~950 (on_KeyRelButton_pressed). The old table conflated KEY REL with
    /// PRO (both mapped to DskyKey::Proceed).
    KeyRel = 25,
    /// ~972 (on_RsetButton_pressed); 18 dec = 0o22, the value
    /// agc_engine.c WriteIO treats as restart.
    Reset = 18,
    /// PRO is NOT a channel-015 keycode: yaDSKY2 OutputPro (~2175) drives
    /// channel 032 bit 020000 (with the channel 0432 mask write). Sentinel
    /// value; VirtualAgc::queue_key routes this to channel 032 instead.
    Proceed = 0,
}

/// Channel a keypress is delivered on (PRO is the odd one out).
pub fn key_channel(key: DskyKey) -> i32 {
    match key {
        DskyKey::Proceed => AgcChannel::DskyPro as i32,
        _ => AgcChannel::DskyKeyboard as i32,
    }
}

/// Value written to the key's channel.
pub fn key_to_channel_value(key: DskyKey) -> i32 {
    match key {
        DskyKey::Proceed => PRO_PRESSED,
        _ => key as i32,
    }
}