#![no_std]
#![no_main]

use core::hint::spin_loop;

use esp_alloc as _;
use esp_backtrace as _;
use esp_hal::clock::Clocks;
use esp_hal::main;

esp_bootloader_esp_idf::esp_app_desc!();

#[main]
fn main() -> ! {
    esp_alloc::heap_allocator!(size: 64 * 1024);

    esp_println::logger::init_logger_from_env();
    log::info!("Init esp-clock-repro");

    let _peripherals = esp_hal::init(esp_hal::Config::default());
    let clocks = Clocks::get();

    log::info!("apb_clock_hz={}", clocks.apb_clock.as_hz());
    log::info!("apb_clock_mhz={}", clocks.apb_clock.as_mhz());

    loop {
        spin_loop();
    }
}
