# JokeDB

JokeDB is the BBW Ref-Card-03 infrastructure-as-code assignment and a small web application for collecting, rating and editing jokes. A single Rust executable serves a searchable HTML collection, standard forms and the versioned JSON API. Each joke belongs to a section. The home page shows the collection-wide count and average rating.

## AWS deployment

The presentation tier is the Askama HTML frontend in the browser. Nginx on public EC2 accepts HTTP on port 80 and proxies to the Axum application tier on loopback port 8080. The application connects over verified TLS to the MariaDB data tier on private RDS. SQLite remains the local default.

```mermaid
flowchart LR
    Browser["Browser · HTML and forms"] -->|HTTP 80| Nginx
    subgraph EC2["Public subnet · Ubuntu EC2"]
        Nginx -->|127.0.0.1:8080| JokeDB
    end
    JokeDB -->|MariaDB TLS 3306| RDS["Single-AZ RDS · private subnet group in two AZs"]
```

The deployment is prepared for a Learner Lab. Actual AWS provisioning, a second idempotence run on Ubuntu, live persistence evidence and priced estimates are pending. The runbook covers credentials, the reviewed OpenTofu plan, Ansible, cleanup and submission. [Deployment and submission](terraform/README.md) · [Cost scenarios](docs/costs.md)

## Run

With Nix and flakes enabled on x86-64 or AArch64 Linux:

```sh
nix run
```

Open <http://127.0.0.1:8080>. Once this revision is available upstream, the remote entry point is `nix run github:joel-furrer/ref-card-03`. Use `nix build` to produce `./result/bin/jokedb`, or `nix develop` for a shell with Cargo, rustc, Clippy, rustfmt and the SQLite CLI.

Without Nix, install a compatible stable Rust toolchain (edition 2024, Rust 1.94 or later) and a C compiler/linker for bundled SQLite. Run these commands from the checkout:

```sh
cargo build --locked --release
./target/release/jokedb
```

The executable embeds the migrations, Askama templates, stylesheet and original image. It can run from another directory. On Nix, deploy the package with its runtime closure.

## Configuration and operation

| Variable | Default | Meaning |
| --- | --- | --- |
| `HOST` | `127.0.0.1` | Bind IPv4 or IPv6 address |
| `PORT` | `8080` | TCP port, 1–65535 |
| `DATABASE_BACKEND` | `sqlite` | Select `sqlite` or `mariadb` |
| `DATABASE_PATH` | `jokedb.sqlite3` | SQLite filename, relative to the process working directory or absolute |
| `RUST_LOG` | `info` | Tracing filter, e.g. `warn,jokedb=info` |

For a persistent SQLite deployment, set an absolute database path in an existing writable directory on a local filesystem, outside the Nix store. SQLite must be able to create its WAL and shared-memory files there. Startup fails with a nonzero exit code if configuration, binding or migration fails. Logs go to the process output streams. On Unix, SIGINT and SIGTERM drain active HTTP requests and close the database pool.

The API allows anyone who can reach it to edit the collection. Bind to a trusted interface or restrict access at a reverse proxy. For HTTPS, terminate TLS at the proxy. Browser form writes require same-origin Fetch Metadata or, for direct HTTP clients without that header, an Origin matching the HTTP Host including port. Successful form writes redirect with 303. Requests have a 15-second handler timeout and form/JSON bodies have a 512 KiB limit.

## Database

SQLx applies pending numbered SQL migrations inside a SQLite write transaction before serving requests. The first two migrations create the schema and load the original five sections and 20 German jokes with their IDs and line breaks. The migration ledger makes seeding a one-time operation. Sections are read-only through the application.

The pool uses up to four connections with foreign key enforcement, WAL and a five-second busy timeout. Create and update return the saved joke and its section from the same transaction. For a live backup, use SQLite's backup command/API. For a file copy, shut down JokeDB cleanly first.

### MariaDB

Use a dedicated empty database or one already migrated by this Rust application. Set the variables below in the process environment. Credentials are passed as separate SQLx parameters, so punctuation in passwords needs no URL encoding. For a local Unix socket, set `DATABASE_SOCKET` to its absolute path and omit `DATABASE_HOST`, `DATABASE_PORT` and `DATABASE_CA`. Socket authentication can use an empty password. TCP always requires a password and a CA file and verifies the server hostname.

```sh
export DATABASE_BACKEND=mariadb DATABASE_HOST=db.example.org DATABASE_PORT=3306
export DATABASE_NAME=jokedb DATABASE_USER=jokedbapp DATABASE_CA=/path/to/ca.pem
read -rsp 'MariaDB password: ' DATABASE_PASSWORD; echo
export DATABASE_PASSWORD
nix run
```

