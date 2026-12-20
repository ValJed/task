# Monorepo Migration Plan: `task`

## 1. Goals

- Replace the current CLI with a Rust TUI built with `ratatui`.
- Move the existing REST API into the monorepo and rewrite it on `actix-web` (if it isn't already).
- Add a cross-platform GUI app. Tauri is the preferred option; React Native remains a fallback.
- Share domain models, serialization contracts, and service traits across Rust crates.
- Preserve existing behavior: contexts, tasks, local file / SSH file / API storage backends.

## 2. Target Monorepo Layout

```
task/
├── Cargo.toml                  # Rust workspace root
├── README.md
├── PLAN.md
├── .gitignore
├── crates/
│   ├── task-domain/            # Shared domain: structs, traits, contracts
│   ├── task-storage/           # File + SSH storage implementations
│   ├── task-api-client/        # HTTP client for the REST API
│   ├── task-tui/               # Ratatui terminal UI (replaces CLI)
│   └── task-api/               # Actix-web REST API server
└── apps/
    └── task-app/               # Desktop/mobile app (Tauri preferred, React Native optional)
        └── src/                # Frontend source (React/Vue/Svelte/...)
```

## 3. Phase 1 — Extract Shared Code (Foundation)

### 3.1 Create `crates/task-domain`

- Move all data structures from `src/structs.rs` here:
  - `Task`, `Context`, `ContextCountTask`, `ContextOnly`
  - Request/response DTOs: `ContextRequest`, `ContextUpdateRequest`, `TaskRequest`, `TaskDoneRequest`, `TaskRequestFull`
  - `UserConfig`, `Config`
- Define a backend-agnostic `Service` trait (the existing one in `src/structs.rs`).
- Consider splitting the trait:
  - `TaskService`
  - `ContextService`
  - `MigrationService`
- Make the crate `no_std`-friendly if possible, but at minimum keep it dependency-light:
  - `serde`
  - `chrono`
  - `thiserror` for domain errors
- Introduce a `TaskError` enum to replace `expect`/`panic` propagation.

### 3.2 Create `crates/task-storage`

- Move local file logic from `src/services/file.rs` and `src/utils.rs`.
- Move SSH logic (`ssh2`) from `src/utils.rs`.
- Provide a `FileStorage` and `SshStorage` implementing the domain `Service` trait.
- Use `async-trait` if the TUI or API ever wants async; otherwise keep synchronous for now.
- Add unit tests with temporary directories.

### 3.3 Create `crates/task-api-client`

- Move the `reqwest` client from `src/services/api.rs`.
- Convert from `reqwest::blocking` to async `reqwest` (recommended for Ratatui with `tokio`).
- Provide an `ApiClient` implementing the domain `Service` trait.
- Keep config-based auth header injection.

### 3.4 Keep `task` binary (temporary compatibility)

- The existing `task` crate can remain as a thin wrapper during migration:
  - It delegates to `task-storage` or `task-api-client`.
  - Delete it once the TUI is stable.

## 4. Phase 2 — Ratatui TUI (`crates/task-tui`)

### 4.1 Dependencies

```toml
[dependencies]
tokio = { version = "1", features = ["full"] }
ratatui = "0.29"
crossterm = "0.28"
task-domain = { path = "../task-domain" }
task-storage = { path = "../task-storage" }
task-api-client = { path = "../task-api-client" }
```

### 4.2 Architecture (Model-Update-View)

- **App**: global state holding the active `Service`, current screen, selected context, task list, input mode, error popup.
- **Service resolution**: at startup, read `UserConfig`. If `api_url` is set, use `ApiClient`; else `FileStorage` or `SshStorage`.
- **Messages/Events**: keypresses from `crossterm` drive updates; async service calls run on `tokio` and send results back to the UI thread via a channel (`tokio::sync::mpsc`).

### 4.3 Screens

| Screen | Purpose |
|--------|---------|
| `ContextList` | Browse contexts, create/rename/delete/switch |
| `TaskList` | Browse tasks for active context, add/edit/done/delete/clear |
| `Input` | Modal popup for entering text (new task, rename, context name) |
| `Help` | Keybindings overlay |
| `Error` | Display backend errors without crashing |

### 4.4 Keybindings

Suggested defaults (vim-style):

- `q` / `Ctrl-c` — quit
- `?` — help
- `c` — switch to context list
- `a` — add task / add context (context dependent)
- `e` — edit selected item
- `d` — delete selected item(s)
- `Space` — mark done/undone
- `D` — clear all tasks in context
- `j`/`k` or `↓`/`↑` — navigate
- `Enter` — confirm input / select context
- `Esc` — cancel input / go back

### 4.5 Rendering

- Use `ratatui::widgets::Table` for lists.
- Use `Paragraph` for headers and status.
- Use `Clear` + `Paragraph`/`Input` for modal popups.
- Keep status line: active backend, active context, pending operations.

### 4.6 Async handling

- Spawn blocking storage calls with `tokio::task::spawn_blocking`.
- Collect results and update `App` state in the main event loop.
- Show a loading spinner while an operation is in flight.

## 5. Phase 3 — Actix Web API (`crates/task-api`)

### 5.1 Goals

- Central sync backend for TUI + mobile.
- Persist data in PostgreSQL (recommended) or keep file-based for simple deployments.
- Support the existing API contract so old clients keep working.

### 5.2 Dependencies

```toml
[dependencies]
actix-web = "4"
actix-cors = "0.7"
tokio = { version = "1", features = ["full"] }
serde = { version = "1", features = ["derive"] }
serde_json = "1"
sqlx = { version = "0.8", features = ["runtime-tokio", "postgres", "chrono"] }
anyhow = "1"
tracing = "0.1"
tracing-subscriber = "0.3"
task-domain = { path = "../task-domain" }
```

### 5.3 Layers

- `handlers/` — Actix route handlers
- `services/` — business logic
- `repositories/` — database access with `sqlx`
- `models/` — DB entities (can reuse `task-domain` where possible)
- `middleware/` — API key authentication, request logging

### 5.4 Routes (keep compatibility)

| Method | Route | Description |
|--------|-------|-------------|
| GET | `/task` | All tasks grouped by context |
| GET | `/task?active=true` | Tasks for active context |
| POST | `/task` | Create task |
| POST | `/task/batch` | Batch create tasks |
| PUT | `/task/{id}?index=true` | Update task |
| PUT | `/task/done/{id}?index=true` | Mark done |
| DELETE | `/task/{id}?index=true` | Delete task |
| DELETE | `/task` | Delete all tasks |
| GET | `/context` | List contexts |
| GET | `/context?count=true` | List contexts with counts |
| POST | `/context` | Create context |
| PUT | `/context/{id}` | Update context |
| DELETE | `/context/{id}` | Delete context |
| DELETE | `/context` | Delete all contexts |
| POST | `/context/clear` | Clear tasks in active context |

### 5.5 Authentication

- API key via `Authorization` header, matching existing client behavior.
- Store hashed keys in DB or env config.

### 5.6 Migrations

- Use `sqlx migrate` to manage schema.
- Provide a Docker Compose file for local dev.

## 6. Phase 4 — Cross-Platform App (`apps/task-app`)

The app stack is intentionally kept flexible. The recommended first choice is **Tauri** because it reuses Rust in the monorepo, produces small desktop binaries, and can target mobile (iOS/Android) in Tauri v2. React Native remains an option if mobile-first performance is required.

### 6.1 Option A: Tauri (recommended)

Tauri uses a Rust core + web frontend. The Rust side can call `task-api-client` directly when offline/local is needed, or talk to the Actix API for sync.

```
apps/task-app/
├── src/                    # Frontend (React/Vue/Svelte)
├── src-tauri/
│   ├── Cargo.toml          # Tauri Rust app
│   ├── src/
│   │   └── main.rs         # Tauri commands + task-domain integration
│   ├── tauri.conf.json
│   └── capabilities/
├── package.json
├── index.html
└── README.md
```

#### Frontend stack suggestions

- **React + TypeScript + Vite** (fastest migration if you already know React)
- Or **Vue / Svelte** if you prefer smaller bundles

#### Rust commands (Tauri → frontend)

```rust
#[tauri::command]
async fn list_tasks(state: State<'_, AppState>) -> Result<Vec<Context>, String> {
    state.service.list_tasks().await.map_err(|e| e.to_string())
}
```

#### Why Tauri fits well here

- Reuses `task-domain` and `task-api-client` directly from Rust.
- Can work offline against local file/SSH storage without running a local API server.
- Single codebase for desktop; mobile support is improving in Tauri v2.
- Smaller bundle than Electron.

### 6.2 Option B: React Native

Use this if you need native mobile performance/experience before Tauri mobile is stable enough.

```
apps/task-app-rn/
├── src/
│   ├── api/            # Axios/fetch client generated from OpenAPI
│   ├── components/     # TaskList, ContextList, TaskItem, etc.
│   ├── screens/        # Home, Contexts, Settings
│   ├── stores/         # Zustand / Redux Toolkit state
│   ├── hooks/          # useTasks, useContexts
│   └── App.tsx
├── package.json
├── tsconfig.json
└── README.md
```

### 6.3 API Integration

- Generate TypeScript client from the API's OpenAPI spec (`utoipa` on Actix side).
- Support API URL + API key configuration in Settings.

### 6.4 Features (MVP)

- View contexts and switch active context
- View/add/edit/delete tasks
- Mark tasks done/undone
- Offline mode (optional future enhancement)

### 6.5 Decision guidance

| Criteria | Tauri | React Native |
|----------|-------|--------------|
| Desktop | Excellent | Requires Electron or separate build |
| Mobile | Good (v2) | Excellent |
| Monorepo synergy | High (Rust shared crates) | Low (separate TS stack) |
| Bundle size | Small | Medium |
| Native UI feel | Web UI | Native UI |
| Learning curve | Low if you know web + Rust | Medium if new to mobile |

**Recommendation:** Start with Tauri + React/TS. If mobile UX isn't good enough, extract the frontend into a React Native app later.

## 7. Shared Contracts & Tooling

### 7.1 API Specification

- Use `utoipa` in `task-api` to derive OpenAPI docs.
- Serve Swagger UI at `/docs`.
- Generate `task-api-client` Rust types and mobile TypeScript types from spec.

### 7.2 Configuration

- Keep `confy`-based config for TUI and legacy CLI.
- Add API config: `api_url`, `api_key`.
- Document config paths per OS.

### 7.3 CI/CD

- GitHub Actions workflow:
  - Format (`rustfmt`), lint (`clippy`), test all crates.
  - Build `task-tui` binaries for Linux/macOS/Windows.
  - Build `task-api` Docker image.
  - Type-check Tauri (or React Native) app.

### 7.4 Dev Environment

- `justfile` or `cargo-make` tasks:
  - `just dev-api` — run API with Dockerized DB
  - `just dev-tui` — run TUI against local API
  - `just dev-app` — start Tauri dev mode (or Metro for RN)
  - `just test` — run all tests

## 8. Migration Steps (Recommended Order)

1. **Create workspace** `Cargo.toml` and move existing binary to `crates/task`.
2. **Extract `task-domain`** and make `task` depend on it.
3. **Extract `task-storage`** (local + SSH), implement `Service` trait.
4. **Extract `task-api-client`** (async), implement `Service` trait.
5. **Create `task-tui`** and reach feature parity with CLI.
6. **Create `task-api`** with PostgreSQL + existing route contract.
7. **Add `apps/task-app`** with basic CRUD screens (start with Tauri).
8. **Remove old CLI** or keep it as `task-cli` for scripting.
9. **Add CI, docs, release automation.**

## 9. Open Decisions to Make

- [ ] Should the old CLI be preserved alongside the TUI?
- [ ] Should the API use PostgreSQL or remain file-backed initially?
- [ ] Should SSH file support move to the API or stay local-only in the TUI?
- [ ] Which app stack? (Tauri preferred, React Native fallback)
- [ ] If Tauri: React, Vue, or Svelte frontend?
- [ ] If React Native: Expo vs. bare React Native?
- [ ] Do we need offline sync, or is online-only acceptable for the MVP?
- [ ] Should we keep `reqwest::blocking` in the API client or fully switch to async?

## 10. Risks & Mitigations

| Risk | Mitigation |
|------|------------|
| Large refactor breaks existing users | Keep CLI working until TUI is stable; maintain API contract |
| TUI async complexity | Use `tokio` channels and `spawn_blocking`; keep state machine simple |
| Mobile API drift | Generate clients from OpenAPI spec |
| SSH storage in TUI only | Document clearly; consider moving SSH backend to API later |

## 11. Deliverables Checklist

- [ ] `crates/task-domain` published internally
- [ ] `crates/task-storage` with tests
- [ ] `crates/task-api-client` async
- [ ] `crates/task-tui` Ratatui app
- [ ] `crates/task-api` Actix server
- [ ] `apps/task-app` Tauri app (React Native optional)
- [ ] Docker Compose for local API development
- [ ] CI pipeline
- [ ] Updated README with monorepo instructions
