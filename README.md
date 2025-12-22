# Reforge

> **A DX‑first Rust web framework for building serious backends — fast, explicit, and scalable.**

Reforge is designed for developers who want Rust’s guarantees **without fighting the language**. It delivers a clean, opinionated foundation that lets you move fast on day one, while staying maintainable as your project grows.

No hidden magic. No fragile abstractions. Just a clear path from prototype to production.

---

## Why Reforge?

Most Rust web stacks force you to choose between **ergonomics** and **control**. Reforge refuses that trade‑off.

With Reforge, you get:

* **Instant productivity** — sensible defaults, a powerful CLI, and a ready‑to‑use project layout.
* **Explicit architecture** — everything is wired at runtime, debuggable, and predictable.
* **Scalable structure** — modular by design, built around features, not folders.
* **Rust done right** — strong typing, zero‑cost abstractions, no mandatory proc‑macro soup.

Reforge is not a toy framework. It’s built for teams, long‑lived codebases, and real production workloads.

---

## Core Principles

### DX First — Always

Developer experience is not an afterthought. The framework is designed to feel good from the first `cargo run` to the hundredth refactor.

### Batteries Included, Not Bloated

Routing, configuration, database access, observability, and security are available out of the box — but **only if you want them**.

### Convention over Configuration

Clear conventions eliminate bikeshedding and reduce cognitive load. You always know where things live and how they connect.

### Explicit by Design

No invisible behavior. No runtime surprises. What runs is what you wrote.

### Built to Grow

Start small. Add features, middleware, transports, or tooling when needed — without rewriting your app.

---

## What You Get Out of the Box

* Typed configuration with startup validation
* Feature‑based modular architecture
* Centralized error handling with HTTP mapping
* First‑class observability (logs, tracing, metrics)
* Secure defaults with opt‑in hardening
* CLI‑driven workflows for consistency and speed

---

## Project Structure That Scales

Reforge treats **features as first‑class architectural units**. Each feature owns its routes, logic, and dependencies.

```
my-app/
├── Cargo.toml
├── reforge.toml
├── src/
│   ├── main.rs
│   ├── config.rs
│   ├── errors.rs
│   ├── features/
│   │   ├── health/
│   │   │   ├── mod.rs
│   │   │   └── router.rs
│   │   ├── users/
│   │   │   ├── router.rs
│   │   │   ├── service.rs
│   │   │   └── model.rs
│   │   └── auth/
│   └── middleware/
└── migrations/
```

This structure stays readable at 5 endpoints — and still works at 500.

---

## A Clean, Minimal API

### Minimal example

```rust
use reforge::prelude::*;

#[tokio::main]
async fn main() -> Result<()> {
    Reforge::new()
        .get("/", || async { "Hello Reforge" })
        .run()
        .await
}
```

### Feature‑based application

```rust
use reforge::prelude::*;
mod config; mod features; mod middleware;

#[tokio::main]
async fn main() -> Result<()> {
    Reforge::new()
        .with_config()
        .with_tracing()
        .with_db()
        .with_middleware(middleware::cors())
        .with_features(|f| {
            f.mount(features::health::router())
             .mount(features::users::router())
        })
        .run()
        .await
}
```

Readable. Explicit. Predictable.

---

## The CLI Is the Golden Path

Reforge ships with a CLI that enforces consistency and removes boilerplate.

```
reforge new my-app
reforge run dev
reforge generate module users
reforge generate service user
reforge db migrate
```

The CLI is not optional sugar — it’s a core part of the developer experience.

### Recipes

Recipes let you opt into common capabilities without locking you in:

* database integration
* authentication
* GraphQL
* CORS, rate limiting, metrics

Everything remains transparent and configurable.

---

## Opinionated, Proven Stack

* Async runtime: Tokio
* HTTP layer: Axum (wrapped, not leaked)
* Serialization: Serde
* Database: SQLx (feature‑gated)
* Observability: Tracing
* CLI: Clap
* Hot reload: Notify

These choices prioritize stability, performance, and long‑term maintainability.

---

## Built for Production

Reforge is designed with production realities in mind:

* Safe defaults
* Structured logging
* Deterministic startup failures
* Easy testing at module level
* Clear upgrade paths

You don’t outgrow Reforge — you grow *with* it.

---

## Looking Ahead: Schema‑Driven Development

Reforge’s long‑term vision is **schema‑first development**.

A single schema becomes the source of truth for:

* Rust models
* SQL migrations
* REST endpoints
* GraphQL schemas

Override behavior where needed — without duplicating logic.

---

## Roadmap Snapshot

* **Foundations** — core framework, CLI, modular architecture
* **Stabilization** — tests, error handling, documentation
* **Extensions** — database, auth, GraphQL, CLI recipes
* **Schema‑driven layer** — generation and contracts
* **Ecosystem** — templates, plugins, community crates

---

## Who Is Reforge For?

Reforge is for developers who:

* want Rust’s safety without sacrificing speed
* care about long‑term architecture
* ship real systems, not demos
* value clarity over cleverness

If that sounds like you — welcome.

---

## Status

Reforge is under active development. The public API is stabilizing, and feedback is welcome.

**Build fast. Stay explicit. Scale with confidence.**
