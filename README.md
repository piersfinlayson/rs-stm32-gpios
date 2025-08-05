# stm32-gpios

An example embedded Rust project for the STM32 which uses:

- an output GPIO to toggle an LED
- input GPIOs along with interrupts to detet jumpers opening/closing
- defmt logging
- probe-rs for programming.

To run this project you need the following installed:

- thumbv7em-none-eabi target
- `probe-rs`

You also need:

- an STM32 board
- a USB debug probe.

Connect the USB debug probe to the STM32 board and your computer.

If you are not using an STM32F411RET6 based board, modify:

- the runner in [`.cargo/config.toml`](.cargo/config.toml) to use the correct chip type
- the `embassy-stm32` feature in [`Cargo.toml`](Cargo.toml) to use the correct chip type

You may also wish to modify the pin numbers in [`src/main.rs`](src/main.rs) to match your board's GPIOs.

To build, flash and connect to logging:

```bash
cargo run
```
