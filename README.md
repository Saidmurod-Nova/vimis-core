# VimiS Core

Shared, platform-independent VimiS business logic written in Rust. This crate is intended to be consumed by the native SwiftUI iOS app and native Kotlin/Jetpack Compose Android app through UniFFI-generated bindings.

## Current foundation

- Shared role and order-status types.
- Checked cart subtotal calculation using the web app's integer UZS amounts.
- Coordinate validation and order-transition rules.
- Unit tests for calculation boundaries and invalid inputs.

## Local development

Install Rust, then run:

```sh
cargo test
cargo fmt --check
```

The Rust crate is the source of truth for shared validation and domain rules. Supabase remains responsible for authentication, authorization, inventory, checkout, and other server-side operations; native clients must call the existing secured RPCs rather than trusting client-side rules for those operations.

## Mobile bindings

The iOS and Android repositories consume this crate using UniFFI. Build scripts and generated language bindings will be added alongside the native apps once their platform build configuration is in place. Do not copy generated bindings into this repository by hand.

## Compatibility

The initial domain types follow the current `Saidmurod-Nova/VimiS` schema and buyer/seller/courier/admin roles. New shared rules must be covered by Rust tests and kept in sync with Supabase RPC behavior.
