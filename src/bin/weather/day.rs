use heapless::String;


pub struct WeatherDuration {
    start_timestamp: u64,
    end_timestamp: u64
}

pub struct  WeatherDetail {
    pub ru: String<24>,
    pub duration: Option<WeatherDuration>
}


pub enum Weather {
    Rain(WeatherDetail),
    Sunny(WeatherDetail),
    Snow(WeatherDetail),
}

pub struct Day {
    pub label: String<24>,
    pub weather: Weather,
}

pub fn new_24bit_str(str: &str) -> String<24> {
    let mut s: String<24> = String::new();
    s.push_str(str).unwrap();
    s
}
