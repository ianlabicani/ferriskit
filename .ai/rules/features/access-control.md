---
paths:
    - 'src/features/access_control/**'
    - 'src/models/user.rs'
    - 'tests/access_control/**'
    - 'tests/access_control_concurrency.rs'
---

# AccessControl

FerrisKit's canonical feature: copy its shape for a new one. Code in `src/features/access_control/`, tests in `tests/access_control/` and `tests/access_control_concurrency.rs`.

## Vocabulary

- **Role**, **Permission**: `roles` and `permissions`, each with a unique `name` and `is_protected`.
- **Role permission**, **role assignment**: the join rows `permission_role` and `role_user`. Users get permissions only through roles.
- **Protected record**: a role, permission, or user with `is_protected`, created only by `BootstrapAccessControlAction`.
- **System permission**: `SystemPermission` (`manage roles resource`, `manage permissions resource`, `assign permissions`, `assign roles`). **Super admin**: a holder of the protected `super-admin` role (`SUPER_ADMIN`). There is no bypass: a super admin holds exactly the role's permissions. Only a permission without which nobody could recover or change who may do what is a system permission. Viewing an audit log or exporting a report is an ordinary permission: its own feature's seeder creates it and grants it to `super-admin`.
- **Actor**: `Actor`, the user an Action acts for (`.ai/rules/actions.md`).

## Invariants

| Rule | Error (`AccessControlError`) | Where |
| --- | --- | --- |
| The protected marker never changes | `ProtectionMarkerCannotBeChanged` | `creating`/`updating` hooks on Role, Permission, User |
| Only the bootstrap creates a protected record; an unprotected system record stops it | `ProtectionMarkerCannotBeChanged`, `SystemRecordIsNotProtected` | `creating` hooks check the bootstrap's task-local scope; the bootstrap |
| A protected role or permission cannot be renamed or deleted | `ProtectedRoleCannotBeRenamed`, `ProtectedPermissionCannotBeRenamed`, `ProtectedRoleCannotBeDeleted`, `ProtectedPermissionCannotBeDeleted` | hooks |
| A role held by users, or a permission granted to roles, cannot be deleted | `RoleIsInUse`, `PermissionIsInUse` | `deleting` hooks |
| A permission granted to roles cannot be renamed: checks go by name, so every one of those roles would gain the new one | `GrantedPermissionCannotBeRenamed` | `updating` hook |
| Changes to who may do what wait for each other, so an actor losing a role cannot hand it on in the same moment | `RoleExceedsActorPermissions`, or a 403 | `lock_grants`, first in every Action that assigns, grants, deletes, or renames a permission; `SyncUserRolesAction` and `SyncRolePermissionsAction` then ask the policy again |
| A protected account cannot be deleted | `ProtectedAccountCannotBeDeleted` | User `deleting` hook |
| A protected role keeps every protected permission | (re-added, not refused; the page shows them checked and disabled) | `SyncRolePermissionsAction` |
| The last super admin cannot lose the role or be deleted, under concurrent writes too | `LastSuperAdminCannotBeRemoved` | `ensure_super_admin_remains_without`, from `SyncUserRolesAction` and the User `deleting` hook; it locks the `super-admin` row |
| An actor adds or removes only roles whose every permission they hold (`assign permissions` holders exempt) | `RoleExceedsActorPermissions` | `SyncUserRolesAction` |

## Actions

`CreateRoleAction`, `UpdateRoleAction`, `DeleteRoleAction`, `CreatePermissionAction`, `UpdatePermissionAction`, `DeletePermissionAction`, `SyncRolePermissionsAction`, `SyncUserRolesAction`, `BootstrapAccessControlAction` (run by the `access_control` seeder from `SUPER_ADMIN_*`).

## Queries

`RoleListQuery`, `PermissionListQuery` (search, 25 a page, counts), `UserRoleListQuery` (search, role filter, roles loaded, plus every assignable role: `UserRoles`), `AssignableRoleListQuery`, `AssignablePermissionListQuery` (every permission, plus the ids a role grants: `RolePermissions`), `RoleQuery` (one role by id, or a 404), which the MCP tools use, and `RoleWithPermissionsQuery` (the same with its permissions), which the MCP resource uses.

## Tests

Every rule above has a test in `tests/access_control/` (`invariants.rs`, `actions.rs`, `bootstrap.rs`). The last-super-admin rule also has a property test (`last_super_admin.rs`) and a race between committed transactions (`tests/access_control_concurrency.rs`, Postgres).
