import { DatePipe, DecimalPipe } from '@angular/common';
import { Component, computed, input } from '@angular/core';

import { VI } from '~/shared/i18n/vi';
import { QuantityPipe } from '~/shared/quantity-pipe';
import { shortDay, VN_TIMEZONE } from '~/shared/vn-time';

import { skyText } from '../sky-text';
import { Forecast } from '../weather.type';

// Thời tiết hiện tại và mấy ngày tới
@Component({
  imports: [DatePipe, DecimalPipe, QuantityPipe],
  selector: 'app-weather-card',
  styleUrl: './weather-card.scss',
  templateUrl: './weather-card.html',
})
export class WeatherCard {
  readonly forecast = input.required<Forecast>();

  protected readonly text = VI.weather;
  protected readonly timezone = VN_TIMEZONE;
  protected readonly shortDay = shortDay;
  protected readonly sky = computed(() => skyText(this.forecast().now.symbol));
}
