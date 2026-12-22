//! Property: whatever sequence of role changes and deletions runs, a super admin remains, and an
//! operation is refused exactly when a simple model of the rules says it must be.

use std::collections::BTreeSet;

use app::features::access_control::{
    AccessControlError, Actor, BootstrapAccessControlAction, Permission, Role, SUPER_ADMIN, SyncUserRolesAction,
    SystemPermission,
};
use app::models::User;
use laravel::db;
use laravel::str::Uuid;
use laravel::testing::prelude::*;
use proptest::prelude::*;
use proptest::strategy::ValueTree;
use proptest::test_runner::{Config, TestRunner};

const USERS: usize = 4;
const CASES: u32 = 48;

#[derive(Debug, Clone, Copy)]
enum Operation {
    Assign(usize),
    Remove(usize),
    Delete(usize),
}

fn operations() -> impl Strategy<Value = Vec<Operation>> {
    let user = 0..USERS;
    prop::collection::vec(
        prop_oneof![
            user.clone().prop_map(Operation::Assign),
            user.clone().prop_map(Operation::Remove),
            user.prop_map(Operation::Delete),
        ],
        1..12,
    )
}

/// What the rules predict: who holds super-admin, and who is gone. User 0 is the protected root.
#[derive(Default)]
struct Model {
    holders: BTreeSet<usize>,
    deleted: BTreeSet<usize>,
}

impl Model {
    fn expect(&mut self, operation: Operation) -> Option<AccessControlError> {
        let last = |holders: &BTreeSet<usize>, user| holders.len() == 1 && holders.contains(&user);
        match operation {
            Operation::Assign(user) => {
                self.holders.insert(user);
                None
            }
            Operation::Remove(user) if last(&self.holders, user) => {
                Some(AccessControlError::LastSuperAdminCannotBeRemoved)
            }
            Operation::Remove(user) => {
                self.holders.remove(&user);
                None
            }
            Operation::Delete(0) => Some(AccessControlError::ProtectedAccountCannotBeDeleted),
            Operation::Delete(user) if last(&self.holders, user) => {
                Some(AccessControlError::LastSuperAdminCannotBeRemoved)
            }
            Operation::Delete(user) => {
                self.holders.remove(&user);
                self.deleted.insert(user);
                None
            }
        }
    }
}

#[laravel::test]
async fn a_super_admin_always_remains(_app: Application) -> laravel::Result<()> {
    let mut runner = TestRunner::new(Config {
        cases: CASES,
        ..Config::default()
    });
    for _ in 0..CASES {
        let case = operations().new_tree(&mut runner).expect("a generated case").current();
        let outcome = db::transaction(async |_| {
            run(&case).await?;
            // Roll the case back so the next one starts from the same state.
            Err::<(), _>(laravel::Error::msg("rolled back"))
        })
        .await;
        let error = outcome.expect_err("every case rolls back");
        assert_eq!(error.to_string(), "rolled back", "case {case:?} failed: {error:?}");
    }
    Ok(())
}

async fn run(case: &[Operation]) -> laravel::Result<()> {
    let root = BootstrapAccessControlAction
        .handle("Root", "root@example.com", "password")
        .await?;
    let super_admin = Role::query().filter(Role::name.eq(SUPER_ADMIN)).first_or_fail().await?;
    let assigner = Role::factory().create().await?;
    assigner
        .permissions()
        .attach(
            &Permission::query()
                .filter(Permission::name.is_in([
                    SystemPermission::AssignPermissions.name(),
                    SystemPermission::AssignRoles.name(),
                ]))
                .get()
                .await?,
        )
        .await?;
    let operator = User::factory().create().await?;
    operator.roles().attach([&assigner]).await?;
    let actor = Actor::trusted(operator);

    let mut users = vec![root];
    for _ in 1..USERS {
        users.push(User::factory().create().await?);
    }
    let mut model = Model {
        holders: BTreeSet::from([0]),
        ..Model::default()
    };

    for &operation in case {
        let (Operation::Assign(index) | Operation::Remove(index) | Operation::Delete(index)) = operation;
        if model.deleted.contains(&index) {
            continue;
        }
        let user = &users[index];
        let expected = model.expect(operation);
        let result = match operation {
            Operation::Assign(_) => SyncUserRolesAction.handle(&actor, user, &[super_admin.id]).await,
            Operation::Remove(_) => SyncUserRolesAction.handle(&actor, user, &[]).await,
            Operation::Delete(_) => user.clone().delete().await,
        };
        let refused = result.err().map(|error| {
            error
                .downcast_ref::<AccessControlError>()
                .cloned()
                .unwrap_or_else(|| panic!("{operation:?}: {error:?}"))
        });
        assert_eq!(refused, expected, "{operation:?} in {case:?}");

        let holders: BTreeSet<Uuid> = super_admin.users().get().await?.iter().map(|user| user.id).collect();
        let predicted: BTreeSet<Uuid> = model.holders.iter().map(|&index| users[index].id).collect();
        assert_eq!(holders, predicted, "holders after {operation:?} in {case:?}");
        assert!(!holders.is_empty(), "no super admin after {operation:?} in {case:?}");
    }
    Ok(())
}
