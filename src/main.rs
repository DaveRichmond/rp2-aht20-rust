#![no_std]
#![no_main]

use defmt::info;
use embassy_executor::Spawner;
use embassy_rp::{
    bind_interrupts,
    i2c::{Config as I2CConfig, I2c, InterruptHandler as I2CInterruptHandler},
    peripherals::I2C1,
};
use embassy_time::{Delay, Duration, Timer};
use embedded_aht20::{Aht20, DEFAULT_I2C_ADDRESS};
use {defmt_rtt as _, panic_probe as _};

bind_interrupts!(struct Irqs {
    I2C1_IRQ => I2CInterruptHandler<I2C1>;
});
#[embassy_executor::main]
async fn main(_spawner: Spawner) -> ! {
    let p = embassy_rp::init(Default::default());

    info!("Init I2C");

    let i2c_sda = p.PIN_10;
    let i2c_scl = p.PIN_11;
    let mut i2c_config = I2CConfig::default();
    i2c_config.frequency = 400_000;
    let i2c = I2c::new_async(p.I2C1, i2c_scl, i2c_sda, Irqs, i2c_config);

    let mut sensor = Aht20::new(i2c, DEFAULT_I2C_ADDRESS, Delay).await.unwrap();

    info!("AHT Sensor: {:#?}", DEFAULT_I2C_ADDRESS);

    loop {
        let mesaurement = sensor.measure().await.unwrap();
        let now = embassy_time::Instant::now();
        let temperature = mesaurement.temperature.celsius();
        let humidity = mesaurement.absolute_humidity();

        defmt::info!(
            "[{:#?}] Temperature: {:#?}, Humidity: {:#?}",
            now,
            temperature,
            humidity
        );
        Timer::after(Duration::from_millis(100)).await;
    }
}
