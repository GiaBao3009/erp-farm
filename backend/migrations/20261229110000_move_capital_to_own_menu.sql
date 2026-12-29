-- Hy chốt 29/12/2026: Tài chính tách khỏi Chi phí thành menu riêng, mã màn hình đổi theo.
-- Ai đang có quyền Tài chính thì giữ nguyên quyền đó.
UPDATE permission_group_screens SET screen_code = 'capital.ledger'
WHERE screen_code = 'finance.capital';
