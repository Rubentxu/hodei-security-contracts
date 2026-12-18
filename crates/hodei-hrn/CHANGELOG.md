# Changelog

## 0.2.2 — Adaptador histórico explícito

- Nuevo `HistoricalHrn`/`AdaptedHrn`: conversión histórica que preserva la
  cadena original y el origen, convierte Audit Trail (tenant/región
  intercambiados) solo cuando el resultado valida como canónico y rechaza
  las conversiones ambiguas (`global` como región en Audit Trail, Authz v1,
  origen desconocido, Artifacts v1 con región).
- Nuevo `CONTRACT_VERSION` (`hrn:v2`) para registrar la versión del contrato
  junto a los datos persistidos. Sin cambios en el parser ni en `classify`.

## 0.2.1 — Explicit legacy migration context

- **Breaking:** `TryFrom<LegacyHrnFields> for Hrn` is removed. Use
  `LegacyHrnFields::into_canonical(MigrationContext)` with an explicit origin.
- `HodeiAuthzV1`, `AuditTrail`, `Unknown`, and `ArtifactsV1` with a non-empty
  region return `HrnError::AmbiguousOrigin` instead of guessing the account.

## 0.2.0 — HRN v2 contract

- Canonical parsing and serialization of `hrn:<partition>:<service>:<region>:<account>:<type>/<path>`.
- Strict field validation, exact limits and segment-based descendancy.
- `tenant_id`/`resource_id` compatibility aliases and `HrnBuilder` with the 0.1 defaults.
- Origin-aware `classify` rejects ambiguous legacy layouts without provenance.
- `ActionId` is a separate identity with an injective Cedar namespace.
- **Breaking:** public fields are now private; serde uses the canonical string; the `sqlx` feature is removed. See `MIGRATION.md`.
