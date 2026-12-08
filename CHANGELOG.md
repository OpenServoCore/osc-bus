# Changelog

## 0.1.0 (unreleased)

The first release.

- The adapter commands: `info`, `rails`, `3v3` and `5v` for the target rails, and `bootloader`, which hands the adapter to the WCH bootloader, whatever adapter protocol version its firmware speaks.
- Version 1 of the OSC adapter protocol. Every command except `bootloader` refuses an adapter that speaks another version.
- Discovery and ids: `discover`, `enum` for one raw ENUM query, `assign`, and `rescue`, with `--set-baud` and `--save`.
- Bus settings: `baud` and `syntonize`. `baud` moves servos to a new rate. The servos change first, then the adapter follows, and then a ping to each servo shows which ones answer. `syntonize` sends CAL break trains and reads back the trim of each servo.
- The servo state: `save`, `factory`, `reboot` (also into the bootloader), `recover`, `ping`, `status` and `clear`.
- Register access by address: `read`, `write`, `gread`, `gwrite` and `commit`, with `--hold` and `--noreply`.
- Register access by name through a descriptor: `get`, `set` and `dump`. The newest descriptor of osc-servo-abi is built in. Descriptor files in `~/.config/osc/descriptors/` or `$OSC_CONFIG_DIR/descriptors/` add to it or replace it.
- Profile slots: `profile get` and `profile set`, which refuse a slot past the last one.
- Firmware update: `flash` for a fleet in one session, `boot` with `enter`, `check`, `list`, `flash` and `reset` for one step at a time, and `tb` for one raw tinyboot exchange. A `flash` that the adapter session stops prints the devices judged up to the stop before the error.
- `clapper`, which flashes the STAT lamp and prints the time of each flash.
- `--baud auto`, the default, finds the bus rate. `--deadline` sets the response deadline on the adapter and on each servo a command addresses.
- `info` prints the adapter's protocol version and crash record.
- `adapters` lists the adapters on USB with their serial numbers. `--adapter` picks one by its serial number; without it, every command uses the first adapter found.
