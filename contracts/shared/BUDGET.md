# Presupuesto de pruebas medido antes de fijarlo (HSP-569, AC#5)

Medido el 2026-12-18 en esta estación de trabajo (Linux), con `TMPDIR` y `CARGO_TARGET_DIR` dentro de cada worktree. «Frío» = primer uso de ese directorio destino; «warm» = dependencias ya compiladas en el mismo destino. Los tiempos son de una sola máquina: sirven para fijar un presupuesto inicial y revisarlo tras varias ejecuciones en CI, no como garantía universal.

## Mediciones por fase (base limpia `origin/main`, antes de los cambios)

| Fase | Comando exacto | Tiempo | Resultado |
| --- | --- | --- | --- |
| Contratos: tests | `cargo test --all-targets` | 12,9 s (frío) | rc=0 |
| Contratos: clippy | `cargo clippy --all-targets -- -D warnings` | 4,8 s (deps calientes tras el test) | rc=0 |
| Contratos: vectores | `./scripts/check-vectors.sh` | 0,015 s | rc=0 |
| Authz: tests core | `cargo test -p hodei-authz` | 80,8 s (frío, incluye compilar Cedar) | rc=0 |
| Authz: check `hvp` solo | `cargo check -p hodei-authz --no-default-features --features hvp` | 10,6 s | rc=0 |
| Authz: check sin features | `cargo check -p hodei-authz --no-default-features` | 0,9 s (warm) | rc=0 |
| Authz: check `local+hvp` | `cargo check -p hodei-authz --features hvp` | 34,2 s (rebuild por cambio de features) | rc=0 |
| SDK: check default | `cargo check -p hodei-authz-sdk` | 8,1 s | rc=0 (4 avisos `dead_code` preexistentes en la lib del SDK) |
| Helm rápido | `helm lint ../hodei-artifacts/charts/hodei-artifacts --set graph.credentials.existingSecret=hodei-dgraph-credentials --set graph.tls.caConfigMap=hodei-dgraph-ca --set graph.endpoint=alpha.example.invalid:9080`; `helm template t ../hodei-artifacts/charts/hodei-artifacts -f ../hodei-artifacts/charts/hodei-artifacts/fixtures/profile-nano.yaml`; `helm template t ../hodei-artifacts/charts/hodei-artifacts -f ../hodei-artifacts/charts/hodei-artifacts/fixtures/profile-lean.yaml`; `helm template t ../hodei-artifacts/charts/hodei-artifacts -f ../hodei-artifacts/charts/hodei-artifacts/fixtures/profile-balanced.yaml`; `helm template t ../hodei-artifacts/charts/hodei-artifacts -f ../hodei-artifacts/charts/hodei-artifacts/fixtures/profile-external.yaml`; bucle `for f in ../hodei-artifacts/charts/hodei-artifacts/fixtures/invalid-*.yaml; do helm template t ../hodei-artifacts/charts/hodei-artifacts -f "$f"; done` (ver `registry.json` CTR-25) | 2,3 s | lint rc=0; 15/15 inválidas rechazadas |
| Métricas en limpio | `cargo test --lib handlers::metrics::snapshot_pull_tests` en clon limpio de `hodei-artifacts` en `f4a3af9` | 285,4 s (compilación dominante) | **rc=101: 5 pasados, 8 fallados** (tiempo de test: 0,08 s) |

## Mediciones con la colección HSP-569 (final)

