use embedded_graphics::{
    draw_target::DrawTarget,
    pixelcolor::BinaryColor,
    prelude::*,
    primitives::{PrimitiveStyle, Rectangle},
};

use heapless::String;

use u8g2_fonts::{
    Font,
    FontRenderer,
    fonts::{
        u8g2_font_5x8_t_cyrillic,
        u8g2_font_6x13_t_cyrillic,
    },
    types::{
        FontColor,
        HorizontalAlignment,
        VerticalPosition,
    },
};

use crate::weather::day::{
    Day,
    Weather,
    WeatherDuration,
};


pub struct Drawer;


impl Drawer {
    pub fn new() -> Self {
        Self {}
    }


    pub fn draw_weather<D>(
        &self,
        display: &mut D,
        temperature: f32,
        days: &[Day; 3],
    )
    where
        D: DrawTarget<Color = BinaryColor>,
    {
        self.draw_temperature(display, temperature);

        for (index, day) in days.iter().enumerate() {
            self.draw_day(
                display,
                day,
                index,
            );
        }
    }


    fn draw_ru<D, F>(
        &self,
        display: &mut D,
        text: &str,
        position: Point,
    )
    where
        D: DrawTarget<Color = BinaryColor>,
        F: Font,
    {
        let font = FontRenderer::new::<F>();

        font.render_aligned(
            text,
            position,
            VerticalPosition::Baseline,
            HorizontalAlignment::Left,
            FontColor::Transparent(BinaryColor::On),
            display,
        )
        .ok();
    }


    fn draw_temperature<D>(
        &self,
        display: &mut D,
        temperature: f32,
    )
    where
        D: DrawTarget<Color = BinaryColor>,
    {
        let mut text: String<32> = String::new();

        let _ = core::fmt::write(
            &mut text,
            format_args!(
                "Темп {:.1} C",
                temperature
            ),
        );


        self.draw_ru::<D, u8g2_font_6x13_t_cyrillic>(
            display,
            text.as_str(),
            Point::new(5, 15),
        );
    }


    fn format_duration(
        &self,
        duration: &WeatherDuration,
    ) -> String<16>
    {
        let mut text = String::new();

        let start_h = duration.start / 60;
        let end_h = duration.end / 60;

        let _ = core::fmt::write(
            &mut text,
            format_args!(
                "{}-{}ч",
                start_h,
                end_h
            ),
        );

        text
    }


    fn draw_day<D>(
        &self,
        display: &mut D,
        day: &Day,
        index: usize,
    )
    where
        D: DrawTarget<Color = BinaryColor>,
    {
        let y = 30 + (index as i32 * 11);


        Rectangle::new(
            Point::new(2, y - 8),
            Size::new(124, 11),
        )
        .into_styled(
            PrimitiveStyle::with_stroke(
                BinaryColor::On,
                1,
            )
        )
        .draw(display)
        .ok();



        // День
        self.draw_ru::<D, u8g2_font_5x8_t_cyrillic>(
            display,
            day.label.as_str(),
            Point::new(5, y),
        );



        // Иконка
        let icon = match &day.weather {
            Weather::Sunny(_) => "СЛН",
            Weather::Rain(_) => "ДЖД",
            Weather::Snow(_) => "СНГ",
        };


        self.draw_ru::<D, u8g2_font_5x8_t_cyrillic>(
            display,
            icon,
            Point::new(35, y),
        );



        // Время погоды
        let duration = match &day.weather {
            Weather::Sunny(detail) => &detail.duration,
            Weather::Rain(detail) => &detail.duration,
            Weather::Snow(detail) => &detail.duration,
        };


        if let Some(duration) = duration {
            let time = self.format_duration(duration);

            self.draw_ru::<D, u8g2_font_5x8_t_cyrillic>(
                display,
                time.as_str(),
                Point::new(75, y),
            );
        }
    }
}