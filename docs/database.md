# Database reference

The backend expects PostgreSQL database `crab_cafe` at `127.0.0.1:5432`, with development user `crab` and password `change_me`.

## Existing PostgreSQL server

If the role/database do not exist, connect as your PostgreSQL administrator and run these once:

```sql
CREATE ROLE crab WITH LOGIN PASSWORD 'change_me';
CREATE DATABASE crab_cafe OWNER crab;
```

Apply the schema only to a fresh, empty database:

```sh
psql -h 127.0.0.1 -p 5432 -U crab -d crab_cafe -W \
  -v ON_ERROR_STOP=1 --single-transaction -f postgres/init.sql

psql -h 127.0.0.1 -p 5432 -U crab -d crab_cafe -W \
  -v ON_ERROR_STOP=1 --single-transaction -f postgres/seed.sql
```

Enter `change_me` at each password prompt. On a Homebrew system where `psql` is not on `PATH`, its executable may be `/opt/homebrew/opt/libpq/bin/psql`.

Do not reapply the fresh schema to the existing development database. Its tables already exist. The seed preserves existing menu rows with the same IDs.

## Tables

`postgres/init.sql` mirrors the column names, types, and relationships currently used by the backend.

| Table | Columns | Purpose |
| --- | --- | --- |
| `users` | `id`, `email`, `password_hash` | User identities and Argon2 hashes |
| `menu` | `id`, `name`, `price` | Available coffees and decimal prices |
| `sessions` | `token_hash`, `user_id`, `expires_at` | Login tokens with expiration timestamps |
| `orders` | `id`, `user_id` | Parent order associated with a user |
| `order_items` | `id`, `order_id`, `coffee_name`, `amount`, `price` | Coffee snapshot, quantity, and line total |

Integer IDs are generated automatically. `users.email` is unique and cannot be blank. `sessions.token_hash` is the primary key; despite the name, the current login handler stores the returned token directly.

`menu.price` is `NUMERIC(6,2)` and must be nonnegative. `order_items.price` is `NUMERIC(10,2)`, and `amount` must be positive. `sessions.expires_at` is `TIMESTAMPTZ`.

Relationships:

```text
users ──< sessions
users ──< orders ──< order_items
```

Order items store the coffee name as a snapshot, rather than a foreign key to `menu`. The current schema permits a null `orders.user_id`, although the order handler supplies it.

## Inspect the database

```sh
psql -h 127.0.0.1 -p 5432 -U crab -d crab_cafe -W
```

Inside `psql`:

```sql
\dt
\d users
\d sessions
SELECT id, email FROM users;
SELECT id, name, price FROM menu ORDER BY id;
\q
```

## Test cleanup

Foreign keys require cleanup from children to parents. In tests, bind the email through SQLx rather than constructing SQL with string interpolation:

```sql
BEGIN;
DELETE FROM order_items
WHERE order_id IN (
    SELECT id FROM orders WHERE user_id IN (
        SELECT id FROM users WHERE email = 'your-test-user@example.com'
    )
);
DELETE FROM orders
WHERE user_id IN (SELECT id FROM users WHERE email = 'your-test-user@example.com');
DELETE FROM sessions
WHERE user_id IN (SELECT id FROM users WHERE email = 'your-test-user@example.com');
DELETE FROM users WHERE email = 'your-test-user@example.com';
COMMIT;
```

Replace that email only with the user your test successfully created. These foreign keys do not automatically cascade deletes in the current schema.

## Historical migrations

The files in `migrations/` are preserved as development history. They are not a complete replayable setup for the present backend:

- `202611220001_create_order_schema.sql` references a `coffee` table that is absent and uses different order/item columns.
- The current handlers use `menu`, `orders.user_id`, and `order_items.coffee_name`, `amount`, and `price`.
- The later user and session migrations describe their corresponding current tables.

Use `postgres/init.sql` for a fresh install. The application does not run migrations automatically, and this commit does not modify an existing database.
