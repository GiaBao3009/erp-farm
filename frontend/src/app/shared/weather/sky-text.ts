import { VI } from '~/shared/i18n/vi';

const text = VI.weather.sky;

// Mã trời của MET Norway sang chữ: "partlycloudy_night" là "Có mây".
// Danh sách mã: https://api.met.no/weatherapi/weathericon/2.0/documentation
export function skyText(symbol: string): string {
  if (symbol.includes('thunder')) return text.thunder;
  if (/heavy(rain|sleet|snow)/.test(symbol)) return text.heavyRain;
  if (/light(rain|sleet|snow)/.test(symbol)) return text.lightRain;
  if (/rain|sleet|snow/.test(symbol)) return text.rain;
  if (symbol.startsWith('clearsky')) return text.clear;
  if (symbol.startsWith('fair')) return text.fair;
  if (symbol.startsWith('partlycloudy')) return text.partlyCloudy;
  if (symbol.startsWith('cloudy')) return text.cloudy;
  if (symbol.startsWith('fog')) return text.fog;
  return '';
}
