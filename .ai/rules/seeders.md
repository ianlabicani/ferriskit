---
paths:
    - 'database/seeders/**'
---

# Seeders

## Seed through the domain

A seeder writes through the same models, hooks, and Actions as every other caller. The `access_control` seeder only reads `SUPER_ADMIN_*` (`src/config/access_control.rs`) and calls `BootstrapAccessControlAction`, which creates the missing protected records and reuses existing ones. No seeder writes `is_protected`.

## Make every seeder safe to run again

Running a seeder twice changes nothing: look records up before creating them, and set a default only on a record the seeder just created, so a re-run never overwrites what an admin has since changed.

## Let each feature seed its own permissions

A feature seeds its own permissions and grants them to the `super-admin` role through `SyncRolePermissionsAction`. They are not `SystemPermission`s and are not protected unless access control cannot be administered without them.
