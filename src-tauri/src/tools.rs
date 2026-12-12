use std::time::Duration;

use chrono::{Datelike, Local};
use serde::Serialize;
use tauri::{AppHandle, Manager};

use crate::state::AppState;

#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct TimeInfo {
    pub iso: String,
    pub date: String,
    pub time: String,
    pub weekday: String,
    pub timezone: String,
    pub timestamp: i64,
}

#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct WeatherNow {
    pub city: String,
    pub country: Option<String>,
    pub temperature: f64,
    pub apparent_temperature: f64,
    pub humidity: f64,
    pub weather_code: i64,
    pub wind_speed: f64,
    pub updated_at: String,
    pub description: String,
}

#[tauri::command]
pub fn get_time_info() -> TimeInfo {
    let now = Local::now();
    let weekday = match now.weekday().number_from_monday() {
        1 => "星期一",
        2 => "星期二",
        3 => "星期三",
        4 => "星期四",
        5 => "星期五",
        6 => "星期六",
        _ => "星期日",
    };
    TimeInfo {
        iso: now.format("%Y-%m-%dT%H:%M:%S%:z").to_string(),
        date: now.format("%Y 年 %m 月 %d 日").to_string(),
        time: now.format("%H:%M:%S").to_string(),
        weekday: weekday.to_string(),
        timezone: now.format("%Z (%:z)").to_string(),
        timestamp: now.timestamp(),
    }
}

fn weather_description(code: i64) -> &'static str {
    match code {
        0 => "晴朗",
        1 => "大部晴朗",
        2 => "局部多云",
        3 => "阴天",
        45 | 48 => "雾",
        51 | 53 | 55 => "毛毛雨",
        56 | 57 => "冻毛毛雨",
        61 | 63 | 65 => "雨",
        66 | 67 => "冻雨",
        71 | 73 | 75 => "雪",
        77 => "雪粒",
        80 | 81 | 82 => "阵雨",
        85 | 86 => "阵雪",
        95 => "雷暴",
        96 | 99 => "雷暴伴冰雹",
        _ => "未知天气",
    }
}

#[tauri::command]
pub async fn get_weather(app: AppHandle, city: Option<String>) -> Result<WeatherNow, String> {
    let settings = app
        .state::<AppState>()
        .settings
        .read()
        .unwrap()
        .clone();
    let city = city
        .filter(|value| !value.trim().is_empty())
        .unwrap_or(settings.default_city);
    if city.trim().is_empty() {
        return Err("请先设置默认城市".to_string());
    }

    let client = reqwest::Client::builder()
        .connect_timeout(Duration::from_secs(10))
        .timeout(Duration::from_secs(25))
        .build()
        .map_err(|error| format!("初始化天气客户端失败：{error}"))?;

    let geo: serde_json::Value = client
        .get("https://geocoding-api.open-meteo.com/v1/search")
        .query(&[
            ("name", city.trim().to_string()),
            ("count", "1".to_string()),
            ("language", "zh".to_string()),
            ("format", "json".to_string()),
        ])
        .send()
        .await
        .map_err(|error| format!("查询城市失败：{error}"))?
        .error_for_status()
        .map_err(|error| format!("城市查询返回错误：{error}"))?
        .json()
        .await
        .map_err(|error| format!("解析城市数据失败：{error}"))?;

    let location = geo
        .get("results")
        .and_then(|results| results.get(0))
        .ok_or_else(|| format!("找不到城市“{city}”，请尝试更完整的名称"))?;
    let name = location.get("name").and_then(|v| v.as_str()).unwrap_or(&city);
    let country = location.get("country").and_then(|v| v.as_str());
    let latitude = location
        .get("latitude")
        .and_then(|v| v.as_f64())
        .ok_or_else(|| "城市坐标缺失".to_string())?;
    let longitude = location
        .get("longitude")
        .and_then(|v| v.as_f64())
        .ok_or_else(|| "城市坐标缺失".to_string())?;

    // Open-Meteo rejects percent-encoded commas in the `current` list and the
    // connection then times out. Build this URL literally instead of via .query().
    let forecast_url = format!(
        "https://api.open-meteo.com/v1/forecast?latitude={latitude}&longitude={longitude}&current=temperature_2m,relative_humidity_2m,apparent_temperature,weather_code,wind_speed_10m&timezone=auto"
    );
    let weather: serde_json::Value = client
        .get(forecast_url)
        .send()
        .await
        .map_err(|error| format!("查询天气失败：{error}"))?
        .error_for_status()
        .map_err(|error| format!("天气接口返回错误：{error}"))?
        .json()
        .await
        .map_err(|error| format!("解析天气数据失败：{error}"))?;

    let current = weather
        .get("current")
        .ok_or_else(|| "天气接口没有返回 current 数据".to_string())?;
    let code = current
        .get("weather_code")
        .and_then(|v| v.as_i64())
        .unwrap_or(-1);
    Ok(WeatherNow {
        city: name.to_string(),
        country: country.map(ToString::to_string),
        temperature: current
            .get("temperature_2m")
            .and_then(|v| v.as_f64())
            .unwrap_or(0.0),
        apparent_temperature: current
            .get("apparent_temperature")
            .and_then(|v| v.as_f64())
            .unwrap_or(0.0),
        humidity: current
            .get("relative_humidity_2m")
            .and_then(|v| v.as_f64())
            .unwrap_or(0.0),
        weather_code: code,
        wind_speed: current
            .get("wind_speed_10m")
            .and_then(|v| v.as_f64())
            .unwrap_or(0.0),
        updated_at: Local::now().format("%H:%M").to_string(),
        description: weather_description(code).to_string(),
    })
}