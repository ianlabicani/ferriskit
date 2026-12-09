---
paths:
    - 'src/features/*/models.rs'
    - 'src/models/**'
---

# Factories

## Keep the factory beside its model

Each model has a `#[factory(Model)] pub struct {Model}Factory;` in the same file, re-exported with the model. Use `fake.unique()` for unique columns. A factory never sets `is_protected` or any other marker only the domain may set; protected records come from the bootstrap (`BootstrapAccessControlAction`). Factories are exempt from the write-path check.