| Fase | Comando exacto | Tiempo | Resultado |
| --- | --- | --- | --- |
| Contratos: fmt/clippy/tests | `cargo fmt --all -- --check` · `cargo clippy --all-targets -- -D warnings` · `cargo test --all-targets` | 0,10 s · 0,31 s · 0,31 s (warm) | rc=0 (incluye `shared_contracts`: 4 tests) |
| Authz: ejecutor colección | `cargo test -p hodei-authz --test contract_cases` | 0,05 s de test; ~0,3 s warm con cargo | rc=0 en 3 ejecuciones seguidas (más 2 pasadas internas por ejecución: 12 casos `decision` × core+embedded, `config` y `freshness`) |
| Authz: suite completa | `cargo test -p hodei-authz` | 0,86 s (warm) | rc=0 |
| Authz: axum | `cargo test -p hodei-authz-axum` | 35,0 s (primera compilación de deps axum en ese destino) | rc=0 |
| Authz: tests `hvp` solo | `cargo test -p hodei-authz --no-default-features --features hvp` | 9,5 s | rc=0 |
| Authz: tests sin features | `cargo test -p hodei-authz --no-default-features` | 1,9 s | rc=0 |
| Authz: tests `local+hvp` | `cargo test -p hodei-authz --features hvp` | 1,9 s | rc=0 |
| SDK: checks por feature | `cargo check -p hodei-authz-sdk --features axum|redis|postgres|full` | 27,5 s · 34,5 s · 59,4 s · 27,9 s | rc=0 en los cuatro (avisos preexistentes); integración con Postgres/Redis real: `NOT_RUN` sin servicios |
| Consumidor publicado | `cargo run --manifest-path examples/published-consumer/Cargo.toml` | 71,2 s (primera compilación) | rc=0 — `published authz consumer OK: alice=Permit bob=Deny` |
| Helm rápido (final) | los comandos `helm` literales de la tabla base (`helm lint` con los tres `--set`, los cuatro `helm template` de perfiles y el bucle `invalid-*`) | 1,8 s | lint rc=0; 4 renders; 15/15 inválidas rechazadas |
| Selección declarada | `./scripts/run-shared-contracts.sh --profile grpc` | — | Ejecutado en la pasada correctiva (ver sección siguiente): rc=0 con `--features hvp`; HVP real `NOT_RUN` |

## Remedición correctiva (subconjunto grpc simulado, tras HSP-568 fusionado en `origin/main`)

Con el adaptador remoto ya fusionado (`27821a1`, publicado como `hodei-authz 0.1.4`), la colección ejecuta el subconjunto representativo `grpc` sobre transporte Cedar simulado contra `RemoteAuthorizationPort`. Tiempos medidos en esta pasada, con `TMPDIR` dentro de cada worktree:

| Fase | Comando exacto | Tiempo | Resultado |
| --- | --- | --- | --- |
| Authz: colección `hvp` (warm) | `cargo test -p hodei-authz --features hvp --test contract_cases` | 0,28 s wall; test 0,05 s (6 tests: 4 de core/shape/config/freshness + 2 grpc) | rc=0 |
| Authz: colección core (warm) | `cargo test -p hodei-authz --test contract_cases` | 1,24 s wall; test 0,06 s (4 tests) | rc=0 |
| Authz: colección `hvp` (frío, destino nuevo) | `CARGO_TARGET_DIR=.tmp-hsp569/cold-target cargo test -p hodei-authz --features hvp --test contract_cases` | 58,58 s wall (compilación de Cedar y dependencias en destino nuevo); test 0,05 s | rc=0 |
| Contratos: colección | `cargo test --test shared_contracts` | test 0,00 s (4 tests) | rc=0 |
| Selección `grpc` | `HODEI_AUTHZ_ROOT=../../hodei-authz/.worktrees/hsp-569-contract-budget ./scripts/run-shared-contracts.sh --profile grpc` | 0,31 s wall | rc=0 (subconjunto simulado; HVP real `NOT_RUN`) |
| Clippy del ejecutor solo | `cargo clippy -p hodei-authz --test contract_cases --features hvp --no-deps -- -D warnings` | — | rc=0 (la puerta completa sigue rc=101 por `vocabulary_contract.rs:505`, preexistente y fuera de alcance) |

El `< 30 s frío` anterior era optimista sin caché: sin destino de compilación caliente, Cedar y las dependencias dominan (58,58 s medidos). El presupuesto de abajo se ajusta a lo medido.

## Inestabilidad (flaky) observada

