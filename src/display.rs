#![deny(clippy::large_stack_frames)]

use core::{
    fmt,
    ops::{Deref, DerefMut, Range},
};

use embedded_graphics::{
    draw_target::DrawTarget,
    mono_font::{MonoTextStyle, ascii::FONT_6X10},
    pixelcolor::Rgb565,
    prelude::*,
    text::{Baseline, Text},
};
use embedded_hal_bus::spi::{ExclusiveDevice, NoDelay};
use esp_hal::{
    Blocking,
    delay::Delay,
    gpio::{Level, Output, OutputConfig},
    peripherals::{GPIO2, GPIO4, GPIO12, GPIO13, GPIO14, GPIO15, GPIO21, SPI2},
    spi::{
        Mode as SpiMode,
        master::{Config as SpiConfig, Spi},
    },
    time::Rate,
};
use mipidsi::{
    Builder,
    interface::SpiInterface,
    models::{ILI9341Rgb565, Model},
    options::{ColorOrder, Orientation, Rotation},
};
use static_cell::StaticCell;
use touchscreen::xpt2046_screen::Xpt2046Screen;

use crate::touch::{TouchSpiDeviceType, Touchscreen};

type DisplayType<'a> = mipidsi::Display<
    SpiInterface<'a, ExclusiveDevice<Spi<'a, Blocking>, Output<'a>, NoDelay>, Output<'a>>,
    ILI9341Rgb565,
    Output<'a>,
>;
type Xpt2046ScreenType<'a> =
    Xpt2046Screen<TouchSpiDeviceType<'a>, DisplayType<'a>, fn((u16, u16)) -> Option<(i32, i32)>>;

static DISPLAY_BUFFER: StaticCell<[u8; 512]> = StaticCell::new();

pub const DISPLAY_WIDTH: u16 = ILI9341Rgb565::FRAMEBUFFER_SIZE.1;
pub const DISPLAY_HEIGHT: u16 = ILI9341Rgb565::FRAMEBUFFER_SIZE.0;
pub const CENTER: Point = Point::new((DISPLAY_WIDTH / 2) as i32, (DISPLAY_HEIGHT / 2) as i32);

pub struct Peripherals {
    pub spi2: SPI2<'static>,
    pub dc: GPIO2<'static>,
    pub rst: GPIO4<'static>,
    pub miso: GPIO12<'static>,
    pub mosi: GPIO13<'static>,
    pub sclk: GPIO14<'static>,
    pub cs: GPIO15<'static>,
    pub bl: GPIO21<'static>,
}

pub struct Display<'a> {
    display: Xpt2046ScreenType<'a>,
}

impl<'a> Display<'a> {
    #[allow(clippy::large_stack_frames)]
    pub fn new(peripherals: Peripherals, touchscreen: Touchscreen<'a>) -> Self {
        let display_buffer = DISPLAY_BUFFER.init([0u8; 512]);
        let spi = Spi::new(
            peripherals.spi2,
            SpiConfig::default()
                .with_frequency(Rate::from_mhz(40))
                .with_mode(SpiMode::_0),
        )
        .expect("display SPI")
        .with_sck(peripherals.sclk)
        .with_mosi(peripherals.mosi)
        .with_miso(peripherals.miso);

        let dc = Output::new(peripherals.dc, Level::Low, OutputConfig::default());
        let cs = Output::new(peripherals.cs, Level::Low, OutputConfig::default());
        let mut rst = Output::new(peripherals.rst, Level::Low, OutputConfig::default());
        rst.set_high();

        let spi_dev = ExclusiveDevice::new_no_delay(spi, cs).expect("infallible");
        let interface = SpiInterface::new(spi_dev, dc, display_buffer);

        let mut display = Builder::new(ILI9341Rgb565, interface)
            .reset_pin(rst)
            .display_size(
                ILI9341Rgb565::FRAMEBUFFER_SIZE.0,
                ILI9341Rgb565::FRAMEBUFFER_SIZE.1,
            )
            .color_order(ColorOrder::Bgr)
            .orientation(
                Orientation::new()
                    .rotate(Rotation::Deg270)
                    .flip_horizontal(),
            )
            .init(&mut Delay::new())
            .expect("display builder init");

        let _backlight = Output::new(peripherals.bl, Level::High, OutputConfig::default());
        display.clear(Rgb565::BLACK).expect("display clear");

        Self {
            display: Xpt2046Screen::new(display, touchscreen.0, calibration),
        }
    }

    pub fn message(&mut self, args: fmt::Arguments) -> ! {
        let mut buf = [0u8; 256];
        let message = format_no_std::show(&mut buf, args).unwrap();
        log::error!("{message}");
        self.display.clear(Rgb565::BLACK).unwrap();
        let style = MonoTextStyle::new(&FONT_6X10, Rgb565::WHITE);
        Text::with_baseline(message, Point::default(), style, Baseline::Top)
            .draw(&mut self.display)
            .unwrap();

        let delay = Delay::new();
        loop {
            delay.delay_millis(5000);
        }
    }
}

// https://docs.rs/map-range/latest/map_range/trait.MapRange.html
fn map_range(value: u16, from: &Range<u16>, to: &Range<u16>) -> u32 {
    to.start as u32
        + ((value - from.start) as u32 * (to.end - to.start) as u32)
            / (from.end - from.start) as u32
}

const FROM_RANGE_X: Range<u16> = 0..4095;
const TO_RANGE_X: Range<u16> = 0..DISPLAY_WIDTH;
const FROM_RANGE_Y: Range<u16> = 0..3850;
const TO_RANGE_Y: Range<u16> = 0..DISPLAY_HEIGHT;

pub fn calibration((x, y): (u16, u16)) -> Option<(i32, i32)> {
    if !FROM_RANGE_X.contains(&x) || !FROM_RANGE_Y.contains(&y) {
        return None;
    }
    Some((
        map_range(x, &FROM_RANGE_X, &TO_RANGE_X) as i32,
        map_range(y, &FROM_RANGE_Y, &TO_RANGE_Y) as i32,
    ))
}

impl<'a> Deref for Display<'a> {
    type Target = Xpt2046ScreenType<'a>;

    fn deref(&self) -> &Self::Target {
        &self.display
    }
}

impl<'a> DerefMut for Display<'a> {
    fn deref_mut(&mut self) -> &mut Self::Target {
        &mut self.display
    }
}
