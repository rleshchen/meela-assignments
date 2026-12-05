# Backend template

## Setup
0. Run ```docker-compose up -d``` to start the db (postgres)
1. Run ```cargo build``` to create install dependencies
2. Run ```sqlx migrate``` to create initial tables
3. Run ```cargo make seed``` to create initial questionnare
## Usage

Start the server

```
cargo run
```
