use crate::packet::{Error, InstructionPacket, ResponsePacket};

pub trait Driver {
  fn write_packet(&self, packet: InstructionPacket) -> Result<(), Error>;
  fn read_packet(&self) -> Result<ResponsePacket, Error>;
}
