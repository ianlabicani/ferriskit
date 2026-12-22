use laravel::pagination::Paginator;
use laravel::str::Uuid;

use super::models::{Permission, Role};
use crate::models::User;

const PER_PAGE: u64 = 25;

/// Roles by name, 25 a page (the request's `?page=` when `page` is `None`), each with how many permissions it grants and users hold it.
pub struct RoleListQuery;

impl RoleListQuery {
    pub async fn handle(&self, search: Option<&str>, page: Option<u64>) -> laravel::Result<Paginator<Role>> {
        Ok(Role::query()
            .filter(search.map(|search| Role::name.contains(search)))
            .with_count(Role::permissions)
            .with_count(Role::users)
            .order_by(Role::name)
            .paginate(PER_PAGE)
            .page(page)
            .await?
            .with_query_string())
    }
}

/// Permissions by name, 25 a page, each with how many roles grant it.
pub struct PermissionListQuery;

impl PermissionListQuery {
    pub async fn handle(&self, search: Option<&str>, page: Option<u64>) -> laravel::Result<Paginator<Permission>> {
        Ok(Permission::query()
            .filter(search.map(|search| Permission::name.contains(search)))
            .with_count(Permission::roles)
            .order_by(Permission::name)
            .paginate(PER_PAGE)
            .page(page)
            .await?
            .with_query_string())
    }
}

/// A page of users with their roles, and every role they could be given.
pub struct UserRoles {
    pub users: Paginator<User>,
    pub assignable: Vec<Role>,
}

/// Users by name, 25 a page, with their roles, matching a name or email search and a role; and
/// every role, for assigning.
pub struct UserRoleListQuery;

impl UserRoleListQuery {
    pub async fn handle(
        &self,
        search: Option<&str>,
        role: Option<Uuid>,
        page: Option<u64>,
    ) -> laravel::Result<UserRoles> {
        let users =
            User::query().filter(search.map(|search| User::name.contains(search) | User::email.contains(search)));
        let users = match role {
            Some(role) => users.has_where(User::roles, Role::id.eq(role)),
            None => users,
        };
        Ok(UserRoles {
            users: users
                .with(User::roles)
                .order_by(User::name)
                .paginate(PER_PAGE)
                .page(page)
                .await?
                .with_query_string(),
            assignable: AssignableRoleListQuery.handle().await?,
        })
    }
}

/// Every role, by name, for choosing which to assign.
pub struct AssignableRoleListQuery;

impl AssignableRoleListQuery {
    pub async fn handle(&self) -> laravel::Result<Vec<Role>> {
        Role::query().order_by(Role::name).get().await
    }
}

/// What a role grants, and every permission it could, by name.
pub struct RolePermissions {
    pub granted: Vec<Uuid>,
    pub assignable: Vec<Permission>,
}

/// Every permission, by name, for choosing which `role` grants, with the ones it grants now.
pub struct AssignablePermissionListQuery;

impl AssignablePermissionListQuery {
    pub async fn handle(&self, role: &Role) -> laravel::Result<RolePermissions> {
        let granted = role
            .permissions()
            .get()
            .await?
            .iter()
            .map(|permission| permission.id)
            .collect();
        let assignable = Permission::query().order_by(Permission::name).get().await?;
        Ok(RolePermissions { granted, assignable })
    }
}

/// One role, or a 404.
pub struct RoleQuery;

impl RoleQuery {
    pub async fn handle(&self, id: Uuid) -> laravel::Result<Role> {
        Role::find_or_fail(id).await
    }
}

/// One role with its permissions loaded, or a 404.
pub struct RoleWithPermissionsQuery;

impl RoleWithPermissionsQuery {
    pub async fn handle(&self, id: Uuid) -> laravel::Result<Role> {
        Role::query()
            .filter(Role::id.eq(id))
            .with(Role::permissions)
            .first_or_fail()
            .await
    }
}
