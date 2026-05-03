use core::time::Duration;
use esp_idf_hal::{
  delay::{Delay, TickType},
  gpio::{AnyIOPin, InputPin, Output, OutputPin, PinDriver},
  uart::{self, Uart, UartDriver},
  units::FromValueType,
};
use st3215_rs::{
  driver::Driver,
  packet::{self, Error},
};
use std::sync::{Arc, Mutex};

type Result<T> = core::result::Result<T, Error>;

pub struct HalfDuplexDriver<'d> {
  uart: UartDriver<'d>,
  cts: Arc<Mutex<PinDriver<'d, Output>>>,
}

impl<'d> HalfDuplexDriver<'d> {
  pub fn new<U: Uart + 'd>(
    uart_peripheral: U,
    tx_pin: impl OutputPin + 'd,
    rx_pin: impl InputPin + 'd,
    cts: impl OutputPin + 'd,
  ) -> Result<Self> {
    let config = uart::config::Config::default().baudrate(1.MHz().into());

    let uart = UartDriver::new(
      uart_peripheral,
      tx_pin,
      rx_pin,
      Option::<AnyIOPin>::None,
      Option::<AnyIOPin>::None,
      &config,
    )
    .map_err(|e| Error::Io(format!("{e:?}")))?;

    let mut cts = PinDriver::output(cts).map_err(|e| Error::Io(format!("{e:?}")))?;

    cts.set_low().map_err(|e| Error::Io(format!("{e:?}")))?;

    Ok(Self {
      uart,
      cts: Arc::new(Mutex::new(cts)),
    })
  }

  fn read_exact(&self, buf: &mut [u8], timeout: u32) -> Result<()> {
    let mut offset = 0;
    while offset < buf.len() {
      let n = self
        .uart
        .read(&mut buf[offset..], timeout)
        .map_err(|_| Error::Timeout)?;
      if n == 0 {
        return Err(Error::Timeout);
      }
      offset += n;
    }
    Ok(())
  }
}

impl<'a> Driver for HalfDuplexDriver<'a> {
  fn write_packet(&self, packet: packet::InstructionPacket) -> Result<()> {
    self
      .uart
      .clear_rx()
      .map_err(|e| Error::Io(format!("{e:?}")))?;

    let delay = Delay::new_default();
    let delay_us: u32 = 20 + (packet.params.len() * 20) as u32;

    let data: Vec<u8> = packet.try_into()?;

    let mut cts = self.cts.lock().unwrap();

    let _ = cts.set_high();
    delay.delay_us(10);

    self
      .uart
      .write(&data)
      .map_err(|e| Error::Io(format!("{e:?}")))?;

    delay.delay_us(delay_us);
    let _ = cts.set_low();

    let tx_timeout = TickType::from(Duration::from_millis(50)).ticks();
    self
      .uart
      .wait_tx_done(tx_timeout)
      .map_err(|e| Error::Io(format!("{e:?}")))?;

    let mut read_echo = vec![0u8; data.len()];
    self.read_exact(&mut read_echo, 100)?;

    Ok(())
  }

  fn read_packet(&self) -> Result<packet::ResponsePacket> {
    let timeout = TickType::from(Duration::from_millis(100)).ticks();

    // Read header bytes. We look for two consecutive 0xFF bytes.
    let mut header_buf = [0u8; 1];
    let mut header_count = 0u8;

    loop {
      let n = self
        .uart
        .read(&mut header_buf, timeout)
        .map_err(|_| Error::Timeout)?;

      if n == 0 {
        return Err(Error::Timeout);
      }

      if header_buf[0] == 0xFF {
        header_count += 1;
        if header_count >= 2 {
          break;
        }
      } else {
        header_count = 0;
      }
    }

    // Read ID and length.
    let mut meta = [0u8; 2];
    self.read_exact(&mut meta, timeout)?;

    let id = meta[0];
    let length = meta[1] as usize;

    if length < 2 || length > 64 {
      return Err(Error::PacketTooShort);
    }

    let mut body = [0u8; 66]; // TODO: Change this to specific
    self.read_exact(&mut body[..length], timeout)?;

    // Reconstruct the full packet for parsing.
    let total = 4 + length;
    let mut full = [0u8; 128]; // TODO: Be presice
    full[0] = 0xFF;
    full[1] = 0xFF;
    full[2] = id;
    full[3] = length as u8;
    full[4..4 + length].copy_from_slice(&body[..length]);

    (&full[..total]).try_into()
  }
}
