#![no_std]
#![no_main]

use embassy_stm32::{exti::ExtiInput, gpio::{Level, Output, Pull, Speed}};
use embassy_time::Timer;
use panic_probe as _;
use defmt_rtt as _;
use embassy_executor::{Spawner, main, task};
#[allow(unused_imports)]
use defmt::{debug, error, info, trace, warn};

#[main]
async fn main(spawner: Spawner) {
    let p = embassy_stm32::init(Default::default());

    info!("Starting stm32-gpios");

    let led_gpio = Output::new(p.PB15, Level::High, Speed::Medium);

    spawner.must_spawn(flash_led(led_gpio));

    let j1 = ExtiInput::new(p.PB0, p.EXTI0, Pull::Down);
    let j2 = ExtiInput::new(p.PB1, p.EXTI1, Pull::Down);
    let j4 = ExtiInput::new(p.PB2, p.EXTI2, Pull::Down);
    let j8 = ExtiInput::new(p.PB7, p.EXTI7, Pull::Down);
    let x1 = ExtiInput::new(p.PC14, p.EXTI14, Pull::Down);
    let x2 = ExtiInput::new(p.PC15, p.EXTI15, Pull::Down);

    spawner.must_spawn(jumper(j1, "J1"));
    spawner.must_spawn(jumper(j2, "J2"));
    spawner.must_spawn(jumper(j4, "J4"));
    spawner.must_spawn(jumper(j8, "J8"));
    spawner.must_spawn(jumper(x1, "X1"));
    spawner.must_spawn(jumper(x2, "X2"));
}

#[task(pool_size = 6)]
async fn jumper(mut pin: ExtiInput<'static>, name: &'static str) -> ! {
    let mut last_state = pin.is_high();

    loop {
        pin.wait_for_any_edge().await;
        let current_state = pin.is_high();

        if current_state != last_state {
            info!("{} changed: {}", name, if current_state { "high" } else { "low" });
        }
        last_state = current_state;
    }
}

#[task]
async fn flash_led(mut gpio: Output<'static>) -> ! {
    loop {
        gpio.set_high();
        Timer::after_millis(500).await;
        gpio.set_low();
        Timer::after_millis(500).await;
    }
}
