# Dispatch desktop (Tauri)

Rust wrapper for **dispatch-frontend**. The UI lives in the `frontend/` [git submodule](https://git-scm.com/book/en/v2/Git-Tools-Submodules).

## Prerequisites

- **Rust** + MSVC toolchain on Windows (`rustup`, Visual Studio Build Tools C++)
- **Node.js 20+**

## Clone (with submodule)

```bash
git clone --recursive <THIS_REPO_URL>

# Already cloned without submodules:
git submodule update --init --recursive
```

## Configure API URL for release builds

Before `npm run build`, set `VITE_API_URL` in [`frontend/.env.production`](frontend/.env.production) to your HTTPS backend URL (see **dispatch-backend** `RAILWAY.md`).

## Run (dev)

```bash
npm install
npm run dev
```

## Build installers (msi + nsis)

```bash
npm install
npm run build
```

Artifacts: `target/release/bundle/msi/` and `target/release/bundle/nsis/`.

## CI

Use **GitHub Actions → Build Windows desktop installer**.
