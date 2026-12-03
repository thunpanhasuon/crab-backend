# Crab Backend

A coffee shop API built by [Suon Thunpanha](https://github.com/thunpanhasuon) while learning Rust. The backend uses Axum, SQLx, and PostgreSQL, with Argon2 password hashing and database-backed login sessions.

This repository contains the backend. The separately developed terminal UI is excluded from this branch and its Git history.

## Features

- Register users and return `409 Conflict` for an existing email.
- Log in with an email and password to receive a session token valid for 24 hours.
- List coffees and their prices.
- Create an order using a bearer token.
- Retrieve an order item by its ID.

Order and payment workflows are still under development. See the documented [current limitations](docs/api.md#current-limitations).

## Requirements

- A recent stable Rust toolchain with Cargo and Rust 2024 edition support.
- PostgreSQL (the development Dockerfile uses PostgreSQL 18).
- The `psql` command for database setup, or access to it inside a PostgreSQL container.

## Run locally

The current application and integration tests use this development connection directly in the source:

```text
postgresql://crab:change_me@127.0.0.1:5432/crab_cafe
```

`DATABASE_URL` is not read by the application yet. These are local development credentials; configure the connection in `src/main.rs` and the integration tests if your local database uses different values.

For a fresh Docker database, run from the repository root:

```sh
docker run --name crab-cafe-db \
  -e POSTGRES_USER=crab \
  -e POSTGRES_PASSWORD=change_me \
  -e POSTGRES_DB=crab_cafe \
  -p 127.0.0.1:5432:5432 \
  -v "$PWD/postgres/init.sql:/docker-entrypoint-initdb.d/01-schema.sql:ro" \
  -v "$PWD/postgres/seed.sql:/docker-entrypoint-initdb.d/02-seed.sql:ro" \
  -d postgres:18-alpine
```

Initialization runs only when the container starts with an empty database directory. If PostgreSQL already occupies port `5432`, use that server and follow [database setup](docs/database.md) instead of starting a second server on the same port.

Start the API:

```sh
cargo run --locked --bin crab-cafe
```

The server listens on `0.0.0.0:3000`. Its local base URL is `http://localhost:3000/api/v1`.

## Try the API

Register with a new email:

```sh
curl -i http://localhost:3000/api/v1/users \
  -H 'Content-Type: application/json' \
  -d '{"email":"hello@example.com","password":"testpassword"}'
```

Log in and copy the `token` from the response:

```sh
curl -i http://localhost:3000/api/v1/login \
  -H 'Content-Type: application/json' \
  -d '{"email":"hello@example.com","password":"testpassword"}'
```

List coffees:

```sh
curl http://localhost:3000/api/v1/coffees
```

Create an order using a coffee ID returned by the menu:

```sh
curl -i http://localhost:3000/api/v1/orders \
  -H 'Content-Type: application/json' \
  -H 'Authorization: Bearer REPLACE_WITH_LOGIN_TOKEN' \
  -d '{"coffees_id":1,"quantity":2}'
```

Read the created item using its response `id`:

```sh
curl http://localhost:3000/api/v1/orders/1
```

See [API documentation](docs/api.md) for response bodies, authentication behavior, and status codes.

## Checks and tests

Compile the backend and tests without running database operations:

```sh
cargo check --locked --all-targets
```

Run the integration tests against a disposable development database with the schema and menu seed installed:

```sh
cargo test --locked --tests
```

The tests connect directly to PostgreSQL. The order test currently uses `kevin@gmail.com`, coffee ID `1`, and quantity `100`, and leaves its created user, session, and order records behind. Re-running it against the same database can produce `409`. The login test removes its session and user; other registration tests perform their own cleanup. The database-error test intentionally connects to port `0` and expects `500`.

## Project layout

```text
src/main.rs                 HTTP routes and database pool
src/lib.rs                  Public handler modules for integration tests
src/handler/users.rs        Registration, password verification, sessions
src/handler/coffees.rs      Coffee listing
src/handler/orders.rs       Order creation and item lookup
src/handler/schema/         Coffee and order response structs
tests/                      Integration tests calling handlers directly
postgres/init.sql           Fresh-database schema matching current queries
postgres/seed.sql           Sample coffee menu
migrations/                 Historical SQL migrations
docs/api.md                 Endpoint reference and current behavior
docs/database.md            Schema, setup, and cleanup reference
```

The historical migrations do not recreate the current order schema. Use `postgres/init.sql` for a fresh database; see [the migration notes](docs/database.md#historical-migrations).
