import { Component, computed, input, output } from '@angular/core';
import { RouterLink } from '@angular/router';

import { VI } from '~/shared/i18n/vi';
import { Icon } from '~/shared/icon/icon';

import { FarmLocation, HillStatus, HillView } from '../../dashboard.type';
import { HILL_SHAPES, MAP_HEIGHT, MAP_WIDTH } from './farm-shapes';

const LEGEND: readonly HillStatus[] = ['late', 'today', 'onTime', 'idle', 'forest'];
// Các vòng đường đồng mức trong mỗi đồi, thu nhỏ dần về đỉnh
const CONTOURS: readonly number[] = [0.82, 0.64, 0.46, 0.28];

// Bản đồ vườn. Bấm một đồi thì chỉ xem đồi đó, bấm lại thì xem cả vườn
@Component({
  imports: [Icon, RouterLink],
  selector: 'app-dashboard-farm-map',
  styleUrl: './farm-map.scss',
  templateUrl: './farm-map.html',
})
export class FarmMap {
  readonly hills = input.required<HillView[]>();
  readonly location = input.required<FarmLocation | null>();
  readonly selectedId = input.required<string | undefined>();
  // Quyền xem màn hình Đồi canh tác, quyền thêm người vào Danh sách ngày
  readonly canOpenHill = input.required<boolean>();
  readonly canAssign = input.required<boolean>();
  // undefined là xem cả vườn
  readonly selected = output<string | undefined>();

  protected readonly text = VI.overview.map;
  protected readonly legend = LEGEND;
  // Máy có app Google Maps thì mở app, không có thì mở trang web. Không cần khóa API
  protected readonly directionsUrl = computed(() => {
    const location = this.location();
    if (!location) return undefined;
    const destination = encodeURIComponent(`${location.latitude},${location.longitude}`);
    return `https://www.google.com/maps/dir/?api=1&destination=${destination}&dir_action=navigate`;
  });
  protected readonly shapes = computed(() =>
    this.hills().flatMap((hill) => {
      const shape = HILL_SHAPES[hill.mapNumber ?? 0];
      if (!shape) return [];
      const [x, y] = shape.label;
      return {
        ...hill,
        points: shape.points,
        isSelected: hill.id === this.selectedId(),
        note: this.note(hill),
        contours: CONTOURS.map(
          (scale) => `translate(${x} ${y}) scale(${scale}) translate(${-x} ${-y})`,
        ),
        position: {
          '--x': percent(x, MAP_WIDTH),
          '--y': percent(y, MAP_HEIGHT),
          '--phone-x': percent(shape.phoneLabel[0], MAP_WIDTH),
          '--phone-y': percent(shape.phoneLabel[1], MAP_HEIGHT),
        },
      };
    }),
  );

  protected readonly selectedHill = computed(() => this.shapes().find((hill) => hill.isSelected));

  protected toggle(id: string): void {
    this.selected.emit(id === this.selectedId() ? undefined : id);
  }

  private note({ status, jobCount }: HillView): string {
    if (status === 'forest') return this.text.forestNote;
    const label = this.text.status[status];
    return jobCount > 0 ? `${label}: ${jobCount} ${this.text.jobs}` : label;
  }
}

function percent(value: number, size: number): string {
  return `${((value / size) * 100).toFixed(1)}%`;
}
