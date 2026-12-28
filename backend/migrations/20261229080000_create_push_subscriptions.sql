-- Khóa ký tin gửi về điện thoại. Máy chủ tự tạo một lần, đổi khóa thì mọi điện thoại phải bật lại
CREATE TABLE push_keys (
    id          BOOLEAN PRIMARY KEY DEFAULT TRUE,
    private_key BYTEA NOT NULL,
    created_at  TIMESTAMPTZ NOT NULL DEFAULT now(),
    CONSTRAINT chk_push_keys_single_row CHECK (id)
);

-- Điện thoại đã bật báo tin. Gắn với phiên đăng nhập: đăng xuất hoặc đổi mật khẩu thì hết nhận tin
CREATE TABLE push_subscriptions (
    session_id UUID PRIMARY KEY REFERENCES sessions (id) ON DELETE CASCADE,
    endpoint   TEXT NOT NULL,
    public_key BYTEA NOT NULL,
    auth       BYTEA NOT NULL,
    created_at TIMESTAMPTZ NOT NULL DEFAULT now(),
    CONSTRAINT uq_push_subscriptions_endpoint UNIQUE (endpoint)
);
