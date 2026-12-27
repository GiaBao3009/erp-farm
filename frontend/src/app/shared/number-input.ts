// Đọc số người dùng gõ theo kiểu Việt Nam. Dấu chấm là dấu ngăn hàng nghìn, dấu phẩy là số lẻ.

// Tiền: 6000000 hoặc 6.000.000. Không nhận "6tr" hay "1.5" để khỏi hiểu nhầm.
export const MONEY_PATTERN = /^\s*(\d{1,12}|\d{1,3}([.\s]\d{3}){1,3})\s*$/;

// Khối lượng: 1500 hoặc 0,35. "1.500" có thể là 1500 hoặc 1,5 nên không nhận.
export const DECIMAL_PATTERN = /^\s*(\d{1,12}(,\d{1,3}|\.\d{1,2})?|0\.\d{3})\s*$/;

const VN_NUMBER = new Intl.NumberFormat('vi-VN', { maximumFractionDigits: 3 });

export function parseMoney(text: string): string {
  return text.replace(/\D/g, '');
}

export function parseDecimal(text: string): string {
  return text.trim().replace(',', '.');
}

// Đưa số từ BE ("6000000.00") vào ô nhập tiền
export function moneyInputText(value: string | null): string {
  return value === null ? '' : VN_NUMBER.format(Number(value));
}

// Đưa số từ BE ("0.350") vào ô nhập khối lượng, không có dấu ngăn hàng nghìn
export function decimalInputText(value: string | null): string {
  return value === null ? '' : String(Number(value)).replace('.', ',');
}
