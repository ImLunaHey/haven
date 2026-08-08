# Shared API contract

`generated/` is produced from the Rust API/domain DTOs by `ts-rs` during `cargo test`.
Do not edit generated bindings by hand. Commit their diffs together with the Rust change that
caused them so frontend contract drift is visible in review.
