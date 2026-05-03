use core::fmt;

pub const HEADER: [u8; 2] = [0xFF, 0xFF];
pub const BROADCAST_ID: u8 = 0xFE;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[repr(u8)]
pub enum Instruction {
  Ping = 0x01,
  Read = 0x02,
  Write = 0x03,
  RegWrite = 0x04,
  Action = 0x05,
  Reset = 0x06,
  SyncWrite = 0x83,
}

fn checksum(id: u8, length: u8, body: &[u8]) -> u8 {
  let mut sum: u8 = id.wrapping_add(length);
  for &b in body {
    sum = sum.wrapping_add(b);
  }
  !sum
}

#[derive(Debug)]
pub struct InstructionPacket<'a> {
  pub id: u8,
  pub instruction: Instruction,
  pub params: &'a [u8],
}

impl<'a> InstructionPacket<'a> {
  pub fn packet_size(&self) -> usize {
    // header(2) + id + length + instruction + params + checksum
    2 + 1 + 1 + 1 + self.params.len() + 1
  }

  pub fn to_bytes(&self, buf: &mut [u8]) -> Result<usize, Error> {
    let params_len = self.params.len();

    let length = (params_len + 2) as u8;
    let packet_size = self.packet_size();

    if buf.len() < packet_size {
      return Err(Error::BufferTooSmall);
    }

    buf[0] = HEADER[0];
    buf[1] = HEADER[1];
    buf[2] = self.id;
    buf[3] = (params_len + 2) as u8;
    buf[4] = self.instruction as u8;
    buf[5..5 + params_len].copy_from_slice(self.params);
    buf[5 + params_len] = checksum(self.id, length, &buf[4..5 + params_len]);

    Ok(packet_size)
  }
}

impl<'a> TryFrom<InstructionPacket<'a>> for Vec<u8> {
  type Error = Error;
  fn try_from(value: InstructionPacket<'a>) -> Result<Self, Self::Error> {
    let mut buf = vec![0u8; value.packet_size()];
    value.to_bytes(&mut buf)?;
    Ok(buf)
  }
}

#[derive(Debug, PartialEq)]
pub struct ResponsePacket {
  pub id: u8,
  pub error: u8,
  pub params: [u8; 64],
  pub params_len: usize,
}

#[derive(Debug)]
pub enum Error {
  BufferTooSmall,
  InvalidHeader,
  ChecksumMismatch { expected: u8, actual: u8 },
  PacketTooShort,
  ResponseError(u8),
  Timeout,
  Io(String),
}

impl fmt::Display for Error {
  fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
    match self {
      Self::BufferTooSmall => write!(f, "buffer too small for packet"),
      Self::InvalidHeader => write!(f, "invalid packet header"),
      Self::ChecksumMismatch { expected, actual } => {
        write!(
          f,
          "checksum mismatch: expected 0x{expected:02X}, got 0x{actual:02X}"
        )
      }
      Self::PacketTooShort => write!(f, "packet too short"),
      Self::ResponseError(e) => write!(f, "servo response error: 0x{e:02X}"),
      Self::Timeout => write!(f, "response timeout"),
      Self::Io(msg) => write!(f, "I/O error: {msg}"),
    }
  }
}

impl<'a> TryFrom<&'a [u8]> for ResponsePacket {
  type Error = Error;
  fn try_from(data: &'a [u8]) -> Result<Self, Self::Error> {
    if data.len() < 6 {
      return Err(Error::PacketTooShort);
    }
    if data[0] != HEADER[0] || data[1] != HEADER[1] {
      return Err(Error::InvalidHeader);
    }

    let id = data[2];
    let length = data[3] as usize;
    let expected_total = 4 + length; // header(2) + id(1) + length(1) + length-bytes

    if data.len() < expected_total {
      return Err(Error::PacketTooShort);
    }

    let error_byte = data[4];
    let param_count = length.saturating_sub(2); // length includes error + checksum
    let params_start = 5;
    let params_end = params_start + param_count;
    let cs_index = params_end;

    let expected_cs = checksum(id, length as u8, &data[4..params_end]);
    let actual_cs = data[cs_index];

    if expected_cs != actual_cs {
      return Err(Error::ChecksumMismatch {
        expected: expected_cs,
        actual: actual_cs,
      });
    }

    let mut params = [0u8; 64];
    let copy_len = param_count.min(64);
    params[..copy_len].copy_from_slice(&data[params_start..params_start + copy_len]);

    Ok(ResponsePacket {
      id,
      error: error_byte,
      params,
      params_len: copy_len,
    })
  }
}

#[cfg(test)]
mod tests {
  use super::*;

  #[test]
  fn packet_to_bytes_test() {
    let packet = InstructionPacket {
      id: 1,
      instruction: Instruction::Ping,
      params: &[],
    };

    let bytes: Vec<u8> = packet.try_into().unwrap();

    assert_eq!("[FF, FF, 1, 2, 1, FB]", format!("{:0X?}", bytes))
  }

  #[test]
  fn bytes_to_packet_test() {
    let bytes = [0xFF, 0xFF, 0x01, 0x02, 0x00, 0xFC];

    let packet: ResponsePacket = bytes.as_ref().try_into().unwrap();

    assert_eq!(
      ResponsePacket {
        id: 1,
        error: 0,
        params: [0u8; 64],
        params_len: 0
      },
      packet
    );
  }
}
