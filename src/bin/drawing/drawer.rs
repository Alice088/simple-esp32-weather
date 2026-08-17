use embedded_graphics::{
    draw_target::DrawTarget,
    mono_font::{MonoTextStyle, ascii::FONT_6X10},
    pixelcolor::BinaryColor,
    prelude::*,
    primitives::{PrimitiveStyle, Rectangle},
    text::Text,
};

use heapless::String;

use crate::weather::day::{Day, Weather};

pub struct Drawer;

impl Drawer {
    pub fn new() -> Self {
        Self {}
    }

    pub fn draw_weather<D>(&self, display: &mut D, temperature: f32, days: &[Day; 3])
    where
        D: DrawTarget<Color = BinaryColor>,
    {
        self.draw_temperature(display, temperature);

        for (index, day) in days.iter().enumerate() {
            self.draw_day(display, day, index);
        }
    }

    fn draw_temperature<D>(&self, display: &mut D, temperature: f32)
    where
        D: DrawTarget<Color = BinaryColor>,
    {
        let style = MonoTextStyle::new(&FONT_6X10, BinaryColor::On);

        let mut text: String<16> = String::new();
        let _ = core::fmt::write(&mut text, format_args!("{:.1} C", temperature));

        Text::new(&text, Point::new(10, 20), style)
            .draw(display)
            .ok();
    }

    fn draw_day<D>(&self, display: &mut D, day: &Day, index: usize)
    where
        D: DrawTarget<Color = BinaryColor>,
    {
        let y = 50 + (index as i32 * 30);

        let style = MonoTextStyle::new(&FONT_6X10, BinaryColor::On);

        Text::new(&day.label, Point::new(10, y), style)
            .draw(display)
            .ok();

        let icon = match &day.weather {
            Weather::Sunny(_) => "Солн.",
            Weather::Rain(_) => "Дождь",
            Weather::Snow(_) => "Снег",
        };

        Text::new(icon, Point::new(60, y), style).draw(display).ok();

        Rectangle::new(Point::new(5, y - 12), Size::new(120, 20))
            .into_styled(PrimitiveStyle::with_stroke(BinaryColor::On, 1))
            .draw(display)
            .ok();
    }
}
