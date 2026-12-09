use ts_rs::{Config, TS};

#[derive(Serialize, TS)]
pub struct RoleIndexProps {
    pub roles: Vec<RoleRow>,
}

#[derive(Serialize, ts_rs::TS)]
pub struct RoleRow {
    pub id: u64,
}

#[derive(Serialize)]
pub struct NotSentAsTypes;

pub fn typescript() -> String {
    let config = Config::new();
    let declarations = [RoleIndexProps::decl(&config), <RoleRow as TS>::decl(&config)];
    declarations.join("\n")
}
