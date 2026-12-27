export interface CurrentWeather {
  // Độ C
  temperature: number;
  // Phần trăm
  humidity: number;
  // Km/giờ
  windSpeed: number;
  // Mã trời của MET Norway
  symbol: string;
  // Milimét
  rainNext24h: number;
}

export interface DayForecast {
  date: string;
  minTemperature: number;
  maxTemperature: number;
  rain: number;
}

export interface Forecast {
  updatedAt: string;
  now: CurrentWeather;
  days: DayForecast[];
}