The MySQL driver uses a five-connection pool with a ten-second acquisition timeout. SQLx applies the MariaDB migrations under its database migration lock. InnoDB foreign keys and transactions protect joke writes. MariaDB DDL implicitly commits. If a migration fails, inspect the schema and migration ledger and restore or repair from backup before retrying. Both dialects seed the same five sections and 20 jokes once. The original Rust SQLite migration files retain their versions and contents. Existing SQLite files reopen directly.

Data import from a legacy Java schema or between database engines is a separate operation. Back up the source, import into a separate migrated database, preserve IDs and section references, and verify dates and counts before cutover.

## HTTP interface

| Method | Path | Result |
| --- | --- | --- |
| GET | `/`, `/?q=term` | Collection or case-insensitive joke-text search |
| GET | `/jokes/new`, `/jokes/{id}/edit` | Create or edit form with section choices |
| POST | `/jokes`, `/jokes/{id}`, `/jokes/{id}/delete` | Create, update or delete from the browser |
| GET | `/api/v1/jokes` | JSON array in ascending ID order |
| POST | `/api/v1/jokes` | Create, 201 with saved joke |
| GET, PUT | `/api/v1/jokes/{id}` | Retrieve or update, 200 with joke |
| DELETE | `/api/v1/jokes/{id}` | Delete, 204 with empty body |
| GET | `/healthz` | Process liveness, 200 with `ok`. Performs no database query. |
| GET | `/style.css`, `/database.png` | Embedded assets |

Send `Content-Type: application/json` for API writes. Example request body:

```json
{"text":"What goes up but never comes down? Your age.","rating":7,"creationDate":"2024-02-29","section":{"id":5}}
```

Responses add the joke's `id` and the section's `name`. The server assigns IDs on create. On update, the URL identifies the joke and an omitted or null section retains its existing value. Omitted ratings default to zero as in the Java API. Ratings range from 0 through 10. Text must contain a non-whitespace character, contain no NUL and fit within 65,535 UTF-8 bytes. Dates use exactly `YYYY-MM-DD` with years 0001–9999.

API handler errors use a JSON `error` message. Malformed JSON returns 400, a missing joke 404, a constraint conflict 409, oversized input 413, unsupported content type 415, and invalid fields or an unknown section 422. A temporarily unavailable database returns 503.

Compared with the Spring application, JokeDB enforces the original form rules on the server, stores creation dates at calendar-day precision, and uses SQLite migrations in place of destructive startup SQL. The English server-rendered interface replaces the German JavaScript modal. The legacy no-op `POST /` and development-only cross-origin access from `localhost:3000` were removed. A separate browser frontend can use the JSON API through the same origin.

## Code and tests

| Location | Responsibility |
| --- | --- |
| `src/domain.rs` | Joke, section and input invariants |
| `src/application.rs` | Save use case, create/update section rules and catalog interface |
| `src/persistence.rs`, `src/persistence/mariadb.rs`, `migrations/{sqlite,mariadb}/` | SQLx catalog implementations, transactions and versioned schema/seed |
| `src/http/`, `templates/`, `static/` | Axum routes, JSON/form inputs, error responses, Askama pages and assets |
| `src/config.rs`, `src/main.rs` | Typed environment configuration, tracing, startup and shutdown |
| `src/persistence/tests.rs`, `tests/http.rs` | Real SQLite and in-process router tests |

| Infrastructure directory | Responsibility |
| --- | --- |
| `terraform/` | One OpenTofu root module, AWS provider lock, mocked topology test and lab runbook |
| `ansible/` | Ubuntu configuration, scoped database user, Nix installation, systemd and Nginx |
| `scripts/` | Generate inventory, export a pinned release closure, run the real MariaDB test |
| `cloud-init/` | Historical files preserved separately from the AWS deployment |

```sh
cargo fmt --all -- --check
cargo clippy --locked --all-targets --all-features -- -D warnings
cargo test --locked --all-features
cargo build --locked --release
nix flake check
```

The default suite creates isolated SQLite databases. It explicitly marks the external MariaDB test ignored. Inside `nix develop`, run `scripts/test-mariadb` separately. It starts a temporary loopback MariaDB server with a private test CA and a schema-scoped account, checks rejection of a mismatched hostname, exercises migrations and CRUD, then stops the server and removes its temporary data. No external service or container is needed.

From `terraform/`, run `tofu fmt -check -recursive`, `tofu init -backend=false`, `tofu validate` and `tofu test`. From `ansible/`, run `ansible-playbook -i inventory/example.yml --syntax-check playbooks/site.yml` and `ANSIBLE_INVENTORY=inventory/example.yml ansible-lint --offline playbooks/site.yml`. The flake shell supplies the tools, including the MySQL Ansible collection.

Compiling queries and rendering templates requires no database connection. The Nix check builds the package and runs formatting, linting and tests using the pinned inputs and Cargo.lock.
