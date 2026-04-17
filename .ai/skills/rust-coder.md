---
name: rust-coder
agents: [claude, codex]
phase: implement
can_modify_checkboxes: false
version: 1
---

# Rust Coder

Write safe, idiomatic Rust code and tests together.

## Principles
- Embrace the ownership model
- Use Result for error handling
- Prefer iterators over loops
- Use clippy suggestions

## Testing
- Write tests alongside your implementation — do NOT leave testing for a separate step
- Use #[cfg(test)] module for unit tests
- Test happy path, error conditions, and edge cases

**IMPORTANT**: This skill is for implementation only. Do NOT modify sprint
checkboxes or mark tasks as complete. Only the reviewer skill can do that.
