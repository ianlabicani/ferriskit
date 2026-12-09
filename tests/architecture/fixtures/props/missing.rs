use ts_rs::{Config, TS};

#[derive(Serialize, TS)]
pub struct RoleIndexProps {
    pub roles: Vec<RoleRow>,
}

#[derive(Serialize, TS)]
pub struct RoleRow {
    pub id: u64,
}

#[derive(TS)]
pub enum RoleKind {
    System,
}

pub fn typescript() -> String {
    let config = Config::new();
    RoleIndexProps::decl(&config)
}
