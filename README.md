# Obvia ERP

A modern Enterprise Resource Planning (ERP) system built with Rust and React for multi-tenant businesses.

## Overview

Obvia ERP is a full-stack ERP application with tenant-isolated business data and a system-wide management area.

- **Backend**: Axum 0.8 REST API written in Rust with SQLx and PostgreSQL
- **Frontend**: React 19 single-page application built with Vite and TypeScript
- **Architecture**: Multi-tenant PostgreSQL databases with automatic main and tenant migrations
- **Authentication**: JWT access and refresh tokens, Argon2 password hashing, email verification, and TOTP 2FA
- **Reporting**: Typst-generated PDF documents and PDF test snapshots
- **State**: Redux Toolkit with Redux Persist
- **API documentation**: Public Swagger UI and OpenAPI specification
- **Security**: Unsafe Rust is forbidden by the package configuration and `lib.rs`

The included tenant modules cover activity feeds, addresses and comments, currencies, customers, handover and acceptance records, inventory and inventory movements/reservations, owner profiles, products and services, tasks, taxes, warehouses, and worksheets.

## Technology Stack

### Backend

- **Language**: Rust 2024 edition
- **Web framework**: Axum
- **Database**: PostgreSQL with SQLx
- **Authentication**: JSON Web Tokens, Argon2, and TOTP
- **Async runtime**: Tokio
- **Configuration**: TOML with `config`
- **API docs**: Utoipa and Swagger UI
- **Document generation**: Typst
- **Mail**: Lettre
- **Testing**: Inline Rust tests, Mockall, and Pretty Assertions

### Frontend

- **Framework**: React
- **Language**: TypeScript
- **Build tool**: Vite
- **Styling**: Tailwind CSS
- **State management**: Redux Toolkit and Redux Persist
- **Routing**: React Router
- **UI components**: Radix UI, Base UI, and shadcn-style components
- **Icons**: Lucide React
- **Validation**: Zod
- **Testing**: Vitest and Testing Library
- **Linting**: ESLint

## Project Structure

```text
obvia/
├── backend/
│   ├── src/
│   │   ├── bin/
│   │   │   ├── obvia_server.rs       # Axum HTTP server binary
│   │   │   └── obvia_cli.rs          # Development PDF snapshot CLI
│   │   ├── common/                   # Configuration, database, PDF, and shared types
│   │   ├── manager/                  # Auth, users, and tenant management
│   │   └── tenant/                   # Tenant business modules
│   ├── config/                       # TOML configuration files
│   ├── migrations/
│   │   ├── main/                     # System database migrations
│   │   └── tenant/                   # Per-tenant database migrations
│   ├── templates/                    # Typst document templates
│   ├── Dockerfile
│   └── Cargo.toml
├── frontend/
│   ├── src/
│   │   ├── components/modules/       # Feature pages and components
│   │   ├── hooks/                    # Shared React hooks
│   │   ├── services/                 # API and application services
│   │   └── store/                    # Redux state and persistence
│   ├── Dockerfile
│   └── package.json
├── operations/                       # Database and server operations scripts
├── docs/api/latest.json              # Exported OpenAPI document
├── compose.yml                       # Local development stack
├── AGENTS.md                         # Repository-specific development guidance
├── GUIDELINES.md
└── README.md
```

## Requirements

- **Rust**: Edition 2024 toolchain
- **PostgreSQL**: Version 18 or later is required
- **Node.js**: 26 for parity with the frontend container
- **npm**: Included with Node.js
- **Typst**: Required only for local PDF generation; the backend container installs it automatically
- **Docker and Docker Compose**: Optional for containerized development

## Setup and Installation

### Backend Setup

1. Create the local configuration from the example:

   ```bash
   cp backend/config/default.toml.example backend/config/default.toml
   ```

   Update the server, PostgreSQL, authentication, and mail sections for your environment. The `log_directory` field is required. Do not reuse example credentials or JWT secrets in production.

2. From the repository root, build and run the server:

   ```bash
   cargo build --manifest-path backend/Cargo.toml --bin obvia_server
   cargo run --manifest-path backend/Cargo.toml --bin obvia_server
   ```

   Alternatively, run from `backend/`:

   ```bash
   cd backend
   cargo run --bin obvia_server
   ```

   The server binds to `0.0.0.0:3000` by default. Create the configured main database before starting the server. Startup runs migrations on the main database and all known tenant databases; those databases must already exist and be accessible with the configured credentials.

