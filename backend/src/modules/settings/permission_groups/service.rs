use std::collections::BTreeSet;

use sqlx::{PgConnection, PgPool};
use uuid::Uuid;

use super::{
    model::{GroupRow, PermissionGroup, PermissionGroupInput, PermissionGroupSummary},
    repo,
};
use crate::{
    auth::{
        model::CurrentUser,
        permission::{self, Permissions, ScreenPermissions},
    },
    error::AppError,
    shared::{
        audit::{self, AuditEntry},
        pagination::PageQuery,
    },
};

const DUPLICATE_NAME: &str = "Đã có nhóm quyền tên này";
const STRONGER_GROUP: AppError =
    AppError::Forbidden("Bạn chỉ được quản lý nhóm có quyền không vượt quá quyền của mình");

pub async fn list(db: &PgPool, page: &PageQuery) -> Result<Vec<PermissionGroupSummary>, AppError> {
    Ok(repo::list(db, page.limit(), page.offset()).await?)
}

pub async fn get_by_id(db: &PgPool, id: Uuid) -> Result<PermissionGroup, AppError> {
    let mut connection = db.acquire().await?;
    let row = repo::find_by_id(&mut *connection, id)
        .await?
        .ok_or(AppError::NotFound)?;
    load_details(&mut connection, row).await
}

pub async fn create(
    db: &PgPool,
    actor: &CurrentUser,
    input: PermissionGroupInput,
) -> Result<PermissionGroup, AppError> {
    // Bước 1: Validate
    let name = validate_name(&input.name)?;
    let permissions = permission::validate(input.permissions)?;
    if !actor.permissions.covers_screens(&permissions) {
        return Err(STRONGER_GROUP);
    }

    // Bước 2: Lưu nhóm, người, quyền và ghi nhật ký
    let mut tx = db.begin().await?;
    let id = repo::insert(&mut *tx, name)
        .await
        .map_err(|error| AppError::on_unique(error, DUPLICATE_NAME))?;
    repo::insert_permissions(&mut *tx, id, &permissions).await?;
    replace_users(&mut tx, id, &input.user_ids).await?;
    let after = load_by_id(&mut tx, id).await?;
    record(&mut tx, actor, "create", None, Some(&after)).await?;
    tx.commit().await?;

    Ok(after)
}

/// Lưu cả tên, người và quyền. Quyền mới có hiệu lực ngay ở request kế tiếp của họ.
pub async fn update(
    db: &PgPool,
    actor: &CurrentUser,
    id: Uuid,
    input: PermissionGroupInput,
) -> Result<PermissionGroup, AppError> {
    // Bước 1: Validate
    let name = validate_name(&input.name)?;
    let permissions = permission::validate(input.permissions)?;

    // Bước 2: Kiểm tra người sửa không đụng tới nhóm mạnh hơn mình
    let mut tx = db.begin().await?;
    let before = lock_manageable(&mut tx, actor, id).await?;
    if !actor.permissions.covers_screens(&permissions) {
        return Err(STRONGER_GROUP);
    }

    // Bước 3: Lưu. Nhóm Quản trị chỉ đổi được danh sách người
    if !before.is_system {
        repo::update_name(&mut *tx, id, name)
            .await
            .map_err(|error| AppError::on_unique(error, DUPLICATE_NAME))?;
        repo::delete_permissions(&mut *tx, id).await?;
        repo::insert_permissions(&mut *tx, id, &permissions).await?;
    }
    replace_users(&mut tx, id, &input.user_ids).await?;
    if before.is_system {
        ensure_admin_remains(&mut tx).await?;
    }

    // Bước 4: Ghi nhật ký
    let after = load_by_id(&mut tx, id).await?;
    record(&mut tx, actor, "update", Some(&before), Some(&after)).await?;
    tx.commit().await?;

    Ok(after)
}

