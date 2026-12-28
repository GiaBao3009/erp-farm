// Ranh các đồi vẽ theo ảnh vệ tinh Hy khoanh, khung 946 x 640, hướng Bắc nằm phía dưới.
// Chỉ là hình vẽ, không có tọa độ thật. `mapNumber` của đồi trong database là khóa ở đây.
export interface HillShape {
  points: string;
  // Chỗ đặt nhãn: máy tính, và điện thoại vì bản đồ nhỏ hơn.
  // Trên điện thoại góc trên bên phải có nút Chỉ đường, nhãn phải nằm dưới nút
  label: readonly [number, number];
  phoneLabel: readonly [number, number];
}

export const MAP_WIDTH = 946;
export const MAP_HEIGHT = 640;

export const HILL_SHAPES: Readonly<Record<number, HillShape>> = {
  1: {
    points:
      '512,17 545,30 570,65 578,100 572,170 562,230 543,268 548,295 578,320 540,338 478,357 440,345 412,310 390,275 392,240 440,228 461,205 450,190 425,170 413,140 420,95 440,60 475,30',
    label: [494, 185],
    phoneLabel: [494, 205],
  },
  2: {
    points:
      '183,362 240,375 275,378 287,335 315,317 340,330 350,362 385,380 405,405 412,440 415,560 395,590 350,602 290,592 228,585 218,562 165,585 118,570 75,583 57,570 75,545 110,490 140,430 165,385',
    label: [300, 470],
    phoneLabel: [270, 470],
  },
  3: {
    points:
      '625,332 660,338 690,375 714,405 712,420 770,445 770,480 740,495 710,470 670,445 650,460 625,497 575,505 540,525 525,490 517,440 520,400 545,360 580,343',
    label: [610, 418],
    phoneLabel: [645, 425],
  },
  4: {
    points: '565,530 650,518 735,524 768,555 765,575 740,592 650,595 600,610 527,617 540,575',
    label: [640, 566],
    phoneLabel: [655, 570],
  },
  5: {
    points:
      '625,36 645,45 665,80 695,112 710,155 700,185 668,235 668,300 640,310 600,303 585,270 585,200 595,140 605,60',
    label: [648, 165],
    phoneLabel: [650, 215],
  },
};
