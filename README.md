# ST3215 Servo Driver

This is a rust implementation of a driver for controlling [ST3215](https://www.waveshare.com/wiki/ST3215_Servo) based
servos.

This crate is designed as two parts:

There is a core controller implementation which provides a chip agnostic implementation of the ST3215 protocol and
accepts a driver implementation. This is provided as the crate **[st3215-rs](./crates/st3215/)**.

Then there are driver implementations which are responsible for reading and writing the raw bytes to the servo,
typically over UART.

These driver implementations may be chip/framework specific, and a reference implementation is provided for `esp-idf-rs`
based MCUs. This can be found in the **[st3215-rs-idf](./crates/drivers/esp-idf/)** crate.