### API Documentation

Swagger UI is available at `/api/swagger-ui/` and the OpenAPI JSON at `/api/api-docs/openapi.json` on the backend. For the default setup, open:

- `http://localhost:3000/api/swagger-ui/`
- `http://localhost:3000/api/api-docs/openapi.json`

The specification includes authentication, account and tenant management, activity feeds, addresses, comments, currencies, customers, handover and acceptance, inventory, movements, reservations, owner profiles, products, services, tasks, taxes, warehouses, and worksheets.

Tenant operations require an active tenant in the JWT. Use Swagger UI's **Authorize** button after obtaining a bearer token.

### Frontend Setup

1. Install dependencies:

   ```bash
   npm --prefix frontend install
   ```

2. Start the Vite development server:

   ```bash
   npm --prefix frontend run dev
   ```

   The frontend is available at `http://localhost:5173` by default. Vite proxies `/api` requests to `http://localhost:3000`, so the backend must also be running.

3. Build the production frontend:

   ```bash
   npm --prefix frontend run build
   ```

   The static build is written to `frontend/dist/`.

## Environment Variables and Configuration

### Backend Configuration

The server reads `backend/config/default.toml` relative to the backend working directory. Create it from `backend/config/default.toml.example` and edit it before startup.

```toml
[server]
bind_address = "0.0.0.0"
bind_port = 3000
public_base_url = "example.com"
environment = "prod"
log_level = "trace"
log_directory = "/var/log/obvia"

[main_database]
host = "localhost"
port = 5432
username = "db_user"
password = "db_password"
database = "obvia_main"
pool_size = 10

[auth]
jwt_secret = "replace_with_a_strong_random_secret"
jwt_issuer = "obvia"
jwt_audience = "obvia_users"
access_token_expiration_mins = 5
refresh_token_expiration_mins = 480

[mail]
mail_enabled = true
smtp_host = "smtp.example.com"
smtp_user = "smtp-user"
smtp_passwd = "smtp-password"
default_from = "noreply@example.com"
default_from_name = "Obvia ERP"
default_notification_email = "admin@example.com"
```

Use strong, unique JWT and database secrets in production. The Docker Compose setup additionally uses `backend/config/docker-default.toml` mounted at `/opt/config/default.toml`.

### Frontend Environment Variables

- `VITE_GIT_COMMIT_HASH`: Optional build-time commit identifier used by the frontend build

Vite environment variables must use the `VITE_` prefix. The development proxy is configured in `frontend/vite.config.ts`.

## Running Tests and Validation

Run the narrowest relevant check first, then the broader repository checks when needed.

### Backend

```bash
cargo test --manifest-path backend/Cargo.toml
cargo fmt --manifest-path backend/Cargo.toml -- --check
cargo clippy --manifest-path backend/Cargo.toml --all-targets
cargo build --manifest-path backend/Cargo.toml
```

Backend tests are co-located with source code. Use `cargo test --manifest-path backend/Cargo.toml test_name` to run a focused test.

### Frontend

```bash
npm --prefix frontend test -- --run
npm --prefix frontend run lint
npm --prefix frontend run fmt-check
npm --prefix frontend run build
```

## Development CLI

The backend package includes `obvia_cli` for generating PDF test snapshots:

```bash
cargo run --manifest-path backend/Cargo.toml --bin obvia_cli -- dev pdf-test-snapshot customers testing/pdf/snapshots
```

The CLI requires working database and Typst configuration. Supported module names are exposed as enum values by the CLI.

## Package Scripts

Backend commands can be run from the repository root with `--manifest-path backend/Cargo.toml`, or from `backend/` without it:

- `cargo run --bin obvia_server`: Start the API server
- `cargo run --bin obvia_cli -- <arguments>`: Run development utilities
- `cargo test`: Run backend tests
- `cargo clippy --all-targets`: Run backend lint checks
- `cargo fmt -- --check`: Check Rust formatting
- `cargo build --release`: Build optimized binaries

Frontend package scripts:

- `npm --prefix frontend run dev`: Start Vite with hot reload
- `npm --prefix frontend run build`: Type-check and build the production bundle
- `npm --prefix frontend run preview`: Preview the production bundle
- `npm --prefix frontend run lint`: Run ESLint
- `npm --prefix frontend test -- --run`: Run Vitest once
- `npm --prefix frontend run fmt-check`: Check Prettier formatting

