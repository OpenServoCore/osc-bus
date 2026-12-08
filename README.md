# osc-bus

[![CI](https://github.com/OpenServoCore/osc-bus/actions/workflows/ci.yml/badge.svg)](https://github.com/OpenServoCore/osc-bus/actions/workflows/ci.yml)
[![License: MIT OR Apache-2.0](https://img.shields.io/badge/license-MIT%20OR%20Apache--2.0-blue)](#license)

osc-bus is a command line tool that operates a bus of [OpenServoCore](https://github.com/OpenServoCore) servos from a computer. It works through an osc-adapter. The osc-adapter is the USB adapter that drives the servo bus.

A bus of smart servos needs setup and upkeep from a computer before and between the runs of the robot it drives. The servos speak the OSC protocol on the bus. osc-bus does this work over that protocol, with one command for each job.

## Highlights

- Finds every servo on the bus by its UID, at any of the four bus rates (0.5, 1, 2 and 3 Mbit/s).
- Gives ids, moves a fleet to a new bus rate, and finds servos again at an unknown rate or id.
- Updates the firmware of a whole fleet in one session, through the tinyboot bootloader of the servos.
- Reads and writes registers by name, so a user types `goal_position` and not an address. Dumps the whole control table, with each register decoded.
- osc-bus does not identify or tune a servo. [osc-ident](https://github.com/OpenServoCore/osc-ident) does that.

## Getting started

osc-bus needs an osc-adapter on a USB port and servos with OpenServoCore firmware on its bus. The adapter is a WCH-LinkE that runs the [osc-adapter-ch32](https://github.com/OpenServoCore/osc-adapter-ch32) firmware. The [adapter README](https://github.com/OpenServoCore/osc-adapter-ch32/blob/main/boards/osc-adapter-wchlinke/README.md) tells how to flash it and wire the bus.

osc-bus speaks version 1 of the adapter protocol. On an adapter whose firmware speaks another version, every command stops with a message to update the adapter, except `osc-bus bootloader`, which hands any adapter to its bootloader for that update.

Install osc-bus with stable Rust:

```sh
cargo install --git https://github.com/OpenServoCore/osc-bus
```

Then find the servos and look at one of them. Factory-fresh servos all share one id. On a new bus, `osc-bus assign <uid> <id>` first gives each servo its own id.

```sh
osc-bus discover          # every servo on the bus, with its id and UID
osc-bus --id 1 status     # identity, health and stored state of servo 1
osc-bus --id 1 dump       # the whole control table, one decoded line per register
osc-bus --id 1 get goal_position
```

`osc-bus --help` lists every command, and `osc-bus <command> --help` describes one.

## Concepts

**The bus rate and the servo id.** Every command finds the bus rate by itself unless `--baud` gives it. Commands that address one servo take `--id`, which is 1 by default. Group commands take a list of ids with `--ids`.

**More than one adapter.** Every command uses the first adapter that it finds. On a computer with more than one adapter, for example a robot with two buses, `osc-bus adapters` lists each adapter with its USB serial number, and `--adapter <serial>` picks the adapter that a command uses.

**Changes are volatile until saved.** A new id from `assign`, a new bus rate from `baud`, a value from `set` or `write`, and a new response deadline last until the servo reboots. `osc-bus save` stores the configuration and the profiles on the servo. The torque of the servo must be off for a save. `osc-bus factory` erases the configuration that the servo stored. `osc-bus recover` reports what a servo has stored. It can also restore a saved table.

**Register names come from a descriptor.** osc-bus has the descriptor of the newest table layout of [osc-servo-abi](https://github.com/OpenServoCore/osc-servo-abi) built in. It picks the descriptor by the model and firmware version that the servo reports. More descriptor files go in `~/.config/osc/descriptors/`, or in `$OSC_CONFIG_DIR/descriptors/` when that variable is set. A file with the same model and layout version as the built-in one replaces it.

**Firmware updates.** `osc-bus flash <image.bin> --rate <bps>` installs one image on every servo of a fleet of one board type, in one session, and resets the servos at the end. The image is a raw `.bin` that objcopy makes from the ELF. A board with no app yet, or one whose install failed, takes the step-by-step path under `osc-bus boot`. `osc-bus boot --help` gives the procedure.

**Lost servos.** A servo at an unknown rate or a forgotten id can be found again. `osc-bus rescue` sends the rescue pulse and then lists the servos. The rescue pulse brings every servo to 0.5 Mbit/s. `--set-baud` moves them back to a rate, and `--save` stores that rate.

## Further reading

- [osc-client](https://github.com/OpenServoCore/osc-client): the library that osc-bus is built on, for programs that drive the bus themselves.
- [The OSC protocol specification](https://github.com/OpenServoCore/osc-protocol/blob/main/docs/specification.md): the frames, the management plane (discovery, rescue, SAVE, firmware update) and the timing rules.
- [The OSC adapter protocol specification](https://github.com/OpenServoCore/osc-adapter-protocol/blob/main/docs/specification.md): how a host talks to the osc-adapter over USB.
- [Descriptors](https://github.com/OpenServoCore/osc-servo-abi/blob/main/docs/descriptors.md): what a descriptor file holds and how to write one.

## Contributing

There is no separate contributing guide. CI runs these checks on every pull request, with nightly Rust:

```sh
cargo fmt --all -- --check
cargo clippy --tests -- -D warnings
cargo build
cargo test
```

The tests need no hardware.

## License

osc-bus is licensed under either the [Apache License, Version 2.0](LICENSE-APACHE) or the [MIT license](LICENSE-MIT) at your option.
