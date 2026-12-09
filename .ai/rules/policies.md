---
paths:
    - 'src/features/*/policies.rs'
---

# Policies

The canonical policies are `RolePolicy` and `PermissionPolicy` in `src/features/access_control/policies.rs`.

## Authorize by permission only

An ability answers with `has_permission(user, SystemPermission::..)`. Never compare a role name, never reference `SUPER_ADMIN`, and never add a bypass: a super admin holds exactly its role's permissions. **Checked** by `policies_decide_by_permission` (`Role::name`, `SUPER_ADMIN`, or any string literal in a policy body).

```rust
#[policy]
impl RolePolicy {
    pub async fn update(user: &User) -> laravel::Result<bool> {
        has_permission(user, ManageRoles).await
    }
}
```

## Name resource and workflow permissions apart

CRUD on a resource is `manage {plural} resource`; any other ability gets its own verb permission (`assign permissions`, `assign roles`).

## Take a record only when the answer differs per record

AccessControl's abilities take no record (`()`), so handlers pass `()` and pages get abilities once. When the answer depends on the record, take it as the second argument. The example is `UserPolicy` (`src/features/accounts/policies.rs`), an identity check on the user's own account:

```rust
pub async fn delete(user: &User, account: &User) -> laravel::Result<bool> {
    Ok(user.id == account.id && !account.is_protected)
}
```
