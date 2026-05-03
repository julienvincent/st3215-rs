# st3215-rs-idf

This provides two a uart driver implementations for the st3215-rs servo controller.

### Full Duplex

This is a standard, full duplex implementation and expects your controller to be wired through control circuitry which
maps the controllers full-duplex onto the servos open-drain half-duplex data line.

You can find a reference schematic for this circuitry
[here](https://www.waveshare.com/w/upload/d/d3/Bus_servo_control_circuit.pdf) or alternatively you can purchase the
Waveshare [servo driver board](https://www.waveshare.com/servo-driver-with-esp32.htm).

### Half Duplex

This is kind of a hack implementation which I wrote for myself for testing out the servo before designing a proper
schematic and PCB for controlling it with full-duplex.

This uses a `cts` pin to break the controller tx line (from the servo data line) when not writing. This requires some
hand-tuned timing delays and is mostly just provided in case it is useful for anyone. Don't use this for a real
implementation.
