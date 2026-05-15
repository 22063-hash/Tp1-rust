# TP1 Secure Log Analyzer

## Objective
This project is a defensive security tool written in Rust.
It analyzes Linux SSH authentication logs and detects failed login attempts.

## Environment Requirements
- Docker Compose
- Rust toolchain
- Cargo

## Build Command
cargo build

## Run Command
cargo run -- samples/auth_sample.log

## Test Command
cargo test

## Docker Compose Usage

Start environment:
docker compose up -d --build

Enter container:
docker compose exec rustlab bash

Workspace path:
cd /workspace/tp1_log_analyzer

## Author
Hawa Blal
