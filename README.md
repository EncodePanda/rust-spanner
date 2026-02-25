# rust-spanner

Proof of concept: calling Google Cloud Spanner from Rust.

A minimal [Axum](https://github.com/tokio-rs/axum) web server that reads and
writes to a Spanner database using the
[gcloud-spanner](https://crates.io/crates/gcloud-spanner) crate.

## Running

Everything runs in Docker via the official [Spanner
emulator](https://cloud.google.com/spanner/docs/emulator):

```sh
docker compose up --build
```

This starts the emulator, creates the instance/database/table, and launches the
app on port 3000.

## API

**Create a user**

```sh
./scripts/create-user.sh Alice Smith
```

```
POST /user  {"first_name": "Alice", "last_name": "Smith"}
```

**List users**

```sh
./scripts/get-users.sh
```

```
GET /user
```

## Schema

```sql
CREATE TABLE Users (
  UserId    STRING(36)  NOT NULL,
  FirstName STRING(100),
  LastName  STRING(100)
) PRIMARY KEY (UserId)
```
