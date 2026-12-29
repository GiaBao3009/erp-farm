import { Component, computed, input } from '@angular/core';

export type IconName =
  | 'overview'
  | 'farm'
  | 'weather'
  | 'labor'
  | 'finance'
  | 'capital'
  | 'settings'
  | 'add'
  | 'previous'
  | 'next'
  | 'date'
  | 'place'
  | 'edit'
  | 'board'
  | 'list'
  | 'people'
  | 'late'
  | 'warehouse'
  | 'stock'
  | 'receive'
  | 'issue'
  | 'camera'
  | 'more'
  | 'guide'
  | 'microphone'
  | 'alert'
  | 'repeat'
  | 'spray'
  | 'water'
  | 'cut'
  | 'tool'
  | 'ai'
  | 'bell'
  | 'history'
  | 'close';

const ICON_PATHS: Record<IconName, string> = {
  overview: 'M3 11l9-7 9 7v9H3z M9 20v-6h6v6',
  farm: 'M12 21v-10 M12 13c0-4-3-6-8-6 0 4 3 6 8 6z M12 11c0-4 3-6 8-6 0 4-3 6-8 6z',
  weather: 'M7 19h10a4 4 0 0 0 0-8 6 6 0 0 0-11.5 1.5A3.3 3.3 0 0 0 7 19z',
  labor: 'M6 5h12v16H6z M9 3h6v4H9z M9 14l2 2 4-4',
  capital: 'M3 21h18 M4 10h16 M12 3l8 5H4z M6 10v8 M10 10v8 M14 10v8 M18 10v8',
  finance: 'M3 7h18v13H3z M3 7l12-4v4 M16 13.5h2',
  settings:
    'M4 7h10 M18 7h2 M4 17h2 M10 17h10 M14 7a2 2 0 1 0 4 0 2 2 0 1 0-4 0 M6 17a2 2 0 1 0 4 0 2 2 0 1 0-4 0',
  add: 'M12 5v14 M5 12h14',
  previous: 'M15 5l-7 7 7 7',
  next: 'M9 5l7 7-7 7',
  date: 'M4 6h16v14H4z M4 11h16 M8 3v4 M16 3v4',
  place: 'M12 21c5-5 7-8 7-11a7 7 0 0 0-14 0c0 3 2 6 7 11z M10 10a2 2 0 1 0 4 0 2 2 0 1 0-4 0',
  edit: 'M4 20l1-5L16 4l4 4L9 19z M14 6l4 4',
  board: 'M4 4h4v16H4z M10 4h4v11h-4z M16 4h4v7h-4z',
  people:
    'M9 11a3.5 3.5 0 1 0 0-7 3.5 3.5 0 0 0 0 7z M2.5 20c0-4 3-6 6.5-6s6.5 2 6.5 6 M16 5a3 3 0 0 1 0 6 M18 14.5c2.2.8 3.5 2.6 3.5 5.5',
  late: 'M12 7v6 M12 16.5v.5 M12 3a9 9 0 1 0 0 18 9 9 0 0 0 0-18z',
  warehouse: 'M3 21V9l9-5 9 5v12z M8 21v-8h8v8',
  stock: 'M3 7.5L12 3l9 4.5v9L12 21l-9-4.5z M3 7.5l9 4.5 9-4.5 M12 12v9',
  receive: 'M12 3v11 M7.5 9.5L12 14l4.5-4.5 M4 15v5h16v-5',
  issue: 'M12 14V3 M7.5 7.5L12 3l4.5 4.5 M4 15v5h16v-5',
  camera: 'M4 8h3l2-3h6l2 3h3v11H4z M8.5 13a3.5 3.5 0 1 0 7 0 3.5 3.5 0 1 0-7 0',
  guide: 'M12 6c-2-1.5-5-2-9-2v14c4 0 7 .5 9 2 2-1.5 5-2 9-2V4c-4 0-7 .5-9 2z M12 6v14',
  microphone:
    'M12 3a3 3 0 0 0-3 3v5a3 3 0 0 0 6 0V6a3 3 0 0 0-3-3z M5.5 11a6.5 6.5 0 0 0 13 0 M12 17.5V21',
  alert: 'M12 4l9.5 16h-19z M12 10v4.5 M12 17v.5',
  repeat: 'M4 11V9a3 3 0 0 1 3-3h12 M16 3l3 3-3 3 M20 13v2a3 3 0 0 1-3 3H5 M8 21l-3-3 3-3',
  spray: 'M7 10h7v11H7z M8.5 10V6h4v4 M12.5 7H16 M19 4v.1 M19 7v.1 M19 10v.1',
  water: 'M12 3c4 5 6 8 6 11a6 6 0 0 1-12 0c0-3 2-6 6-11z',
  cut: 'M4 7a2.5 2.5 0 1 0 5 0 2.5 2.5 0 1 0-5 0 M4 17a2.5 2.5 0 1 0 5 0 2.5 2.5 0 1 0-5 0 M8.5 8.5L20 17 M8.5 15.5L20 7',
  tool: 'M14.5 6.5a4 4 0 0 1 5-2l-2.5 2.5 1.5 1.5L21 6a4 4 0 0 1-5.5 5L7 19.5 4.5 17 13 8.5a4 4 0 0 1 1.5-2z',
  ai: 'M11 4l2 5.5 5.5 2-5.5 2-2 5.5-2-5.5-5.5-2 5.5-2z M19 3v4 M17 5h4',
  bell: 'M6 16v-5a6 6 0 0 1 12 0v5l1.5 2h-15z M10 21h4',
  history: 'M4 12a8 8 0 1 0 2.5-5.8 M4 4v4h4 M12 8v4.5l3 2',
  close: 'M6 6l12 12 M18 6L6 18',
  more: 'M4 6h16 M4 12h16 M4 18h16',
  list: 'M9 6h11 M9 12h11 M9 18h11 M4 6h1 M4 12h1 M4 18h1',
};

// Biểu tượng chỉ để trang trí, luôn đi kèm chữ hoặc aria-label ở phần tử cha.
@Component({
  selector: 'app-icon',
  styleUrl: './icon.scss',
  templateUrl: './icon.html',
})
export class Icon {
  readonly name = input.required<IconName>();

  protected readonly path = computed(() => ICON_PATHS[this.name()]);
}
