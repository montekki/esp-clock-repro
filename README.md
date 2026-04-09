# esp-clock-repro

Minimal ESP32-C6 repro for reading `Clocks::get().apb_clock`.

This repo is meant to isolate the clock-reporting difference we observed between:
- released `esp-hal 1.0.0`
- the older `swarm` ESP stack pinned at `e27a8d262359a094af9449b1bbae3d8278c16d5b`

## Released path

Default `Cargo.toml` uses released crates:
- `esp-hal = 1.0.0`
- `esp-backtrace = 0.18.1`
- `esp-println = 0.16.1`
- `esp-alloc = 0.9.0`
- `esp-bootloader-esp-idf = 0.4.0`

Command:

```bash
cargo +nightly run-c6
```

Expected device output:

```text
INFO - Init esp-clock-repro
INFO - apb_clock_hz=80000000
INFO - apb_clock_mhz=80
```

## Old pinned swarm path

To reproduce the old `swarm` stack, uncomment the `[patch.crates-io]` block in `Cargo.toml`.

Important: patching only `esp-hal`, `esp-backtrace`, `esp-println`, and `esp-alloc` is not enough.
You must also patch `esp-bootloader-esp-idf` to the same git revision, otherwise Cargo will fail with a duplicate `links = "esp_rom_sys"` provider conflict.

Required patch block:

```toml
[patch.crates-io]
esp-alloc = { git = "https://github.com/esp-rs/esp-hal.git", rev = "e27a8d262359a094af9449b1bbae3d8278c16d5b" }
esp-backtrace = { git = "https://github.com/esp-rs/esp-hal.git", rev = "e27a8d262359a094af9449b1bbae3d8278c16d5b" }
esp-hal = { git = "https://github.com/esp-rs/esp-hal.git", rev = "e27a8d262359a094af9449b1bbae3d8278c16d5b" }
esp-println = { git = "https://github.com/esp-rs/esp-hal.git", rev = "e27a8d262359a094af9449b1bbae3d8278c16d5b" }
esp-bootloader-esp-idf = { git = "https://github.com/esp-rs/esp-hal.git", rev = "e27a8d262359a094af9449b1bbae3d8278c16d5b" }
```

Then run the same command:

```bash
cargo +nightly run-c6
```

Expected device output on the pinned old path:

```text
INFO - Init esp-clock-repro
INFO - apb_clock_hz=40000000
INFO - apb_clock_mhz=40
```

## Why this repro exists

On the ESP32-C6 board used during investigation:
- released `esp-hal 1.0.0` reports `apb_clock = 80 MHz`
- the old `swarm` pin reports `apb_clock = 40 MHz`

That difference was enough to break WS2812/RMT timing when code derived pulse widths from `Clocks::get().apb_clock`.
