CREATE TABLE users (
    id                   UUID PRIMARY KEY DEFAULT uuidv7(),
    phone                TEXT NOT NULL,
    full_name            TEXT NOT NULL,
    password_hash        TEXT NOT NULL,
    is_active            BOOLEAN NOT NULL DEFAULT TRUE,
    must_change_password BOOLEAN NOT NULL DEFAULT TRUE,
    failed_login_count   INTEGER NOT NULL DEFAULT 0,
    locked_until         TIMESTAMPTZ,
    created_at           TIMESTAMPTZ NOT NULL DEFAULT now(),
    updated_at           TIMESTAMPTZ NOT NULL DEFAULT now(),
    CONSTRAINT uq_users_phone UNIQUE (phone),
    CONSTRAINT chk_users_phone CHECK (phone ~ '^0[0-9]{9}$')
);

-- Chỉ lưu mã băm của token, lộ database cũng không đăng nhập được bằng dữ liệu này
CREATE TABLE sessions (
    id         UUID PRIMARY KEY DEFAULT uuidv7(),
    user_id    UUID NOT NULL REFERENCES users (id) ON DELETE CASCADE,
    token_hash BYTEA NOT NULL,
    expires_at TIMESTAMPTZ NOT NULL,
    created_at TIMESTAMPTZ NOT NULL DEFAULT now(),
    CONSTRAINT uq_sessions_token_hash UNIQUE (token_hash)
);
CREATE INDEX idx_sessions_user_id ON sessions (user_id);

-- is_system: nhóm Quản trị, luôn có mọi quyền, không sửa quyền và không xóa được
CREATE TABLE permission_groups (
    id         UUID PRIMARY KEY DEFAULT uuidv7(),
    name       TEXT NOT NULL,
    is_system  BOOLEAN NOT NULL DEFAULT FALSE,
    created_at TIMESTAMPTZ NOT NULL DEFAULT now(),
    updated_at TIMESTAMPTZ NOT NULL DEFAULT now(),
    CONSTRAINT uq_permission_groups_name UNIQUE (name)
);

CREATE TABLE permission_group_users (
    group_id   UUID NOT NULL REFERENCES permission_groups (id) ON DELETE CASCADE,
    user_id    UUID NOT NULL REFERENCES users (id) ON DELETE CASCADE,
    created_at TIMESTAMPTZ NOT NULL DEFAULT now(),
    PRIMARY KEY (group_id, user_id)
);
CREATE INDEX idx_permission_group_users_user_id ON permission_group_users (user_id);

-- screen_code trùng với mã trong backend/src/auth/screen.rs
CREATE TABLE permission_group_screens (
    group_id    UUID NOT NULL REFERENCES permission_groups (id) ON DELETE CASCADE,
    screen_code TEXT NOT NULL,
    can_view    BOOLEAN NOT NULL,
    can_create  BOOLEAN NOT NULL,
    can_update  BOOLEAN NOT NULL,
    can_delete  BOOLEAN NOT NULL,
    PRIMARY KEY (group_id, screen_code),
    CONSTRAINT chk_permission_group_screens_view
        CHECK (can_view OR NOT (can_create OR can_update OR can_delete))
);

CREATE TABLE audit_logs (
    id          UUID PRIMARY KEY DEFAULT uuidv7(),
    user_id     UUID NOT NULL REFERENCES users (id),
    action      TEXT NOT NULL,
    entity      TEXT NOT NULL,
    entity_id   UUID NOT NULL,
    before_data JSONB,
    after_data  JSONB,
    created_at  TIMESTAMPTZ NOT NULL DEFAULT now()
);
CREATE INDEX idx_audit_logs_user_id ON audit_logs (user_id);
CREATE INDEX idx_audit_logs_entity ON audit_logs (entity, entity_id);

INSERT INTO permission_groups (name, is_system) VALUES ('Quản trị', TRUE);
