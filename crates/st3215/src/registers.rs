// ---------------------------------------------------------------------------
// EPROM area — persistent across power cycles
// ---------------------------------------------------------------------------

pub const FIRMWARE_MAJOR: u8 = 0x00;
pub const FIRMWARE_MINOR: u8 = 0x01;
pub const SERVO_MAJOR: u8 = 0x03;
pub const SERVO_MINOR: u8 = 0x04;

pub const ID: u8 = 0x05;
pub const BAUD_RATE: u8 = 0x06;
pub const RETURN_DELAY: u8 = 0x07;
pub const RESPONSE_STATUS_LEVEL: u8 = 0x08;

pub const MIN_ANGLE_LIMIT: u8 = 0x09; // 2 bytes
pub const MAX_ANGLE_LIMIT: u8 = 0x0B; // 2 bytes

pub const MAX_TEMPERATURE_LIMIT: u8 = 0x0D;
pub const MAX_INPUT_VOLTAGE: u8 = 0x0E;
pub const MIN_INPUT_VOLTAGE: u8 = 0x0F;

pub const MAX_TORQUE: u8 = 0x10; // 2 bytes
pub const PHASE: u8 = 0x12;
pub const UNLOADING_CONDITION: u8 = 0x13;
pub const LED_ALARM_CONDITION: u8 = 0x14;

pub const POSITION_LOOP_P: u8 = 0x15;
pub const POSITION_LOOP_D: u8 = 0x16;
pub const POSITION_LOOP_I: u8 = 0x17;

pub const MIN_STARTUP_FORCE: u8 = 0x18; // 2 bytes
pub const CW_DEAD_ZONE: u8 = 0x1A;
pub const CCW_DEAD_ZONE: u8 = 0x1B;
pub const PROTECTION_CURRENT: u8 = 0x1C; // 2 bytes
pub const ANGLE_RESOLUTION: u8 = 0x1E;

pub const POSITION_CORRECTION: u8 = 0x1F; // 2 bytes
pub const OPERATION_MODE: u8 = 0x21;
pub const PROTECTION_TORQUE: u8 = 0x22;
pub const PROTECTION_TIME: u8 = 0x23;
pub const OVERLOAD_TORQUE: u8 = 0x24;

pub const SPEED_LOOP_P: u8 = 0x25;
pub const OVERCURRENT_PROTECTION_TIME: u8 = 0x26;
pub const SPEED_LOOP_I: u8 = 0x27;

// ---------------------------------------------------------------------------
// SRAM area — volatile, reset on power cycle
// ---------------------------------------------------------------------------

pub const TORQUE_SWITCH: u8 = 0x28;
pub const ACCELERATION: u8 = 0x29;
pub const TARGET_POSITION: u8 = 0x2A; // 2 bytes
pub const RUNNING_TIME: u8 = 0x2C; // 2 bytes
pub const RUNNING_SPEED: u8 = 0x2E; // 2 bytes
pub const TORQUE_LIMIT: u8 = 0x30; // 2 bytes
pub const LOCK_FLAG: u8 = 0x37;

// ---------------------------------------------------------------------------
// SRAM area — read-only feedback
// ---------------------------------------------------------------------------

pub const CURRENT_POSITION: u8 = 0x38; // 2 bytes
pub const CURRENT_SPEED: u8 = 0x3A; // 2 bytes
pub const CURRENT_LOAD: u8 = 0x3C; // 2 bytes
pub const CURRENT_VOLTAGE: u8 = 0x3E;
pub const CURRENT_TEMPERATURE: u8 = 0x3F;
pub const ASYNC_WRITE_FLAG: u8 = 0x40;
pub const SERVO_STATUS: u8 = 0x41;
pub const MOVE_FLAG: u8 = 0x42;
pub const CURRENT_CURRENT: u8 = 0x45; // 2 bytes
