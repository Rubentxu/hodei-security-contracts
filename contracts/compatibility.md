# Compatibilidad de contratos de seguridad

Hay tres ejes de compatibilidad distintos. Confundirlos —por ejemplo, asumir
que un mensaje «compila» en bytes implica que la seguridad sigue significando
lo mismo— es un error de contrato.

| Eje | Qué cambia | Regla |
| --- | --- | --- |
| API Rust (`hodei-hrn`, `hodei-authz`) | Tipos y funciones públicas | SemVer: aditivo en patch/minor según la política 0.x del repo; ruptura solo con major o ventana de reexports declarada. Los tipos que cambian de crate se migran con reexport y ventana de compatibilidad. |
| Protocolo (proto/gRPC, cuando exista en el consumidor) | Campos por número y significado | Los números retirados se **reservan**, nunca se reutilizan. `UNSPECIFIED` y todo valor desconocido **no autorizan**: una enumeración desconocida es incompatibilidad, no un permiso. Una nueva obligación de seguridad exige negociar versión/capacidades aunque el mensaje siga siendo compatible en bytes. |
| Semántica de evaluación | Schema Cedar, revisiones de políticas, versión del motor | Se publica como revisión de evaluación (schema + políticas + semántica + versiones de relaciones/atributos). Nunca cambia por una actualización silenciosa de valores por defecto. |

## Versiones

- El contrato HRN se identifica como `hrn:v2` (`hodei_hrn::CONTRACT_VERSION`),
  separado del SemVer del crate. Quien persiste o intercambia HRN debería
  registrar esa versión junto a los datos.
- `hodei-authz` fija su semántica de decisión con los tipos
  `AuthorizationOutcome` (`Permit`/`Deny`/`Indeterminate`) y la clasificación
  versionada de garantías obligatorias. Solo `Permit` permite; `Deny` e
  `Indeterminate` bloquean, con causas distintas.
- El contrato de configuración de seguridad declara su `schema_version`.
  Una versión desconocida (futura) se rechaza al arrancar: no se interpreta
  «a la baja» sin un migrador explícito.

## Reglas comunes

1. Un resultado crítico desconocido nunca permite (CTR-21).
2. Ningún DTO de transporte representa por sí solo un contexto verificado:
   lo deserializado es entrada sin verificar hasta que el adaptador del
   propietario lo verifica.
3. La política de seguridad nunca cambia por un nuevo valor por defecto
   silencioso: defaults nuevos son cambio de contrato y se versionan.
4. La matriz de combinaciones soportadas (versión de librería × protocolo ×
   semántica) se publica con cada release que toque estos ejes.
