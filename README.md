# JokeDB

JokeDB is a small web application for collecting, rating and editing jokes. A single Rust executable serves a searchable HTML collection, standard forms and the versioned JSON API. Each joke belongs to a section. The home page shows the collection-wide count and average rating.

## Run

With Nix and flakes enabled on x86-64 or AArch64 Linux:

```sh
nix run
```

Open <http://127.0.0.1:8080>. Use `nix build` to produce `./result/bin/jokedb`, or `nix develop` for a shell with Cargo, rustc, Clippy, rustfmt and the SQLite CLI.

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
| `DATABASE_PATH` | `jokedb.sqlite3` | SQLite filename, relative to the process working directory or absolute |
| `RUST_LOG` | `info` | Tracing filter, e.g. `warn,jokedb=info` |

For deployment, set an absolute database path in an existing writable directory on a local filesystem, outside the Nix store. SQLite must be able to create its WAL and shared-memory files there. Startup fails with a nonzero exit code if configuration, binding or migration fails. Logs go to the process output streams. On Unix, SIGINT and SIGTERM drain active HTTP requests and close the database pool.

The API allows anyone who can reach it to edit the collection. Bind to a trusted interface or restrict access at a reverse proxy. For HTTPS, terminate TLS at the proxy. Browser form writes require same-origin Fetch Metadata or, for direct HTTP clients without that header, an Origin matching the HTTP Host including port. Successful form writes redirect with 303. Requests have a 15-second handler timeout and form/JSON bodies have a 512 KiB limit.

## Database

SQLx applies pending numbered SQL migrations inside a SQLite write transaction before serving requests. The first two migrations create the schema and load the original five sections and 20 German jokes with their IDs and line breaks. The migration ledger makes seeding a one-time operation. Sections are read-only through the application.

The pool uses up to four connections with foreign key enforcement, WAL and a five-second busy timeout. Create and update return the saved joke and its section from the same transaction. For a live backup, use SQLite's backup command/API. For a file copy, shut down JokeDB cleanly first.

**Existing MariaDB installations need a separate import.** Startup never reads MariaDB. Preserve a backup before cutover. For a custom collection, initialize a separate SQLite file, stop the app, and replace its sample records with the exported records in a transaction with foreign keys enabled. Remove sample jokes before sample sections and import sections before jokes. Preserve IDs, map `joke.section_idfs` to `joke.section_id`, and convert `creation_date` to the intended calendar date. Keep the migration ledger. Verify counts, section references and dates before switching traffic. The infrastructure directories describe the previous deployment and are managed separately.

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
| `src/persistence.rs`, `migrations/` | SQLx pool, transactions, embedded schema and seed |
| `src/http/`, `templates/`, `static/` | Axum routes, JSON/form inputs, error responses, Askama pages and assets |
| `src/config.rs`, `src/main.rs` | Typed environment configuration, tracing, startup and shutdown |
| `src/persistence/tests.rs`, `tests/http.rs` | Real SQLite and in-process router tests |

```sh
cargo fmt --all -- --check
cargo clippy --locked --all-targets --all-features -- -D warnings
cargo test --locked --all-features
cargo build --locked --release
nix flake check
```

Tests create isolated temporary databases. Compiling queries and rendering templates requires no database connection. The Nix check builds the package and runs formatting, linting and tests using the pinned inputs and Cargo.lock.
