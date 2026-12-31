//! Cycle the ESP32-C3-Zero's onboard WS2812 through the rainbow.

#![no_std]
#![no_main]
#![deny(
    clippy::mem_forget,
    reason = "mem::forget is generally not safe to do with esp_hal types, especially those \
    holding buffers for the duration of a data transfer."
)]
#![allow(
    renamed_and_removed_lints,
    reason = "nightly clippy renamed `large_stack_frames` to `large_unopt_stack_frames`; the old name works on both"
)]
#![deny(clippy::large_stack_frames)]

use embassy_executor::Spawner;
use embassy_time::Timer;
use esp_hal::{rmt::Rmt, time::Rate, timer::timg::TimerGroup};
use esp_hal_smartled::{RmtSmartLeds, WS2812_TIMING, buffer_size, color_order};
use panic_rtt_target as _;
use smart_leds::{
    RGB8, SmartLedsWriteAsync,
    hsv::{Hsv, hsv2rgb},
};

// Include the application metadata required by the ESP-IDF bootloader.
esp_bootloader_esp_idf::esp_app_desc!();

#[esp_rtos::main]
async fn main(_spawner: Spawner) -> ! {
    // Send panic reports to probe-rs over RTT.
    rtt_target::rtt_init_defmt!();
    let p = esp_hal::init(esp_hal::Config::default());

    // Give the scheduler a timer and a software interrupt to wake Embassy tasks.
    let timers = TimerGroup::new(p.TIMG0);
    esp_rtos::start(timers.timer0, p.FROM_CPU_INTR0);

    // RMT generates the pulses. The driver uses its clock rate to time each bit.
    let clock = Rate::from_mhz(80);
    let rmt = Rmt::new(p.RMT, clock).unwrap().into_async();

    // The Zero's single LED expects RGB bytes on GPIO10. Size its pulse buffer
    // at compile time so the driver needs no heap.
    const BUFFER_SIZE: usize = buffer_size::<RGB8>(1);
    let mut led = RmtSmartLeds::<BUFFER_SIZE, _, RGB8, color_order::Rgb>::new(
        WS2812_TIMING,
        rmt.channel0,
        p.GPIO10,
        clock,
    )
    .unwrap();

    loop {
        // Vary only the hue, keeping saturation and brightness at maximum.
        // Hue 255 repeats the red at hue 0, so we skip it.
        for hue in 0..255 {
            let color = hsv2rgb(Hsv {
                hue,
                sat: 255,
                val: 255,
            });
            led.write([color]).await.unwrap();

            // The LED holds its color while we sleep. One sweep takes about 5 s.
            Timer::after_millis(20).await;
        }
    }
}