## Docker and Compose

Build and run the standalone images:

```bash
# Backend image
DOCKER_BUILT_HASH=$(git rev-parse --short HEAD)
docker build -t obvia-backend backend

# Frontend image
docker build --build-arg VITE_GIT_COMMIT_HASH="$DOCKER_BUILT_HASH" -t obvia-frontend frontend
```

Before running either the standalone backend container or the Compose stack, create its configuration with `cp backend/config/default.toml.example backend/config/docker-default.toml`. Edit the server, database, authentication, and mail settings, using a PostgreSQL host reachable from the container. Mount the completed file at `/opt/config/default.toml` and expose port 3000:

```bash
docker run --rm -v "$PWD/backend/config/docker-default.toml:/opt/config/default.toml:ro" -p 3000:3000 obvia-backend
```

For the development Compose stack:

```bash
docker compose up --build
```

The stack exposes:

- Frontend at `http://localhost:5174`
- Traefik dashboard at `http://localhost:8080`
- Backend through `/api` at the same `5174` frontend origin

The current Compose file expects PostgreSQL to be reachable as host `pg18` on the external `obvia_dev` network, and it mounts `backend/config/docker-default.toml`. The `obvia_dev` network must already exist unless you replace that setup with a database service or another network configuration.

Both Dockerfiles support the current target platform and the backend Dockerfile cross-builds `linux/arm64` when needed. The frontend image serves the static Vite build with Apache httpd 2.4.

## Database Migrations

The application automatically runs database migrations on startup using SQLx. Migration files are located in:

- **`backend/migrations/main/`**: Main database schema (system-wide data)
- **`backend/migrations/tenant/`**: Tenant-specific schema

Migrations are executed in order based on their timestamp prefix. The migration system tracks which migrations have been
applied to avoid re-running them.

## Architecture

### Multi-Tenant Architecture

Obvia ERP implements a multi-tenant architecture with separate database schemas:

- **Manager module** (`backend/src/manager/`): Authentication, refresh/logout, email verification, forgotten passwords, TOTP 2FA, users, and tenant management
- **Tenant modules** (`backend/src/tenant/`): Activity feeds, addresses, comments, currencies, customers, handover and acceptance, inventory, inventory movements and reservations, owner profiles, products, services, tasks, taxes, warehouses, and worksheets

The server migrates the main database and initializes/migrates tenant pools during startup.

### Security

- Unsafe Rust is forbidden through `#![forbid(unsafe_code)]` and Clippy package metadata
- Passwords use Argon2
- Authentication uses signed JWT access and refresh tokens
- Email verification and TOTP 2FA are supported
- Tenant operations validate the active tenant in the JWT context
- SQLx parameterized queries protect database operations from SQL injection

## Contributing

We welcome contributions! Please read [CONTRIBUTING.md](./CONTRIBUTING.md) for details on:

- How to submit feature requests and bug reports
- Code contribution guidelines
- Developer Certificate of Origin (DCO) requirements
- Code review process
- Testing requirements

**Important**: All commits must be signed off using `git commit -s` to comply with the DCO.

Contributors are listed in [CONTRIBUTORS.md](./CONTRIBUTORS.md).

## License

This project is licensed under the **GNU Affero General Public License v3.0 (AGPL-3.0)**.

See the [LICENSE](./LICENSE) file for the full license text.

### What this means:

- ✅ You can use, modify, and distribute this software
- ✅ You can use it for commercial purposes
- ⚠️ If you modify and deploy this software (including as a web service), you **must** make your source code available
  under the same license
- ⚠️ Network use counts as distribution under AGPL (unlike GPL)
- ⚠️ You must include the original copyright notice and license text

## Contact

For questions or support, please contact:

- **Email**: kapcsolat@kovacsdavid.dev

---

This program is free software: you can redistribute it and/or modify it under the terms of the GNU Affero General Public
License as published by the Free Software Foundation, either version 3 of the License, or (at your option) any later
version.

This program is distributed in the hope that it will be useful, but WITHOUT ANY WARRANTY; without even the implied
warranty of MERCHANTABILITY or FITNESS FOR A PARTICULAR PURPOSE. See the GNU Affero General Public License for more
details.

You should have received a copy of the GNU Affero General Public License along with this program. If not,
see <https://www.gnu.org/licenses/>.