pub async fn remove(db: &PgPool, actor: &CurrentUser, id: Uuid) -> Result<(), AppError> {
    let mut tx = db.begin().await?;
    let before = lock_manageable(&mut tx, actor, id).await?;
    if before.is_system {
        return Err(AppError::validation("Không xóa được nhóm Quản trị"));
    }
    repo::delete(&mut *tx, id).await?;
    record(&mut tx, actor, "delete", Some(&before), None).await?;
    tx.commit().await?;
    Ok(())
}

/// Luôn phải còn ít nhất 1 quản trị đang hoạt động, nếu không thì không ai vào sửa quyền được nữa.
/// Gọi sau khi ghi, trong cùng transaction. Khóa nhóm để hai người không khóa lẫn nhau cùng lúc.
pub async fn ensure_admin_remains(connection: &mut PgConnection) -> Result<(), AppError> {
    let group_id = repo::lock_system_group(&mut *connection).await?;
    if repo::count_active_users(&mut *connection, group_id).await? == 0 {
        return Err(AppError::validation(
            "Phải còn ít nhất 1 người quản trị đang hoạt động",
        ));
    }
    Ok(())
}

async fn lock_manageable(
    connection: &mut PgConnection,
    actor: &CurrentUser,
    id: Uuid,
) -> Result<PermissionGroup, AppError> {
    let row = repo::lock_by_id(&mut *connection, id)
        .await?
        .ok_or(AppError::NotFound)?;
    let group = load_details(connection, row).await?;
    let group_permissions = Permissions {
        is_admin: group.is_system,
        screens: group.permissions.clone(),
    };
    if !actor.permissions.covers(&group_permissions) {
        return Err(STRONGER_GROUP);
    }
    Ok(group)
}

async fn load_by_id(connection: &mut PgConnection, id: Uuid) -> Result<PermissionGroup, AppError> {
    let row = repo::find_by_id(&mut *connection, id)
        .await?
        .ok_or(AppError::NotFound)?;
    load_details(connection, row).await
}

async fn load_details(
    connection: &mut PgConnection,
    row: GroupRow,
) -> Result<PermissionGroup, AppError> {
    let permissions: ScreenPermissions = if row.is_system {
        Permissions::admin().screens
    } else {
        repo::list_permissions(&mut *connection, row.id).await?
    };
    Ok(PermissionGroup {
        user_ids: repo::list_user_ids(&mut *connection, row.id).await?,
        id: row.id,
        name: row.name,
        is_system: row.is_system,
        permissions,
    })
}

async fn replace_users(
    connection: &mut PgConnection,
    group_id: Uuid,
    user_ids: &[Uuid],
) -> Result<(), AppError> {
    let unique: Vec<Uuid> = user_ids
        .iter()
        .copied()
        .collect::<BTreeSet<_>>()
        .into_iter()
        .collect();
    repo::delete_users(&mut *connection, group_id).await?;
    repo::insert_users(&mut *connection, group_id, &unique)
        .await
        .map_err(|error| match error.as_database_error() {
            Some(source) if source.is_foreign_key_violation() => {
                AppError::validation("Có người dùng không còn tồn tại")
            }
            _ => AppError::Database(error),
        })
}

async fn record(
    connection: &mut PgConnection,
    actor: &CurrentUser,
    action: &str,
    before: Option<&PermissionGroup>,
    after: Option<&PermissionGroup>,
) -> Result<(), AppError> {
    let Some(group) = after.or(before) else {
        return Ok(());
    };
    audit::record(
        connection,
        AuditEntry {
            user_id: actor.id,
            action,
            entity: "permission_groups",
            entity_id: group.id,
            before: before.map(audit::snapshot).transpose()?.flatten(),
            after: after.map(audit::snapshot).transpose()?.flatten(),
        },
    )
    .await?;
    Ok(())
}

fn validate_name(name: &str) -> Result<&str, AppError> {
    let name = name.trim();
    match name.chars().count() {
        1..=100 => Ok(name),
        _ => Err(AppError::validation("Tên nhóm phải từ 1 đến 100 ký tự")),
    }
}
