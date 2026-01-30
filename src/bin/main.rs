#![no_std]
#![no_main]
#![deny(
    clippy::mem_forget,
    reason = "mem::forget is generally not safe to do with esp_hal types, especially those \
    holding buffers for the duration of a data transfer."
)]
#![deny(clippy::large_stack_frames)]

use bevy::prelude::*;
use embassy_executor::Spawner;
use esp_backtrace as _;
use esp_hal::clock::CpuClock;
use esp_hal::timer::timg::TimerGroup;
use log::info;

extern crate alloc;

// This creates a default app-descriptor required by the esp-idf bootloader.
// For more information see: <https://docs.espressif.com/projects/esp-idf/en/stable/esp32/api-reference/system/app_image_format.html#application-description>
esp_bootloader_esp_idf::esp_app_desc!();

#[allow(
    clippy::large_stack_frames,
    reason = "it's not unusual to allocate larger buffers etc. in main"
)]
#[esp_rtos::main]
async fn main(spawner: Spawner) -> ! {
    // generator version: 1.2.0

    esp_println::logger::init_logger_from_env();

    let config = esp_hal::Config::default().with_cpu_clock(CpuClock::max());
    let peripherals = esp_hal::init(config);

    esp_alloc::heap_allocator!(#[esp_hal::ram(reclaimed)] size: 98768);

    let timg0 = TimerGroup::new(peripherals.TIMG0);
    esp_rtos::start(timg0.timer0);

    info!("Embassy initialized!");

    let touchscreen = cyd_bevy_life::touch::Touchscreen::new(cyd_bevy_life::touch::Peripherals {
        spi3: peripherals.SPI3,
        sclk: peripherals.GPIO25,
        mosi: peripherals.GPIO32,
        cs: peripherals.GPIO33,
        miso: peripherals.GPIO39,
    });
    let display = cyd_bevy_life::display::Display::new(
        cyd_bevy_life::display::Peripherals {
            spi2: peripherals.SPI2,
            dc: peripherals.GPIO2,
            rst: peripherals.GPIO4,
            miso: peripherals.GPIO12,
            mosi: peripherals.GPIO13,
            sclk: peripherals.GPIO14,
            cs: peripherals.GPIO15,
            bl: peripherals.GPIO21,
        },
        touchscreen,
    );

    // TODO: Spawn some tasks
    let _ = spawner;

    let mut app = App::new();
    app.insert_non_send_resource(display)
        .add_plugins(cyd_bevy_life::plugin::app::plugin);
    cyd_bevy_life::runner::run(app, 30).await

    // for inspiration have a look at the examples at https://github.com/esp-rs/esp-hal/tree/esp-hal-v~1.0/examples
}
