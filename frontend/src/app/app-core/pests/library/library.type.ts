import { SourceLink } from '~/shared/pest-library/library.type';

// Một thẻ lời khuyên: tiêu đề và các việc
export interface AdviceCard {
  title: string;
  steps: string[];
  sources?: SourceLink[];
}

// Cách chăm sóc của một năm
export interface CareYear {
  // Nằm trên địa chỉ: ?year=2
  year: string;
  label: string;
  heading: string;
  cards: AdviceCard[];
  // Lượng phân cho một cây, cả năm. Trống là tài liệu không có bảng
  fertilizer: { label: string; amount: string }[];
  sources: SourceLink[];
}
