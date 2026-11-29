# Kreatives Monorepo Structure

## ✅ What's Been Done

The project has been successfully restructured into a **professional Leptos monorepo** following the recommended file structure.

### New Directory Layout

```
kreatives-front/
├── Cargo.toml                    # Workspace root with shared dependencies
├── Cargo.lock
├── data/                         # Static data files (JSON/YAML/TOML)
│   └── items.json
├── style/                        # Global CSS
│   └── main.css
├── public/                       # Static assets (served by /assets route)
│   ├── images/                   # logo3.png and other images
│   ├── icons/
│   └── fonts/
├── crates/
│   ├── app/                      # Shared UI, components, pages, server functions
│   │   ├── Cargo.toml
│   │   └── src/
│   │       ├── lib.rs            # App root component
│   │       ├── app.rs            # Router logic
│   │       ├── models.rs         # Shared structs
│   │       ├── components/       # Reusable UI components
│   │       ├── pages/            # Page-level views
│   │       └── data_loader.rs    # Data loading utilities
│   │
│   ├── frontend/                 # Browser entry point (WASM hydration)
│   │   ├── Cargo.toml
│   │   └── src/
│   │       └── lib.rs            # Mounts app in the browser
│   │
│   └── server/                   # Axum HTTP server + SSR
│       ├── Cargo.toml
│       └── src/
│           ├── main.rs           # Axum router, Leptos integration, static file serving
│           ├── db.rs             # (Future) Cloud DB / API client
│           └── (JS files)        # Language selector scripts
└── target/
    └── release/
        └── kreatives_server.exe  # Compiled server binary
```

## 🏗️ Architecture Explanation

### Three Crates

1. **`crates/app`** - Shared application logic
   - Components, pages, UI layouts
   - Data loading and utilities
   - **Compiles to**: WASM (frontend) + Server-side code (SSR)
   - **Features**: `hydrate` (browser) and `ssr` (server)

2. **`crates/frontend`** - Browser entry point
   - Hydrates the app in the browser
   - Lightweight WASM wrapper
   - **Features**: `hydrate` only

3. **`crates/server`** - HTTP server & backend
   - Axum routes and middleware
   - Leptos SSR integration
   - Static file serving (`/public`)
   - Data API endpoints (`/api/data/...`)
   - **Features**: `ssr` only

## 🔄 How It Works

1. **Build Time**:
   - Workspace Cargo builds all three crates
   - `app` compiles to both WASM and native code
   - `frontend` creates browser bundle
   - `server` creates native executable

2. **Runtime**:
   - Server runs on `127.0.0.1:3000`
   - Serves HTML with server-side rendering
   - Browser loads and hydrates with WASM
   - Shared code runs on both server and client

3. **Static Files**:
   - `public/` → served at `/assets/`
   - `style/main.css` → global CSS
   - `data/` → data files for `/api/data/...`

## 📦 Shared Dependencies

All crates use workspace-managed dependencies (defined in root `Cargo.toml`):
- `leptos`, `leptos_meta`, `leptos_router`
- `axum`, `tokio`, `tower-http`
- `serde`, `serde_json`, `chrono`
- `tracing`, `thiserror`, and more

This ensures version consistency and faster builds.

## 🚀 Building & Running

```bash
# Build all crates
cargo build --release

# Run the server
./target/release/kreatives_server.exe

# Or use cargo to run directly
cargo run --release -p kreatives_server
```

## 🌍 URL Structure

- **English**: `http://127.0.0.1:3000/en`
- **French**: `http://127.0.0.1:3000/fr`
- **Spanish**: `http://127.0.0.1:3000/es`

## ✨ Benefits of This Structure

✅ **Scalable** - Easy to add new features, crates, or services
✅ **Maintainable** - Clear separation of concerns
✅ **Type-safe** - Shared types between frontend and backend
✅ **Performance** - Server-side rendering + client-side hydration
✅ **Future-proof** - Ready for microservices, APIs, and databases
✅ **Professional** - Industry-standard monorepo pattern

## 🔧 Next Steps

1. Add database layer in `crates/server/src/db.rs`
2. Create user authentication handlers
3. Add more components in `crates/app/src/components/`
4. Implement actual translations (currently just HTML variants)
5. Add API endpoints for backend features
