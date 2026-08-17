#![no_std]
#![no_main]
#![deny(
    clippy::mem_forget,
    reason = "mem::forget is generally not safe to do with esp_hal types, especially those \
    holding buffers for the duration of a data transfer."
)]
#![deny(clippy::large_stack_frames)]

use core::cell::RefCell;

use defmt::info;
use embedded_graphics::pixelcolor::BinaryColor;
use embedded_hal_bus::i2c::RefCellDevice;
use esp_backtrace as _;
use esp_hal::clock::CpuClock;
use esp_hal::delay::Delay;
use esp_hal::i2c::master::{Config, I2c};
use esp_hal::main;
use esp_hal::time::{Duration, Instant, Rate};
use esp_println as _;

use crate::drawing::drawer::Drawer;
use crate::weather::day::{Day, Weather, WeatherDetail, WeatherDuration, new_24bit_str};
use ssd1306::{Ssd1306, prelude::*};

mod drawing;
mod weather;

use embedded_graphics::prelude::*;

esp_bootloader_esp_idf::esp_app_desc!(
    env!("CARGO_PKG_VERSION"),
    env!("CARGO_PKG_NAME"),
    esp_bootloader_esp_idf::BUILD_TIME,
    esp_bootloader_esp_idf::BUILD_DATE,
    esp_bootloader_esp_idf::ESP_IDF_COMPATIBLE_VERSION,
    esp_bootloader_esp_idf::MMU_PAGE_SIZE,
    0,
    u16::MAX,
    esp_bootloader_esp_idf::SECURE_VERSION
);

#[allow(
    clippy::large_stack_frames,
    reason = "it's not unusual to allocate larger buffers etc. in main"
)]
#[main]
fn main() -> ! {
    let config = esp_hal::Config::default().with_cpu_clock(CpuClock::max());
    let _peripherals = esp_hal::init(config);

    let i2c = I2c::new(
        _peripherals.I2C0,
        Config::default().with_frequency(Rate::from_khz(400)),
    )
    .expect("failed create i2c")
    .with_scl(_peripherals.GPIO22)
    .with_sda(_peripherals.GPIO21);

    let i2c_bus = RefCell::new(i2c);
    let display_i2c = RefCellDevice::new(&i2c_bus);
    let bme_i2c = RefCellDevice::new(&i2c_bus);

    let interface = ssd1306::I2CDisplayInterface::new(display_i2c);
    let mut display = Ssd1306::new(interface, DisplaySize128x64, DisplayRotation::Rotate0)
        .into_buffered_graphics_mode();

    display.init().expect("failed init to display");

    let mut bme280 = bme280::i2c::BME280::new(bme_i2c, weather::driver::ADDRESS);
    bme280
        .init(&mut Delay::new())
        .expect("failed init to bme280");

    let drawer = Drawer::new();

    let days: [Day; 3] = [
        Day {
            label: new_24bit_str("СГД"),
            weather: Weather::Sunny(WeatherDetail { duration: None }),
        },
        Day {
            label: new_24bit_str("ЗВТ"),
            weather: Weather::Rain(WeatherDetail {
                duration: Some(WeatherDuration {
                    start: 10 * 60,
                    end: 12 * 60,
                }),
            }),
        },
        Day {
            label: new_24bit_str("ПЗВТ"),
            weather: Weather::Snow(WeatherDetail {
                duration: Some(WeatherDuration {
                    start: 0,
                    end: 23 * 60,
                }),
            }),
        },
    ];

    loop {
        info!("hello1");
        display.clear(BinaryColor::Off).unwrap();

        let data = bme280
            .measure(&mut Delay::new())
            .expect("failed get measure");

        drawer.draw_weather(&mut display, data.temperature, &days);

        display.flush().unwrap();

        let delay_start = Instant::now();
        while delay_start.elapsed() < Duration::from_millis(1000) {}
    }
}
