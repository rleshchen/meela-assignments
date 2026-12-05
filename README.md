# Take-home task: Client Onboarding Form

## Stack (worth a mention)
* Rust - tokio, sqlx, anyhow, async-graphql, axum
* ReactJS - apollo client, graphql-codegen, shadcn, tailwindcss
## DB structure
![img.png](img.png)
## Batteries included
* Apollo playground for BE (only in dev mode, aka cargo run)
* Code generation for FE "type-safety"
* Happy path integration test
## How to run
### Docker
#### Requirements
 * docker - 29.4.1
 * docker compose - 5.1.3
 * host system - I use Ubuntu 26.04, so any debian based system would do. Can't guarantee Mac or Windows though
* go to artefact folder: ```cd artefact```
* run ```docker-compose build``` or ```docker compose build```(depends on how old your docker is)
* run ```docker-compose up -d``` or ```docker compose up -d```(depends on how old your docker is)
* for default questions to be imported ```psql "$DATABASE_URL" -f 20261205122634_default_questionnare.sql```
* go to [http://127.0.0.1:8080/](http://127.0.0.1:8080/)
#### Known pitfalls
* Sometimes postgres is not opening the ports, try ```docker-compose up -d``` again then
* Application doesn't work without initial data
### Native
#### System requirements
* rustc - 1.94.0
* cargo - 1.94.0
* node - v24.15.0
* postgres - 17
### How to run
Go in each folder, backend and frontend, read README.md, god bless your soul
