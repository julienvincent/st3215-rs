use crate::driver::Driver;
use crate::packet::{self, Error, Instruction, InstructionPacket, ResponsePacket};
use crate::registers;

type Result<T> = core::result::Result<T, packet::Error>;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[repr(u8)]
pub enum OperationMode {
  PositionServo = 0,
  ConstantSpeedMotor = 1,
  PwmOpenLoop = 2,
  StepServo = 3,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[repr(u8)]
pub enum TorqueMode {
  Off = 0,
  On = 1,
  SetMiddle = 128,
}

pub struct StatusFlags {
  pub voltage: bool,
  pub sensor: bool,
  pub temperature: bool,
  pub current: bool,
  pub angle: bool,
  pub overload: bool,
}

impl StatusFlags {
  pub fn from_byte(b: u8) -> Self {
    Self {
      voltage: b & (1 << 0) != 0,
      sensor: b & (1 << 1) != 0,
      temperature: b & (1 << 2) != 0,
      current: b & (1 << 3) != 0,
      angle: b & (1 << 4) != 0,
      overload: b & (1 << 5) != 0,
    }
  }
}

#[derive(Debug)]
pub struct ServoFeedback {
  pub position: i16,
  pub speed: i16,
  pub load: i16,
  pub voltage: u8,
  pub temperature: u8,
}

pub fn le_to_u16(data: &[u8]) -> u16 {
  u16::from_le_bytes([data[0], data[1]])
}

pub fn le_to_i16(data: &[u8]) -> i16 {
  i16::from_le_bytes([data[0], data[1]])
}

pub struct ServoController {
  driver: Box<dyn Driver>,
}

impl ServoController {
  pub fn new<D: Driver + 'static>(driver: D) -> Self {
    Self {
      driver: Box::new(driver),
    }
  }

  /// Send a command that does not expect a response (e.g. writes).
  fn request(&self, id: u8, instruction: Instruction, params: &[u8]) -> Result<ResponsePacket> {
    self.driver.write_packet(InstructionPacket {
      id,
      instruction,
      params,
    })?;
    self.driver.read_packet()
  }

  fn send_only(&self, id: u8, instruction: Instruction, params: &[u8]) -> Result<()> {
    self.driver.write_packet(InstructionPacket {
      id,
      instruction,
      params,
    })
  }

  // -----------------------------------------------------------------------
  // Register-level access
  // -----------------------------------------------------------------------

  pub fn read_register(&self, id: u8, addr: u8, len: u8) -> Result<ResponsePacket> {
    self.request(id, Instruction::Read, &[addr, len])
  }

  pub fn write_register(&self, id: u8, addr: u8, data: &[u8]) -> Result<()> {
    let mut params = vec![0u8; data.len() + 1];
    params[0] = addr;
    params[1..].copy_from_slice(data);
    self.send_only(id, Instruction::Write, &params)
  }

  pub fn write_register_u8(&self, id: u8, addr: u8, val: u8) -> Result<()> {
    self.write_register(id, addr, &[val])
  }

  pub fn write_register_u16(&self, id: u8, addr: u8, val: u16) -> Result<()> {
    self.write_register(id, addr, &val.to_le_bytes())
  }

  fn read_u8_register(&self, id: u8, addr: u8) -> Result<u8> {
    let resp = self.read_register(id, addr, 1)?;
    if resp.error != 0 {
      return Err(Error::ResponseError(resp.error));
    }
    if resp.params_len < 1 {
      return Err(Error::PacketTooShort);
    }
    Ok(resp.params[0])
  }

  fn read_i16_register(&self, id: u8, addr: u8) -> Result<i16> {
    let resp = self.read_register(id, addr, 2)?;
    if resp.error != 0 {
      return Err(Error::ResponseError(resp.error));
    }
    if resp.params_len < 2 {
      return Err(Error::PacketTooShort);
    }
    Ok(le_to_i16(&resp.params[0..resp.params_len]))
  }

  // -----------------------------------------------------------------------
  // Bus operations
  // -----------------------------------------------------------------------

  /// Ping a servo. Returns `true` if the servo responds.
  pub fn ping(&self, id: u8) -> bool {
    self.request(id, Instruction::Ping, &[]).is_ok()
  }

  // -----------------------------------------------------------------------
  // EPROM management
  // -----------------------------------------------------------------------

  pub fn unlock_eprom(&self, id: u8) -> Result<()> {
    self.write_register_u8(id, registers::LOCK_FLAG, 0)
  }

