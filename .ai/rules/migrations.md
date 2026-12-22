---
paths:
    - 'database/migrations/**'
---

# Migrations

## Generate them

Create each migration with `laravel make:migration {name}`, so it gets a UTC timestamp. Migrations are Rust files using the schema builder (`tx.schema().create(..)`, `.alter(..)`); keep one table change per file, because MySQL commits each DDL statement.

## Key every model's table by UUID

A model's table starts with `table.uuid("id").primary()`, never `table.id()`, and a column that points at one is `foreign_uuid(..)`. An auto-incrementing id in a URL lets anyone count records and guess their neighbours. Framework tables without a model, such as `jobs`, keep their own keys.

## Expand, then contract

Code already running meets the new schema when the migration runs. Add before you use, and stop using before you drop: add a nullable or defaulted column in one change, backfill and switch the code in later ones, and drop or rename the old column only after the code stopped using it.

## Give guarded tables safe foreign keys

Cascade a delete only from a parent whose `deleting` hook already enforces what the child rows protect (`.ai/rules/domain.md`). Otherwise use `restrict_on_delete()`. **Checked** by `cascades_have_a_recorded_reason`: a cascade is recorded with its reason in `tests/architecture/migrations.rs`.
