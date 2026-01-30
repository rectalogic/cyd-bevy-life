use embedded_hal_bus::spi::{ExclusiveDevice, NoDelay};
use esp_hal::{
    Blocking,
    gpio::{Level, Output, OutputConfig},
    peripherals::{GPIO25, GPIO32, GPIO33, GPIO39, SPI3},
    spi::{
        Mode as SpiMode,
        master::{Config as SpiConfig, Spi},
    },
    time::Rate,
};

pub type TouchSpiDeviceType<'a> = ExclusiveDevice<Spi<'a, Blocking>, Output<'a>, NoDelay>;

pub struct Peripherals {
    pub spi3: SPI3<'static>,
    pub sclk: GPIO25<'static>,
    pub mosi: GPIO32<'static>,
    pub cs: GPIO33<'static>,
    pub miso: GPIO39<'static>,
}

pub struct Touchscreen<'a>(pub TouchSpiDeviceType<'a>);

impl<'a> Touchscreen<'a> {
    pub fn new(peripherals: Peripherals) -> Self {
        let spi = Spi::new(
            peripherals.spi3,
            SpiConfig::default()
                .with_frequency(Rate::from_mhz(2))
                .with_mode(SpiMode::_0),
        )
        .expect("touch SPI")
        .with_sck(peripherals.sclk)
        .with_mosi(peripherals.mosi)
        .with_miso(peripherals.miso);

        let cs = Output::new(peripherals.cs, Level::Low, OutputConfig::default());
        let spi_device = ExclusiveDevice::new_no_delay(spi, cs).expect("infallible");
        Self(spi_device)
    }
}
