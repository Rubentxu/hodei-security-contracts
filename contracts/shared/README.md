# Contratos compartidos y pruebas con presupuesto (HSP-569)

Colección única y finita de casos para los 32 contratos `CTR-01..32` del paquete de convergencia (`HODEI-CONTRATOS-2026-12-18.csv`). La misma colección alimenta cuatro perfiles —`core`, `embedded`, `grpc` y `web-oidc`— sin multiplicar E2E. Declarar un contrato o un caso **no** es ejecutarlo: el registro distingue `probado`, `omitido`, `fallido` y `bloqueado` por contrato y por perfil.

## Archivos

| Ruta | Qué es |
| --- | --- |
| [`contract-cases.json`](contract-cases.json) | Casos finitos reproducibles: `decision`, `config`, `freshness`, `hrn` y `transport-declared`. Reloj fijo `clock.fixedNowEpochSecs=1700000000`; prohibidos reloj de pared, azar e identificadores generados. |
| [`registry.json`](registry.json) | Mapa CTR-01..32 → perfiles, casos, estado inicial, evidencia (comandos exactos) y condición de desbloqueo de todo lo no probado. Incluye la declaración de combinaciones de features. |
| [`BUDGET.md`](BUDGET.md) | Mediciones de compilación/ejecución por fase **antes** de fijar presupuesto, inestabilidad observada, fallos preexistentes y presupuesto inicial propuesto. |
| [`extensiones-condicionadas.md`](extensiones-condicionadas.md) | Decisión PROP-I-11/HSP-576: evaluación por candidato (segundo IdP/almacén, SCIM, federación, organizaciones, identidad local, separación de procesos, proyección, HA, operador) con evidencia, veredicto y condición exacta de reapertura; invariantes (a)–(e) y validación CTR-05/11/20/21/23. |

Copias sincronizadas: `crates/hodei-hrn/tests/fixtures/shared/` (desde la raíz de este repo, con `scripts/sync-shared-contracts.sh` y verificación en CI con `scripts/check-shared-contracts.sh`) y `crates/hodei-authz/tests/fixtures/contract-cases.json` en el repo `hodei-authz`. Sin dependencias por path entre repos hermanos: la copia en authz se sincroniza a mano en el mismo cambio y su ejecutor fija longitud, hash FNV-1a y conteo de casos de su copia (además de `schemaVersion`, `kind` y `source`) para que la deriva falle ruidosamente.

## Perfiles

| Perfil | Qué ejecuta hoy | Dónde |
| --- | --- | --- |
| `core` | Todos los casos `decision` aplicables (exhaustivo), `config`, `freshness` e `hrn`. | `hodei-authz/tests/contract_cases.rs` (decisiones/config/frescura) y `crates/hodei-hrn/tests/shared_contracts.rs` (HRN + integridad del registro). |
| `embedded` | Los mismos casos `decision` a través del puerto async en proceso (`LocalAuthorizationPort`); el ejecutor afirma igualdad de resultados con `core` caso a caso. | `hodei-authz/tests/contract_cases.rs`. |
| `grpc` | **Ejecutado (subconjunto representativo, transporte simulado).** Permitir, denegar sin política, forbid explícito y dominancia por frescura vía `RemoteAuthorizationPort` con transporte Cedar simulado, más `RawDecision::Unknown(42)`, `TransportError::DeadlineExceeded` tipado y caller ajeno. Excepción bloqueada: `decision/indeterminate-missing-principal-attr`, porque `RawDecision` (API publicada de HSP-568) no tiene variante `Indeterminate` y no se extiende aquí. | `hodei-authz/tests/contract_cases.rs` con `--features hvp` (sobre defaults `local`); HVP/tonic real `NOT_RUN`. |
| `web-oidc` | **Declarado, no ejecutado.** Depende del fixture de proveedor de `hodei-authn` y un IdP de referencia (CTR-03, CTR-13). | Bloqueado; ver `unlockCondition` en el registro. |

## Selección por cambio (regla AC#6)

Un cambio de contrato ejecuta a los consumidores afectados; un cambio local no exige toda la matriz de proveedores.

| Cambio en… | Ejecuta (mínimo) |
| --- | --- |
| `contracts/shared/` o `hodei-hrn` | `cargo test --all-targets` + `./scripts/check-shared-contracts.sh` en este repo, `--profile core` si cambia la semántica de casos. |
| `hodei-authz` (core/config/decision) | `cargo test -p hodei-authz --test contract_cases` y la suite del paquete tocado; combos de features solo si toca capacidades (`bounded_profiles`). |
| Helm del producto (`hodei-artifacts`) | Fase rápida helm (lint, renders de perfiles, bucle `invalid-*`); clúster solo para instalación/upgrade/restauración representativos, declarados `NOT_RUN`. |
| Transporte/remote (simulado; HVP real pendiente) | Subconjunto representativo `grpc` + fallos `transport/*` sobre transporte simulado; nunca la colección exhaustiva por transporte. El HVP real queda `NOT_RUN` hasta ejecutar tonic. |

Comandos: `scripts/run-shared-contracts.sh --profile core|embedded|grpc|web-oidc` o `--ctr CTR-xx` (imprime casos, perfiles, evidencia y desbloqueo). Seleccionar `web-oidc` hoy sale con código 2 y `NOT_RUN bloqueado` a propósito; seleccionar `grpc` ejecuta el subconjunto simulado (`--features hvp` sobre defaults) y declara el HVP real `NOT_RUN`. `HODEI_AUTHZ_ROOT` permite apuntar a otro checkout/worktree de `hodei-authz`.

## Validación rápida y clúster (AC#7)

La fase rápida incluye renders y combinaciones inválidas reutilizando los fixtures existentes de `hodei-artifacts/charts/hodei-artifacts/fixtures/` (perfiles `nano/lean/balanced/external` y 15 `invalid-*.yaml`) sin duplicarlos; el registro CTR-25/CTR-26/CTR-32 cita los comandos exactos. El clúster queda reservado a instalación, upgrade y restauración representativos: en esta propuesta está declarado `NOT_RUN` (CTR-29/30/31 bloqueados con desbloqueo exacto), no ejecutado.

## Estado inicial (resumen)

`probado` 7 (CTR-01, 02, 06, 09, 10, 20, 25) · `fallido` 1 (CTR-24: 8 tests preexistentes de métricas en `hodei-artifacts`, registrados y no arreglados aquí) · `omitido` 8 (CTR-04, 08, 11, 16, 19, 21, 26, 32) · `bloqueado` 16. El detalle por perfil y la condición exacta de desbloqueo de cada `omitido`/`bloqueado` están en [`registry.json`](registry.json) y los valida `tests/shared_contracts.rs`: todo no probado debe declarar su desbloqueo, y todo `probado` debe tener casos ejecutables o referencias ejecutadas.

Ver mediciones y presupuesto propuesto en [`BUDGET.md`](BUDGET.md).
