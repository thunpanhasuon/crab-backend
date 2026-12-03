# API reference

Base URL: `http://localhost:3000/api/v1`.

This document describes the current handlers, including behavior still under development.

## Routes

| Method | Path | Authentication | Purpose |
| --- | --- | --- | --- |
| GET | `/` (outside `/api/v1`) | None | Returns `Hello, World!` |
| POST | `/users` | None | Register a user |
| POST | `/login` | None | Create a login session |
| GET | `/coffees` | None | List coffees ordered by ID |
| POST | `/orders` | Bearer token | Create one order and one item |
| GET | `/orders/{id}` | None currently | Read an order item by item ID |

Although `main.rs` calls a route group `protected_routes`, no authentication middleware is attached. Only order creation checks the bearer token itself.

## Register: `POST /users`

Request:

```json
{"email":"hello@example.com","password":"testpassword"}
```

The password is hashed with Argon2 and a random salt before insertion. Empty or whitespace-only email/password values are rejected. Email format and password strength are not checked.

| HTTP status | JSON response |
| --- | --- |
| 201 | `{"status":"success","message":"User registered","code":201}` |
| 400 | `{"status":"error","message":"missing field","code":400}` |
| 409 | `{"status":"error","message":"Email already registered","code":409}` |
| 500 | `{"status":"error","message":"Failed to hash password","code":500}` |
| 500 | `{"status":"error","message":"Failed to register user","code":500}` |

The handler's `400` response applies to fields supplied as empty strings. Missing JSON fields, malformed JSON, or an incorrect content type are rejected by Axum before the handler, using Axum's rejection responses.

Email values are stored as supplied; the handler does not lowercase or trim stored emails. Duplicate detection relies on the database unique constraint.

## Login: `POST /login`

Request:

```json
{"email":"hello@example.com","password":"testpassword"}
```

Success (`200`):

```json
{"message":"Login successful","token":"BASE64_SESSION_TOKEN"}
```

The handler checks the stored Argon2 hash, generates 32 random bytes, encodes them with standard Base64, and stores a session expiring in 24 hours.

- `401`: unknown email or incorrect password.
- `500`: database access, stored hash parsing, randomness, or session insertion error.

These errors return a status code without the registration handler's JSON error object. Tokens are currently stored directly in the column named `token_hash`; they are not hashed before storage. There is no logout or refresh endpoint yet.

## List coffees: `GET /coffees`

Success (`200`), with sample seeded data:

```json
[
  {"id":1,"name":"Espresso","price":"2.00"},
  {"id":2,"name":"Americano","price":"2.50"}
]
```

Prices use `rust_decimal::Decimal` and serialize as strings with the current dependency settings. A database error returns `500` with plain-text error details.

## Create order: `POST /orders`

Header:

```text
Authorization: Bearer BASE64_SESSION_TOKEN
```

Request (`coffee_id` is accepted as an alias for `coffees_id`):

```json
{"coffees_id":1,"quantity":2}
```

Success (`200`):

```json
{
  "id":1,
  "order_id":1,
  "coffee":{"id":1,"name":"Espresso","price":"2.00"},
  "quantity":2,
  "unit_price":"4.00"
}
```

The response `id` identifies the order item; `order_id` identifies its parent order. The handler currently sets `unit_price` to `coffee.price × quantity`, so this field contains the line total despite its name.

| Status | Current trigger |
| --- | --- |
| 401 | Missing Authorization header |
| 404 | Coffee not found, or session absent/expired |
| 500 | Invalid header encoding, missing `Bearer ` prefix, database error, or invalid quantity rejected by the database |

Errors return bare status codes. One request creates one order containing one item.

## Read item: `GET /orders/{id}`

`id` is an **order item ID**, even though the path says `orders`.

Success (`200`):

```json
{
  "id":1,
  "order_id":1,
  "coffee_name":"Espresso",
  "amount":2,
  "price":"4.00"
}
```

Returns `404` for an absent item and `500` for a database/query mapping error. This endpoint currently does not check authentication or ownership.

## Current limitations

- Order creation uses separate inserts without a transaction; a failed item insert can leave a parent order behind.
- There is no cart, multi-item order request, payment API, or order status workflow.
- Quantities are checked by a database constraint rather than handler validation.
- Sessions store the raw token, and there is no automatic expired-session cleanup.
- Error formats differ by handler. Coffee listing currently exposes database error text.
- Database credentials and the listen address are configured in source, not environment variables.
- The historical SQL migrations differ from current handler queries. Fresh setup uses `postgres/init.sql`.
