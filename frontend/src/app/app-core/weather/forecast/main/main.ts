import { Component, computed, inject } from '@angular/core';
import { RouterLink } from '@angular/router';

import { apiErrorMessage } from '~/shared/api-error';
import { EmptyState } from '~/shared/empty-state/empty-state';
import { VI } from '~/shared/i18n/vi';
import { Icon } from '~/shared/icon/icon';
import { WeatherCard } from '~/shared/weather/weather-card/weather-card';
import { WeatherService } from '~/shared/weather/weather.service';

@Component({
  imports: [EmptyState, Icon, RouterLink, WeatherCard],
  selector: 'app-forecast-main',
  styleUrl: './main.scss',
  templateUrl: './main.html',
})
export class Main {
  protected readonly text = VI.weather;
  protected readonly common = VI.common;
  protected readonly forecast = inject(WeatherService).getForecast();
  protected readonly errorMessage = computed(() => {
    const error = this.forecast.error();
    return error ? apiErrorMessage(error) : undefined;
  });
}
