# Feature rule file format

Each feature's model lives in `.ai/rules/features/{feature}.md`, scaffolded by `laravel make:feature`. Keep its three sections in this order.

## Vocabulary

```md
- **Role**: a named set of permissions assigned to users (`Role`).
  _Avoid_: group, user type
- **Protected record**: a role, permission, or user with `is_protected = true`, created only by the bootstrap.
```

- **Be opinionated.** When multiple words exist for the same concept, pick the one the code uses and list the others under `_Avoid_`.
- **Keep definitions tight.** One sentence. Define what it IS, not what it does.
- **Only business terms.** General programming concepts (timeouts, error types, utility patterns) don't belong, even when the feature uses them a lot.

## Rules

```md
| Rule                                       | Where                                          |
| ------------------------------------------ | ---------------------------------------------- |
| A role assigned to users cannot be deleted | `Role`'s `deleting` hook returns `RoleIsInUse` |
```

- One row per rule that must hold for every caller, independent of who is asking.
- **Where** names the model hook or the Action that enforces it, and the error variant it returns. When the rule is applied silently, say so.

## Actions and Queries

```md
- `DeleteRoleAction`: refuses a role in use.
- `RoleListQuery`: by name, 15 a page.
```

Name every Action, Query, and error variant exactly; `feature_rule_files_are_complete` checks this. `laravel make:action` and `laravel make:query` add the line for you to finish.
