# Rust Banking System: OOP & Encapsulation Edition

A lightweight, command-line banking application developed in Rust. This project serves as a practical implementation of core systems programming concepts, focusing on memory safety, ownership semantics, and applying Object-Oriented Programming (OOP) patterns within Rust's multi-paradigm architecture.

## Status: Core System Completed
Currently following the **Stephen Grider Rust Course**. This project serves as a "Proof of Work" for strict data encapsulation and borrowing rules.

## Engineering Highlights
- **Data Encapsulation**: Strict separation of internal state and external logic. Transaction mathematics are handled exclusively within domain-specific implementation blocks.
- **Ownership & Borrowing**: Safe memory management using references (`&`) and mutable references (`&mut`) to pass data without unnecessary cloning or violating the borrow checker.
- **Iterator Chains**: Functional programming techniques (`.iter().map().sum()`) applied to standard vector collections to aggregate bank liquidity efficiently.
- **Struct Composition**: Grouping related data and behavior to mimic classical OOP classes without relying on inheritance.

## Current Features
- [x] **Account Management**: Creation of individual bank accounts utilizing strictly typed data structures.
- [x] **Transaction Processing**: Secure deposit and withdrawal methods that mutate account states in place.
- [x] **Ledger Aggregation**: Bank-level functionality to calculate total liquidity across all active accounts.
- [x] **Summary Generation**: Automated formatting of account IDs, holders, and balances for terminal output.

## Development Environment
Built and tested in a professional-grade systems environment:
- **Host OS**: Windows 10
- **Kernel**: WSL2 (Windows Subsystem for Linux)
- **Environment**: Ubuntu 24.04.3 LTS (Noble Numbat)
- **Toolchain**: Rustc 1.94.0 / Cargo 1.94.0
- **IDE**: VS Code (Remote-WSL Extension)

## Setup & Execution
Ensure you have the Rust toolchain installed. You can verify your environment and launch the project by running the following commands in your Ubuntu CLI:

```bash
# 1. Verify your local environment versions
rustc --version
cargo --version
lsb_release -a

# 2. Clone the project repository
git clone [https://github.com/iHuGi/rust_bank.git](https://github.com/iHuGi/rust_bank.git)
cd rust_bank

# 3. Run the application
cargo run -q