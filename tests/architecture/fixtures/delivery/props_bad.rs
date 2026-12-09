#[derive(Serialize, TS)]
pub struct AccountProps {
    pub user: User,
    pub roles: Vec<Role>,
    pub password: String,
    pub api_token: Option<String>,
    pub name: String,
}

#[derive(Serialize, TS)]
pub struct RoleRow {
    pub id: u64,
    pub permissions_count: u64,
}
