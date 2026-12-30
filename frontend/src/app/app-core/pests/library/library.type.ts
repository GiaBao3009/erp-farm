export type LibraryPart = 'leaf' | 'trunk' | 'root' | 'fruit' | 'insect';

export interface PhotoCredit {
  author: string;
  url: string;
}

export interface LibraryPhoto {
  url: string;
  caption: string;
  credit: PhotoCredit;
}

// Cách chữa có trong tài liệu
export interface LibraryCure {
  steps: string[];
  when: string;
  groups: string[];
  // Khi nào làm lại, trống nếu tài liệu không nêu
  again: string;
}

export interface LibraryEntry {
  id: string;
  name: string;
  parts: LibraryPart[];
  photos: LibraryPhoto[];
  signs: string[];
  source: string;
  cure?: LibraryCure;
  // Lời dặn khi tài liệu không có cách chữa riêng
  advice?: string;
}
