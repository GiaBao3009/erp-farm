import { httpResource } from '@angular/common/http';
import { Service } from '@angular/core';

import { Forecast } from './weather.type';

// Tổng quan và Thời tiết cùng dùng
@Service()
export class WeatherService {
  // Gọi trong lúc khởi tạo component. null là chưa có tọa độ vườn
  getForecast() {
    return httpResource<Forecast | null>(() => '/api/weather/forecast');
  }
}
