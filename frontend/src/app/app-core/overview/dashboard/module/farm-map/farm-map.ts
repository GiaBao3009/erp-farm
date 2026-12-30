import { Component, computed, inject, input, linkedSignal, output } from '@angular/core';
import { RouterLink } from '@angular/router';

import { VI } from '~/shared/i18n/vi';
import { Icon } from '~/shared/icon/icon';
import { MapStyleService } from '~/shared/map-style/map-style.service';

import { FarmLocation, HillStatus, HillView, Job } from '../../dashboard.type';
import { IMAGERY_TILE_SIZE, IMAGERY_TRANSFORM, imageryTiles } from './farm-imagery';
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
  readonly imageryKey = input.required<string | null>();
  readonly selectedId = input.required<string | undefined>();
  // Quyền xem màn hình Đồi canh tác, quyền thêm người vào Danh sách ngày
  readonly canOpenHill = input.required<boolean>();
  readonly canAssign = input.required<boolean>();
  // Việc của đồi đang chọn
  readonly jobs = input.required<Job[]>();
  // undefined là xem cả vườn
  readonly selected = output<string | undefined>();

  private readonly mapStyle = inject(MapStyleService);
  // Trống thì hiện hình vẽ: người dùng chọn hình vẽ, chưa có khóa, chưa có tọa độ
  private readonly wantedTiles = computed(() => {
    const [location, key] = [this.location(), this.imageryKey()];
    if (!location || !key || this.mapStyle.style() === 'drawing') return [];
    return imageryTiles(location, key);
  });
  // Mất mạng hoặc khóa hết hạn thì bỏ ảnh, về hình vẽ
  protected readonly tiles = linkedSignal(() => this.wantedTiles());
  protected readonly tileSize = IMAGERY_TILE_SIZE;
  protected readonly tileTransform = IMAGERY_TRANSFORM;
  protected readonly text = VI.overview.map;
  protected readonly legend = LEGEND;
  // Mở Apple Maps: ảnh vệ tinh ở vùng vườn mới hơn Google Maps. Không cần khóa API
  protected readonly directionsUrl = computed(() => {
    const location = this.location();
    if (!location) return undefined;
    const destination = encodeURIComponent(`${location.latitude},${location.longitude}`);
    return `https://maps.apple.com/directions?destination=${destination}&mode=driving`;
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
