export interface SkyParts {
  hasSun: boolean;
  isNight: boolean;
  hasCloud: boolean;
  hasRain: boolean;
}

// "partlycloudy_day" là có mặt trời và mây, "rain" là mây và mưa. Chưa có thời tiết thì chỉ có đồi, cây
export function skyScene(symbol = ''): SkyParts {
  const hasRain = /rain|sleet|snow|thunder/.test(symbol);
  const isPartly = /^(fair|partlycloudy)/.test(symbol);
  return {
    hasSun: isPartly || symbol.startsWith('clearsky') || (hasRain && symbol.includes('showers')),
    isNight: symbol.endsWith('_night'),
    hasCloud: hasRain || isPartly || /^(cloudy|fog)/.test(symbol),
    hasRain,
  };
}