Ninguna en la colección compartida: el ejecutor se repitió 3 veces seguidas (`3/3 rc=0`), cada ejecución hace 2 pasadas completas internas, y las suites de `hodei-authz` pasaron además bajo tres combinaciones de features. La pasada correctiva repitió la colección core+`hvp` en frío una vez y en warm varias veces (incluida la selección `--profile grpc` del script), siempre rc=0 y sin tocar el reloj fijo. Los casos no usan reloj de pared ni azar: el «now» es `clock.fixedNowEpochSecs` de la colección. La única variabilidad vista es de tiempos de compilación en frío, no de resultados.

## Fallos preexistentes registrados (no arreglados en HSP-569)

1. **`hodei-artifacts`, `handlers::metrics::snapshot_pull_tests`: 8 fallados en base limpia `f4a3af9`** (verificado en clon limpio, rc=101): `a_connected_s3_store_publishes_its_route_counters_and_an_absent_one_reports_closed`, `instrumented_offline_resolution_is_published_without_network_or_identity_labels`, `closed_local_projection_keeps_joint_declarations_out_of_measurements`, `budget_reads_change_with_real_admission_and_restore_after_release`, `successful_public_admissions_publish_histograms_from_the_same_budget`, `process_identity_survives_recomposition_and_changes_between_executions`, `process_instance_probe`, `metrics_require_opt_in_complete_authentication_and_exact_cedar_permission`. Pasan los otros 5 del módulo. Queda en CTR-24 como `fallido`.
2. **`hodei-authz`, puerta clippy de CI**: `cargo clippy -p hodei-authz -p hodei-authz-axum --all-targets --no-deps -- -D warnings` sale rc=101 en `origin/main b242fd7` por `crates/hodei-authz/tests/vocabulary_contract.rs:505` («the borrowed expression implements the required traits»). Probado idéntico con y sin los archivos de HSP-569; el nuevo `tests/contract_cases.rs` sí pasa clippy `-D warnings` en solitario. No se corrige aquí (fuera de alcance); el supervisor debería abrir tarea propia.
3. Avisos `dead_code` preexistentes en la lib de `hodei-authz-sdk` (3–5 según features) en los `check` de arriba; rc=0 en todos.

## Presupuesto inicial propuesto (a revisar tras varias corridas en CI)

Derivado de las mediciones con margen ~2× sobre frío, por fase y con destino frío salvo indicación:

- Puerta rápida de contratos (`fmt`+`clippy`+`test`+`check-vectors`+`check-shared`): **< 120 s frío / < 60 s warm**.
- Colección en `hodei-authz` (`--test contract_cases`, core+embedded+grpc simulado con `--features hvp`): **< 120 s frío / < 5 s warm**; trabajo de test en sí ~0,05 s. El frío se presupuesta desde los 58,58 s medidos en destino nuevo (Cedar/dependencias), no desde el anterior `< 30 s frío` sin caché.
- Suite `hodei-authz` completa: **< 180 s frío / < 30 s warm**; `hodei-authz-axum`: **< 120 s frío**.
- Compilación conjunta declarada (4 combos de `hodei-authz` + SDK default/`full`): **< 300 s frío en total**; en warm, solo rebuild de la crate cambiada.
- Fase rápida helm (lint + renders + inválidas): **< 30 s**.
- Regresión `hodei-artifacts` (bearer/CLI, OCI, publishers, promoción y métricas): **sin presupuesto hasta cerrar el fallo 1 de arriba**; una sola compilación fría del módulo de métricas ya costó ~285 s, así que presupuestarla sin medir por paquete sería ficticio. Se mide y se presupuesta en la tarea que arregle esos 8 fallos.

Declarado `NOT_RUN` en esta propuesta: el transporte HVP real (tonic) del perfil `grpc` —solo se ejecuta el subconjunto sobre transporte simulado—, el perfil `web-oidc`, integración Postgres/Redis del SDK (sin servicios; el `check` sí compiló), `scripts/test-helm-chart.sh` completo de `hodei-artifacts` (se ejecutó la fase rápida equivalente, no el guion entero con sus dobles de red) y todo el clúster (instalación/upgrade/restauración representativos).
