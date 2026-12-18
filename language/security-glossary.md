# Glosario de seguridad Hodei

Términos compartidos por Contracts, Authz y Artifacts. Las definiciones son normativas para el MVP; el contrato de HRN manda sobre la sintaxis.

| Término | Definición |
| --- | --- |
| **HRN** | *Hodei Resource Name*. Identidad estable y comparable de un recurso. No es una autorización. |
| **Canónico** | Representación única que produce el parser: `service` en minúsculas y el resto de campos sin reescribir. |
| **Alias** | Forma histórica aceptada que se lee como el mismo identificador, pero que no se reescribe en los datos persistidos. Ejemplo: HRN v1 con región vacía. |
| **Ambigüedad** | Cadena sintácticamente válida cuyo significado depende del sistema de origen. No se convierte sin metadato de origen y decisión explícita. |
| **Partition** | Espacio de nombres superior (`hodei`, `aws`). No se infiere. |
| **Service** | Servicio lógico que posee el recurso (`artifacts`, `iam`). Se canonicaliza a minúsculas. |
| **Region** | Ámbito geográfico o lógico. Vacía representa el scope global/v1 y se conserva. `global` es un valor literal distinto. |
| **Account** | Frontera de aislamiento del recurso. Es sensible a mayúsculas. Un HRN de otra cuenta no es igual aunque el path coincida. |
| **Tenant** | Término histórico de `hodei-authz`; solo equivale a `account` cuando el servicio lo confirma. |
| **Resource type** | Tipo del recurso (`repository`, `User`, `physical-artifact`). Empieza por letra. |
| **Resource path** | Uno o más segmentos separados por `/`. Puede anidarse. No admite `.`, `..`, segmentos vacíos ni `:`. |
| **Descendencia** | Relación padre-hijo por segmentos completos del path, con el mismo scope. No es un prefijo de cadena. |
| **Acción** | Verbo autorizable. Tiene identidad propia (`ActionId`), nunca se representa como HRN de recurso. |
| **ActionId** | Identidad Cedar de una acción: `<Service>::Action::"<name>"`. |
| **Scope** | `partition` + `service` + `region` + `account`. Dos recursos con el mismo path y distinto scope no son iguales. |
| **Deny by default** | Sin una decisión explícita de autorización, el acceso se deniega. Un HRN válido no concede permiso. |
| **Original preservado** | Cadena histórica tal cual se persistió, junto a su origen. Ninguna conversión la sobrescribe: auditar y revertir exige conservarla. |
| **Adaptador histórico** | Conversión explícita (`HistoricalHrn`) que solo convierte cuando el origen hace el resultado determinista; rechaza lo ambiguo sin perder el original. |
| **Cuenta** | Ámbito de aislamiento que el dueño del recurso asigna (campo `account` del HRN). La autoridad es el propietario del recurso, no el llamante. |
| **Generación de recurso** | Número monótono que distingue vidas de un mismo HRN. Retirar y recrear el mismo nombre produce otra generación; los permisos de la anterior no se heredan. |
| **Caller** | Identidad del workload o servicio que llama (credencial de canal/workload). No es el sujeto del que se actúa. |
| **Actor** | Quien actúa en nombre de otro mediante delegación. Distinto del sujeto y del caller de transporte. |
| **Sujeto** | Persona o workload sobre el que recae la decisión (principal verificado). |
| **Rol efectivo** | Rol que la sesión/autoridad aplica en esta petición tras asumirlo; no es cualquier rol asignado al sujeto. |
| **LoginSession** | Sesión de autenticación (dueño: autenticación). Prueba quién es el sujeto; no concede permisos por sí sola. |
| **RoleSession** | Concesión temporal para asumir un rol (dueño: IAM). Tiene confianza, límites, vigencia y revocación propias. |
| **PolicyBinding** | Asociación entre una política y un recurso/generación concretos (dueño: políticas). Al retirar el recurso se invalida; recrear el HRN no la reactiva. |
| **Frescura** | Edad máxima aceptable de un hecho o proyección según el perfil. Una firma prueba procedencia, no actualidad. |
| **Revocación** | Estado por el que una sesión, concesión o binding deja de valer aunque su vigencia no haya expirado. |
| **Indeterminate** | La decisión no pudo verificarse (falta un hecho o garantía obligatoria). Bloquea el acceso igual que `Deny`, pero no es un `Deny`: significa «no comprobable», no «prohibido». |
| **Garantía obligatoria** | Condición que el contrato versionado exige verificada para permitir. Si no puede comprobarse, el resultado es `Indeterminate` en todos los perfiles. |