  pub fn lock_eprom(&self, id: u8) -> Result<()> {
    self.write_register_u8(id, registers::LOCK_FLAG, 1)
  }

  pub fn set_id(&self, id: u8, new_id: u8) -> Result<()> {
    self.unlock_eprom(id)?;
    self.write_register_u8(id, registers::ID, new_id)?;
    self.lock_eprom(new_id)
  }

  // -----------------------------------------------------------------------
  // Motion control
  // -----------------------------------------------------------------------

  /// Move a single servo to `position` (0–4095) at `speed` (steps/sec) with
  /// `acceleration` (100 steps/s^2 units, 0 = instant).
  pub fn write_position(&self, id: u8, position: u16, speed: u16, acceleration: u8) -> Result<()> {
    self.write_register_u8(id, registers::ACCELERATION, acceleration)?;

    let pos_bytes = position.to_le_bytes();
    let speed_bytes = speed.to_le_bytes();

    let mut params = [0u8; 7];
    params[0] = registers::TARGET_POSITION;
    params[1] = pos_bytes[0];
    params[2] = pos_bytes[1];
    params[3] = 0; // running time low
    params[4] = 0; // running time high
    params[5] = speed_bytes[0];
    params[6] = speed_bytes[1];

    self.send_only(id, Instruction::Write, &params)
  }

  // -----------------------------------------------------------------------
  // Torque control
  // -----------------------------------------------------------------------

  pub fn set_torque(&self, id: u8, enabled: bool) -> Result<()> {
    let val = if enabled {
      TorqueMode::On as u8
    } else {
      TorqueMode::Off as u8
    };
    self.write_register_u8(id, registers::TORQUE_SWITCH, val)
  }

  pub fn set_torque_mode(&self, id: u8, mode: TorqueMode) -> Result<()> {
    self.write_register_u8(id, registers::TORQUE_SWITCH, mode as u8)
  }

  // -----------------------------------------------------------------------
  // Mode configuration
  // -----------------------------------------------------------------------

  pub fn set_mode(&self, id: u8, mode: OperationMode) -> Result<()> {
    self.unlock_eprom(id)?;
    self.write_register_u8(id, registers::OPERATION_MODE, mode as u8)?;
    self.lock_eprom(id)
  }

  // -----------------------------------------------------------------------
  // Feedback
  // -----------------------------------------------------------------------

  pub fn read_position(&self, id: u8) -> Result<i16> {
    self.read_i16_register(id, registers::CURRENT_POSITION)
  }

  pub fn read_speed(&self, id: u8) -> Result<i16> {
    self.read_i16_register(id, registers::CURRENT_SPEED)
  }

  pub fn read_load(&self, id: u8) -> Result<i16> {
    self.read_i16_register(id, registers::CURRENT_LOAD)
  }

  pub fn read_voltage(&self, id: u8) -> Result<u8> {
    self.read_u8_register(id, registers::CURRENT_VOLTAGE)
  }

  pub fn read_temperature(&self, id: u8) -> Result<u8> {
    self.read_u8_register(id, registers::CURRENT_TEMPERATURE)
  }

  pub fn read_current(&self, id: u8) -> Result<i16> {
    self.read_i16_register(id, registers::CURRENT_CURRENT)
  }

  pub fn is_moving(&self, id: u8) -> Result<bool> {
    Ok(self.read_u8_register(id, registers::MOVE_FLAG)? != 0)
  }

  pub fn read_status(&self, id: u8) -> Result<StatusFlags> {
    let val = self.read_u8_register(id, registers::SERVO_STATUS)?;
    Ok(StatusFlags::from_byte(val))
  }

  /// Read a bulk feedback snapshot (position, speed, load, voltage,
  /// temperature) in a single read transaction.
  pub fn read_feedback(&self, id: u8) -> Result<ServoFeedback> {
    // Registers 0x38–0x3F are contiguous: position(2), speed(2), load(2),
    // voltage(1), temperature(1) = 8 bytes total.
    let resp = self.read_register(id, registers::CURRENT_POSITION, 8)?;
    if resp.error != 0 {
      return Err(Error::ResponseError(resp.error));
    }
    if resp.params_len < 8 {
      return Err(Error::PacketTooShort);
    }
    let p = &resp.params[..resp.params_len];
    Ok(ServoFeedback {
      position: le_to_i16(&p[0..2]),
      speed: le_to_i16(&p[2..4]),
      load: le_to_i16(&p[4..6]),
      voltage: p[6],
      temperature: p[7],
    })
  }
}
