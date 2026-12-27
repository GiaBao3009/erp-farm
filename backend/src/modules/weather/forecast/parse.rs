use std::collections::BTreeMap;

use chrono::{DateTime, NaiveDate, TimeDelta, Utc};
use serde::Deserialize;

use super::model::{CurrentWeather, DayForecast, Forecast};

/// Giờ Việt Nam đi trước UTC 7 tiếng, không có giờ mùa hè
const VN_OFFSET: TimeDelta = TimeDelta::hours(7);
/// Số ngày hiện ra, bắt đầu từ ngày mai
const DAYS: usize = 3;
const MS_TO_KMH: f64 = 3.6;

#[derive(Deserialize)]
struct Body {
    properties: Properties,
}

#[derive(Deserialize)]
struct Properties {
    meta: Meta,
    timeseries: Vec<Point>,
}

#[derive(Deserialize)]
struct Meta {
    updated_at: DateTime<Utc>,
}

#[derive(Deserialize)]
struct Point {
    time: DateTime<Utc>,
    data: PointData,
}

#[derive(Deserialize)]
struct PointData {
    instant: Instant,
    next_1_hours: Option<Period>,
    next_6_hours: Option<Period>,
}

#[derive(Deserialize)]
struct Instant {
    details: InstantDetails,
}

#[derive(Deserialize)]
struct InstantDetails {
    air_temperature: f64,
    relative_humidity: f64,
    /// Mét/giây
    wind_speed: f64,
}

#[derive(Deserialize)]
struct Period {
    summary: Summary,
    #[serde(default)]
    details: PeriodDetails,
}

#[derive(Deserialize)]
struct Summary {
    symbol_code: String,
}

#[derive(Deserialize, Default)]
struct PeriodDetails {
    precipitation_amount: Option<f64>,
}

impl PointData {
    /// Hai ngày đầu có dự báo từng giờ, sau đó là từng 6 giờ. Mỗi mốc chỉ lấy một loại để
    /// không cộng mưa trùng nhau.
    fn period(&self) -> Option<&Period> {
        self.next_1_hours.as_ref().or(self.next_6_hours.as_ref())
    }

    fn rain(&self) -> f64 {
        self.period()
            .and_then(|period| period.details.precipitation_amount)
            .unwrap_or(0.0)
    }
}

/// Trả `None` khi dữ liệu sai dạng hoặc quá cũ, không còn giờ `now`.
pub fn parse(body: &serde_json::Value, now: DateTime<Utc>) -> Option<Forecast> {
    let Properties { meta, timeseries } = Body::deserialize(body).ok()?.properties;

    // Bước 1: Mốc của giờ hiện tại
    let current = timeseries
        .iter()
        .rfind(|point| point.time <= now)
        .or(timeseries.first())?;
    if (now - current.time).abs() > TimeDelta::hours(2) {
        return None;
    }
    let next_day = current.time + TimeDelta::hours(24);
    let rain_next24h = timeseries
        .iter()
        .filter(|point| point.time >= current.time && point.time < next_day)
        .map(|point| point.data.rain())
        .sum();

    // Bước 2: Gom theo ngày Việt Nam
    let today = (now + VN_OFFSET).date_naive();
    let mut days: BTreeMap<NaiveDate, DayForecast> = BTreeMap::new();
    for point in &timeseries {
        let date = (point.time + VN_OFFSET).date_naive();
        let temperature = point.data.instant.details.air_temperature;
        let day = days.entry(date).or_insert(DayForecast {
            date,
            min_temperature: temperature,
            max_temperature: temperature,
            rain: 0.0,
        });
        day.min_temperature = day.min_temperature.min(temperature);
        day.max_temperature = day.max_temperature.max(temperature);
        day.rain += point.data.rain();
    }

    let details = &current.data.instant.details;
    Some(Forecast {
        updated_at: meta.updated_at,
        now: CurrentWeather {
            temperature: details.air_temperature,
            humidity: details.relative_humidity,
            wind_speed: details.wind_speed * MS_TO_KMH,
            symbol: current
                .data
                .period()
                .map(|period| period.summary.symbol_code.clone())
                .unwrap_or_default(),
            rain_next24h,
        },
        days: days
            .into_values()
            .filter(|day| day.date > today)
            .take(DAYS)
            .collect(),
    })
}

#[cfg(test)]
mod tests {
    use serde_json::{Value, json};

    use super::*;

    fn time(text: &str) -> DateTime<Utc> {
        text.parse().unwrap()
    }

    fn point(time: DateTime<Utc>, temperature: f64, period: &str, rain: f64) -> Value {
        let mut point = json!({
            "time": time,
            "data": { "instant": { "details": {
                "air_temperature": temperature, "relative_humidity": 70.0, "wind_speed": 5.0,
            } } },
        });
        point["data"][period] = json!({
            "summary": { "symbol_code": "rain" },
            "details": { "precipitation_amount": rain },
        });
        point
    }

    /// 48 mốc từng giờ từ 0 giờ ngày 27 giờ Việt Nam, sau đó từng 6 giờ. Mỗi giờ mưa 0,5 mm
    fn body() -> Value {
        let start = time("2026-12-26T17:00:00Z");
        let hourly = (0..48).map(|hour| {
            let temperature = 20.0 + f64::from(hour % 24) / 2.0;
            let at = start + TimeDelta::hours(hour.into());
            point(at, temperature, "next_1_hours", 0.5)
        });
        let six_hourly = (0..12).map(|step| {
            let at = start + TimeDelta::hours(48 + 6 * step);
            point(at, 25.0, "next_6_hours", 2.0)
        });
        json!({ "properties": {
            "meta": { "updated_at": start },
            "timeseries": hourly.chain(six_hourly).collect::<Vec<_>>(),
        } })
    }

    #[test]
    fn reads_now_and_the_next_days_in_vietnam_time() {
        // 8 giờ 30 sáng ngày 27
        let forecast = parse(&body(), time("2026-12-27T01:30:00Z")).unwrap();

        assert_eq!(forecast.now.temperature, 24.0);
        assert_eq!(forecast.now.wind_speed, 18.0);
        assert_eq!(forecast.now.symbol, "rain");
        // 24 mốc, từ 8 giờ hôm nay tới 7 giờ hôm sau
        assert_eq!(forecast.now.rain_next24h, 12.0);

        let days: Vec<_> = forecast
            .days
            .iter()
            .map(|day| (day.date.to_string(), day.rain))
            .collect();
        let expected = [
            ("2026-12-28", 12.0),
            ("2026-12-29", 8.0),
            ("2026-12-30", 8.0),
        ];
        assert_eq!(days, expected.map(|(date, rain)| (date.to_string(), rain)));
        assert_eq!(forecast.days[0].min_temperature, 20.0);
        assert_eq!(forecast.days[0].max_temperature, 31.5);
    }

    #[test]
    fn old_or_broken_data_is_not_shown() {
        assert_eq!(parse(&body(), time("2027-01-20T00:00:00Z")), None);
        assert_eq!(parse(&json!({}), time("2026-12-27T01:30:00Z")), None);
    }
}
