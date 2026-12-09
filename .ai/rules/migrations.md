---
paths:
    - 'database/migrations/**'
---

# Migrations

## Generate them

Create each migration with `laravel make:migration {name}`, so it gets a UTC timestamp. Migrations are Rust files using the schema builder (`tx.schema().create(..)`, `.alter(..)`); keep one table change per file, because MySQL commits each DDL statement.

## Expand, then contract

Code already running meets the new schema when the migration runs. Add before you use, and stop using before you drop: add a nullable or defaulted column in one change, backfill and switch the code in later ones, and drop or rename the old column only after the code stopped using it.

## Give guarded tables safe foreign keys

Cascade a delete only from a parent whose `deleting` hook already enforces what the child rows protect (`.ai/rules/domain.md`). Otherwise use `restrict_on_delete()`.
