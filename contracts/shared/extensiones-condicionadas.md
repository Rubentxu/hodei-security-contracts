# Extensiones condicionadas: decisión por candidato (HSP-576, PROP-I-11)

Evaluación de los candidatos de «Extensiones sólo cuando aportan valor» del
paquete de convergencia (`PROP-I-11` en `PLAN-CONVERGENCIA-HODEI-2026-12-18.md`;
anexo en `DESPLIEGUE-HELM-OPERADORES-2026-12-18.md` del mismo paquete). La
naturaleza de esta tarea es una decisión condicionada, no una orden de
construir: ninguna extensión se implementa sin un requisito explícito y un
consumidor presente que la justifique hoy (AC#1). Este documento registra la
búsqueda, la evidencia y el veredicto por candidato, junto con la condición
exacta que reabriría cada uno.

Validación asociada: CTR-05, CTR-11, CTR-20, CTR-21 y CTR-23 sobre el perfil
introducido (registro en [`registry.json`](registry.json)). Como no se
introduce ningún perfil nuevo, la validación consiste en contrastar cada
contrato contra el estado actual y confirmar que su condición de desbloqueo
sigue siendo exacta (§5).

Método: búsqueda en `origin/main` de los tres repos implicados —
`hodei-authz` (`ca60b1c`), `hodei-artifacts` (`b4c2609`) y
`hodei-security-contracts` (`4ca0c6f`)— con `git grep -n -I -E <patrón>`
(cada patrón se cita junto a su resultado), más la validación Helm ejecutada
en esta tarea (§4d) y búsquedas en el backlog único de `hodei-home`
(`backlog search` por «SCIM», «segundo IdP», «operador Kubernetes»,
«organizaciones multi-tenant», «identidad local contraseñas» y «alta
disponibilidad HA HVP»). En el backlog, la única tarea específica que
devuelven esas búsquedas es la propia HSP-576; el único resultado con fondo
en HA es HSP-320 (backup/restore y dos nodos sobre Dgraph, Done), que trata
del plano de datos de artifacts —y registra «NO demostrado: HA/quorum de
Dgraph»— y no es un consumidor de HA de seguridad. Las referencias
`archivo:línea` son sobre esos `origin/main`. Sin resultados significa cero
coincidencias para el patrón indicado en el árbol citado.

## 1. Resumen de decisiones

| Candidato | Consumidor presente hoy | Veredicto |
| --- | --- | --- |
| Segundo IdP (OIDC) | La librería ya es multiproveedor; ningún despliegue declara un segundo | Diferir la activación |
| Segundo almacén de identidad | Puertos sí; adaptador durable ni siquiera el primero | Diferir |
| SCIM | Ninguno; declarado no-objetivo | Diferir |
| Federación empresarial | Solo logout federado; SAML/LDAP en docs deprecadas | Diferir |
| Organizaciones (agregado) | Ninguna; el modelo vivo es la cuenta por defecto | Diferir |
| Identidad local con contraseñas | Ninguna; declarado no-objetivo | Diferir |
| Separación de procesos (HVP) | Cliente/puerto sí; servidor y transporte real, no | Diferir |
| Proyección local de autoridad central | Vocabulario de configuración sí; runtime, no | Diferir |
| HA | Tiendas en memoria de una réplica, declaradas | Diferir |
| Operador Kubernetes propio | Ninguno; Helm directo viable | Diferir |

Ningún candidato cumple hoy AC#1 («hay un consumidor y una garantía necesaria
que justifican el incremento»). Dos matices importantes: el segundo IdP está
descargado en gran parte por la librería ya publicada (§2.1) y la separación
de procesos existe como puerto de cliente (§2.7), pero en ambos casos falta el
consumidor o el otro extremo para justificar construir algo nuevo aquí.

## 2. Detalle por candidato

### 2.1 Segundo IdP (OIDC)

- **Consumidor buscado:** un despliegue que declare dos emisores OIDC reales
  (p. ej. login de personal y de socios, o dos `ResourceServer`) con selección
  por proveedor.
- **Evidencia:** la capacidad ya existe en la librería. `ProviderRegistry`
  (`crates/hodei-authn/src/flow.rs:181`) guarda un mapa por `ProviderId`,
  selecciona por id y propósito (`select`, `flow.rs:231-241`) y verifica cada
  token contra las claves de su proveedor; un fallo «never tries another
  provider» (`flow.rs:243-245`). El login por defecto exige exactamente un
  proveedor de login (`default_login_provider`, `flow.rs:217-229`). JWKS queda
  acotada por proveedor (`ProviderKeyStore`, `flow.rs:184`). En cambio, el
  único consumidor cableado registra un solo proveedor:
  `ProviderRegistry::new(vec![provider], …)` en
  `hodei-artifacts/src/login.rs:216-217`, y el chart declara un único bloque
  `security.authentication` con `provider: ""` por defecto
  (`charts/hodei-artifacts/values.yaml:416-417`); el único valor soportado
  es `oidc`, exigido por la plantilla
  (`charts/hodei-artifacts/templates/deployment.yaml:241-242`) y repetido en
  la validación del binario (`src/config.rs:3654-3656`).
- **Veredicto: diferir la activación.** Un segundo IdP sería sobre todo
  configuración y cableado en el composition root, no librería nueva; pero
  ningún despliegue presente lo declara, así que no hay incremento que
  justificar ni probar.
- **Desbloqueo exacto:** un consumidor con dos emisores reales y una regla de
  selección declarada (qué flujos usan qué proveedor), cableados en el
  composition root.
- **Garantía necesaria si se hiciera:** selección estricta por id/propósito
  sin fallback entre proveedores (ya en la librería), JWKS acotada por
  proveedor y enlace `(issuer, subject)` resuelto por proveedor (CTR-03).

### 2.2 Segundo almacén de identidad

- **Consumidor buscado:** un adaptador físico de identidad/sesiones distinto
  del proceso en memoria, o dos almacenes físicos tras los puertos.
- **Evidencia:** los puertos existen —`IamStore`
  (`hodei-iam/src/store.rs:188`), `SessionStore`
  (`hodei-authn/src/session.rs:400`) y `LoginTransactionStore`
  (`hodei-authn/src/store.rs:21`)—, pero la única implementación en los tres
  casos es en memoria y de un solo proceso: `InMemoryIamStore`
  (`store.rs:265`, impl. en `:302`), `InMemorySessionStore`
  (`session.rs:420`) e `InMemoryLoginTransactionStore` (`store.rs:32`). La
  propia librería declara la durabilidad pendiente:
  «physical durability across restarts belongs to a proprietary-store adapter
  behind the `IamStore` port and is declared pending, not simulated»
  (`hodei-iam/src/lib.rs:22-27`; igual en `hodei-iam/src/store.rs:3-9`).
  En artifacts, `MutationLedger` sigue «in process memory» pendiente del
  adaptador propietario (`src/effective_authorization.rs:30-35`).
- **Veredicto: diferir.** Hoy no falta un *segundo* almacén: falta el primero
  durable. No hay consumidor que exija un segundo adaptador físico.
- **Desbloqueo exacto:** el adaptador propietario (Dgraph) tras `IamStore` y
  el almacén compartido tras `SessionStore`, con su contrato de concurrencia
  (CTR-28) y de migración (CTR-23).
- **Garantía necesaria si se hiciera:** un escritor por agregado, idempotencia
  exactly-once por clave a revisión esperada y evento de auditoría bajo el
  mismo lock que la mutación (`hodei-iam/src/store.rs:3-9`).

### 2.3 SCIM

- **Consumidor buscado:** un IdP/empresa que aprovisione usuarios y grupos
  (altas, cambios, bajas) contra esta plataforma.
- **Evidencia:** `git grep -E "\bSCIM\b"` en `origin/main` de los tres repos
  devuelve un único resultado, y es una exclusión explícita:
  «Non-goals: passwords, MFA, SAML/LDAP/SCIM, user administration»
  (`hodei-authn/README.md:85`). Cero endpoints de aprovisionamiento, cero
  consumidores.
- **Veredicto: diferir.**
- **Desbloqueo exacto:** un IdP concreto que exija aprovisionamiento SCIM
  entrante, con el mapeo de atributos y de ciclo de vida acordado con IAM.
- **Garantía necesaria si se hiciera:** atributos solo de productores
  autorizados y `Indeterminate` si falta una garantía obligatoria (CTR-05);
  los productores no se confían por venir de un grafo del usuario.

### 2.4 Federación empresarial

- **Consumidor buscado:** una empresa cuyo IdP deba federarse entrante
  (SAML u OIDC corporativo con brokering), distinto del logout federado.
- **Evidencia:** el logout federado ya existe y es explícito —solo ocurre si
  se pide (`?federated=true`) y el proveedor anunció
  `end_session_endpoint`; la respuesta declara qué alcance ocurrió— en
  `hodei-authn/src/axum.rs:23-29` y `:561-590`, ejercido en
  `hodei-artifacts/tests/hsp571_session_it.rs:733-774`. Eso no es federación
  empresarial entrante. SAML/LDAP solo aparecen como no-objetivo
  (`hodei-authn/README.md:85`) y en el PRD histórico de artifacts
  (`docs/prd.md:119`, `:424`, `:803`), documento clasificado `deprecada` en
  `ARCHITECTURE_STATUS.md:140-141`. Ningún código SAML/LDAP en `src/`.
- **Veredicto: diferir.**
- **Desbloqueo exacto:** un requisito empresarial explícito con IdP SAML (o
  federación OIDC) nombrado, sus metadatos y el mapeo a enlace
  `(issuer, subject)`.
- **Garantía necesaria si se hiciera:** emisor/audiencia/propósito verificados
  por proveedor, sin activar un proveedor más débil ante credencial inválida
  (desbloqueo de CTR-03), y sin ciclo HVP–IAM–HVP (CTR-05).

### 2.5 Organizaciones / multi-tenancy como agregado

- **Consumidor buscado:** un agregado Organización con jerarquía, membresía
  propia o límites tipo SCP que un producto deba administrar.
- **Evidencia:** el estado vivo lo niega expresamente: «No hay organizaciones
  ni SCP. El modelo vivo es la cuenta por defecto»
  (`hodei-artifacts/ARCHITECTURE_STATUS.md:128`). El aislamiento actual es por
  cuenta derivada del HRN verificado, nunca por cabecera del cliente: el
  middleware «never reads `x-tenant-id` or any client-supplied tenant as
  identity» (`hodei-authz-axum/src/middleware.rs:16-19`). El vocabulario IAM
  conoce `AccountId`, grupos y asignaciones; no existe un agregado
  Organización en `hodei-iam` (`src/model.rs` sin resultados para
  `Organization`).
- **Veredicto: diferir como agregado nuevo.** El aislamiento por cuenta/HRN
  ya cubre al consumidor presente; no hay consumidor de jerarquías de
  organización.
- **Desbloqueo exacto:** un producto que necesite administrar jerarquías de
  organizaciones (membresías, límites heredados) como hecho propio, con su
  dueño de datos declarado.
- **Garantía necesaria si se hiciera:** un escritor por agregado (CTR-07) y
  resolución de atributos solo por puertos de sus dueños (CTR-05).

### 2.6 Identidad local con contraseñas

- **Consumidor buscado:** un despliegue sin IdP externo que autentique
  personas con credenciales locales.
- **Evidencia:** no-objetivo explícito («passwords», `hodei-authn/README.md:85`).
  `git grep -E "password|argon2|bcrypt" origin/main --
  crates/hodei-authn/src crates/hodei-iam/src` devuelve cero líneas. En
  artifacts el login declarable es OIDC y nada más:
  «Browser login requires …AUTHENTICATION_PROVIDER=oidc (the only supported
  value)» (`src/config.rs:3654-3656`). Las menciones a «contraseña» en
  artifacts son la ACL de Dgraph del despliegue, no identidad de usuario.
- **Veredicto: diferir.**
- **Desbloqueo exacto:** un despliegue sin IdP alcanzable que aun así deba
  autenticar personas, con requisito explícito de custodia de credenciales.
- **Garantía necesaria si se hiciera:** hash de contraseñas con sal y coste
  actual, limitación de intentos, recuperación y revocación observables;
  ninguno de estos hechos existe hoy.

### 2.7 Separación de procesos (HVP)

- **Consumidor buscado:** decisiones de autorización ejecutadas en un proceso
  de servicio independiente, servido por gRPC real, adoptado por un producto.
- **Evidencia:** existe el lado cliente y el vocabulario, no el servicio en
  estos repos. El puerto remoto es público (`RemoteAuthorizationPort` sobre
  `AuthorizationTransport`), con plazo y fallos de transporte tipados a
  `Indeterminate` bloqueante y «no fallback to a local or stale decision»
  (`hodei-artifacts/src/effective_authorization.rs:23-29`). Pero no hay
  servidor HVP ni transporte tonic cableado: las únicas implementaciones de
  `AuthorizationTransport` en artifacts son simuladas —los dobles de test
  (`effective_authorization.rs:600-628`) y `CedarTransport` en
  `tests/hsp572_iam_admin_it.rs:318-341`, también simulado y con el
  transporte real declarado `NOT_RUN`— y el arranque se niega en modo grpc
  (§4a). `git grep -E "tonic::transport::Server"` en `hodei-authz`
  `origin/main` devuelve cero líneas; el único `serve` es el ejemplo Axum.
  El HVP como servicio vive fuera de estos tres repos (anexo de despliegue
  D6) y no es un consumidor presente aquí.
- **Veredicto: diferir la separación como servicio servido.** No se construye
  un servidor HVP en `hodei-authz` ni en artifacts sin el repo dueño y un
  producto que lo adopte por transporte real.
- **Desbloqueo exacto:** el servicio HVP sirve gRPC real (TLS, identidad de
  workload y audiencia separadas) y un producto cablea su
  `AuthorizationTransport` tonic, con la prueba `grpc` real ejecutada.
- **Garantía necesaria si se hiciera:** un escritor por agregado y ningún
  ciclo síncrono nuevo de autorización (AC#4); llamante y sujeto distintos y
  verificados cada uno por su autoridad (CTR-04).

### 2.8 Proyección local de autoridad central

- **Consumidor buscado:** un producto que evalúe localmente sobre una copia
  proyectada desde la autoridad central, tolerando desconexión acotada.
- **Evidencia:** el vocabulario de configuración existe y está probado como
  *configuración*: `ExecutionProfile::LocalWithCentralProjection`
  (`hodei-authz/src/config.rs:43-45`) exige autoridad central y cota de
  frescura positiva, y rechaza la cota cero porque «an unbounded projection
  would hide revocations it cannot know about» (`config.rs:259-266`); el caso
  `config/projection-valid` de CTR-20 lo ejercita. Pero ningún runtime de
  proyección está activo en ningún producto: no hay cargador de snapshots en
  `hodei-authz` (búsqueda de loader/proyección ejecutable sin resultados más
  allá de la validación) y artifacts rechaza el modo snapshot en tres capas
  (§4a). Leer `projection-valid` como «la proyección está implementada» sería
  falso: es validez del vocabulario, no del perfil servido.
- **Veredicto: diferir el runtime.**
- **Desbloqueo exacto:** un consumidor desconectado real más el runtime de
  proyección con frescura, revocación y reacción ante partición documentados
  y ejercidos (AC#3); nunca como fallback.
- **Garantía necesaria si se hiciera:** cota positiva declarada; fuera de
  cota, `Indeterminate(StaleFacts)`, y las revocaciones recibidas bloquean a
  cualquier edad. Esa semántica de partición ya existe como vocabulario y es
  la base de esta condición: `DisconnectedProjection` solo acepta el margen
  declarado y no puede prometer revocaciones no recibidas
  (`crates/hodei-authz/src/vocabulary.rs:360-363`), y fuera de la cota el
  resultado es `Indeterminate(StaleFacts)` y ante una revocación
  `Indeterminate(Revoked)` a cualquier edad
  (`crates/hodei-authz/AUTHORIZATION.md:147-149`); la proyección nunca se
  vuelve escritora (CTR-23).

### 2.9 Alta disponibilidad

- **Consumidor buscado:** réplicas del servicio de seguridad o de IAM/sesiones
  atendiendo la misma autoridad sin perder escrituras ni revocaciones.
- **Evidencia:** las tiendas son de una réplica y lo declaran:
  `InMemoryIamStore` «does not survive a restart and replicas do not share
  it» (`hodei-iam/src/store.rs:7-9`); la tienda de sesiones en memoria es
  «process-local — single replica — until a shared `SessionStore`
  implementation exists» (`hodei-authn/README.md:82-83`); el ledger de
  artifacts no sobrevive reinicio ni da exactly-once entre réplicas
  (`effective_authorization.rs:30-35`). El HPA del chart de artifacts escala
  la API del producto bajo autoridades S3, no la seguridad (§4e), y el propio
  anexo advierte que aumentar réplicas no convierte ficheros locales en HA.
  Sin backend compartido soportado, más réplicas serían estados divergentes
  bajo un mismo endpoint, que es justo lo que CTR-28 prohíbe.
- **Veredicto: diferir.**
- **Desbloqueo exacto:** adaptador durable y compartido para IAM, sesiones y
  policies (o el almacén del producto que los aloje) con su contrato de
  concurrencia y rollout ejecutado (CTR-28).
- **Garantía necesaria si se hiciera:** sesiones y revocaciones compartidas
  entre réplicas, migraciones con exclusión (no una escritora por réplica) y
  recuperación demostrada sobre el backend seleccionado (AC#7).

### 2.10 Operador Kubernetes propio

- **Consumidor buscado:** una automatización (upgrades coordinadas, backups,
  rotación, comprobaciones) que Helm/GitOps directo no cubra.
- **Evidencia:** no existe controlador ni CRD propio de seguridad.
  `git grep -E "kind: CustomResourceDefinition"` en `origin/main` de los tres
  repos devuelve cero líneas. `DeploymentManager::Operator`
  (`hodei-authz/src/config.rs:67-68`) es vocabulario del eje de gestión, no
  una implementación. El único componente con RBAC de lectura en artifacts,
  el `deployment-collector`, solo hace `get/list` en un namespace y «never
  watch, never ClusterRole, never secrets»
  (`deploy/deployment-collector/rbac.yaml:3-7`, reglas en `:20-25`): es un
  colector, no un operador que reconcilie esta base. Helm directo sí funciona
  (§4d).
- **Veredicto: diferir.**
- **Desbloqueo exacto:** una automatización nombrada que Helm/GitOps no
  pueda expresar, con inventario de propiedad por recurso y campo (CTR-27).
- **Garantía necesaria si se hiciera:** reconciliación idempotente, RBAC
  acotado a namespaces y tipos necesarios, conservación de datos por defecto
  al borrar la CR, y ningún segundo gestor sobre los mismos objetos (AC#6).

## 3. Criterios de reapertura

Una extensión se reabre —y solo entonces se construye el incremento mínimo—
cuando concurran estas tres condiciones, registradas en la tarea que la
reabra:

1. **Consumidor nombrado y presente:** un despliegue, producto o IdP concreto
   (persona u organización identificable) que necesite la capacidad, no una
   categoría genérica («las empresas», «el futuro»).
2. **Garantía necesaria enunciable:** el hecho de seguridad que sin la
   extensión se perdería (frescura, revocación, un solo escritor, propiedad
   de recursos), con el contrato CTR que lo ejercita.
3. **Perfil introducido declarado:** ejecución, autoridad de datos y gestor
   de despliegue según el vocabulario de `SecurityConfig` (CTR-20), con sus
   capacidades opcionales declaradas y su validación acotada al perfil
   introducido (CTR-05, 11, 20, 21 y 23 según aplique).

«Existe el puerto tras el que podría ir» no es un desbloqueo: es la condición
de posibilidad, ya cumplida en varios candidatos (§2.1, §2.2, §2.7).

## 4. Invariantes transversales verificadas en el estado actual

### (a) Proyección central: no hay perfil snapshot activo ni fallback

El modo snapshot se rechaza en tres capas en artifacts: el schema del chart
solo admite `embedded` y `grpc` (`values.schema.json:236`, enum
`"mode": {"type": "string", "enum": ["embedded", "grpc"]}`); la plantilla
falla el render para cualquier otro modo (`templates/deployment.yaml:197-198`);
y el binario rechaza `snapshot` en la puerta de arranque
(`src/config.rs:3311-3315` lo declara no soportado;
`src/effective_authorization.rs:88` devuelve `UnsupportedMode`, ejercido en
`profile_gate_maps_modes_and_rejects_snapshot`, `:767-773`). En modo `grpc`
sin transporte cableado el binario se niega a arrancar en vez de degradar a
local: «grpc authorization profile selected but this binary has no HVP
transport wired: refusing to fall back to local evaluation»
(`src/bootstrap.rs:1044-1047`). No existe fallback silencioso en ninguna
dirección.

### (b) Un escritor por agregado, sin ciclos síncronos nuevos

IAM escribe solo a través de `IamAdminService`: identidades, enlaces
`(issuer, subject)`, grupos, membresías y asignaciones aterrizan únicamente
tras un `Permit` del puerto común, a revisión esperada y con clave de
idempotencia; el documento Cedar de policies se consulta en solo lectura
(CTR-07, `core` probado en [`registry.json`](registry.json); `hodei-iam`
declara la misma separación en `src/lib.rs:3-11`). La administración nunca
decide por su cuenta ni la proyección escribe: el eje de autoridad de datos
declara un único dueño escritor por perfil (`config.rs:48-56`) y un
`LocalStore` no puede proyectar porque «has no authority to project from»
(`config.rs:281-286`). Del lado de consumo, el puerto remoto aplica plazo y
mapea fallos a `Indeterminate` sin consultar al motor local
(`effective_authorization.rs:23-26`), y los atributos solo pueden venir de
productores autorizados. Que no exista hoy un ciclo HVP–IAM–HVP no está
demostrado end-to-end: es una precondición exigible —el ciclo está prohibido
por contrato (CTR-05 `bloqueado`, sin fixture de resolución por puertos de
dueño) y el servidor HVP futuro depende además del transporte real `NOT_RUN`
(§2.7)—, sobre la base sólida verificada de un solo escritor y sin fallback
en el puerto. A modo de
agregado distinto, el CAS de artifacts mantiene su guarda de un escritor
(`templates/_storage.tpl:164`): la seguridad remota no la levanta
(`templates/deployment.yaml:193`).

### (c) No se anuncia paridad total con Spring Security ni con AWS IAM

Búsqueda de `Spring Security` en los README de los tres repos: cero
resultados. De AWS IAM solo hay «inspired by AWS IAM»
(`hodei-authz/crates/hodei-authz-sdk/README.md:3`), que es inspiración, no
paridad; y la semántica de límites declara lo contrario de la paridad:
«deliberately simpler than exact AWS IAM/SCP semantics»
(`hodei-artifacts/src/authorization.rs:285-286`). No se encontró ninguna
afirmación falsa de paridad total, así que no procede corrección alguna.

### (d) Helm directo viable sin operador Hodei

Ejecutado en esta tarea (HSP-576) contra el chart de `origin/main` extraído
sin tocar el checkout de artifacts, con `helm v4.3.3`:

- `helm lint` con el conjunto de credenciales del registro CTR-25: 0 fallos.
- Renders correctos de los perfiles `nano`, `lean`, `balanced`, `external` y
  `grpc` (el render `grpc` prueba configuración; el arranque grpc se niega
  por (a), que es la conducta declarada).
- 22/22 fixtures `invalid-*.yaml` rechazadas, incluida
  `invalid-authz-snapshot.yaml` (error de schema en
  `/security/authorization/mode`).
- El render `nano` contiene un `Deployment`, sin HPA y sin CRDs.

Deriva de conteo anotada, sin corregir el registro: el conteo actual de
fixtures `invalid-*.yaml` en `origin/main` es 22, mientras el README de
`contracts/shared` y la referencia de CTR-25 en `registry.json` aún dicen 15.

El chart despliega el producto sin ningún operador Hodei (AC#6, primera
mitad). El operador seguiría siendo opcional y condicionado (§2.10).

### (e) CRDs, HPA y operador: lifecycle

No existe CRD propio de Hodei en ninguno de los tres repos (patrón
`kind: CustomResourceDefinition`: cero líneas en `origin/main`), ni
controlador que reconcilie recursos de seguridad (§2.10); por tanto no hay
lifecycle de CRD propio que declarar, y CTR-27/CTR-30 permanecen bloqueados
con su desbloqueo exacto. Lo que sí existe, con lifecycle explícito:

- **HPA del chart de artifacts** (no de la capa de seguridad): opt-in,
  apagado por defecto; cuando está activo posee el número de réplicas y el
  `Deployment` no renderiza `replicas` (`templates/hpa.yaml:1-5`); se niega
  bajo el proveedor `filesystem` de un solo escritor (`hpa.yaml:22-23`) y
  exige `metrics-server` (`hpa.yaml:10-12`). Gestor: la release de Helm.
- **CRDs externas de Prometheus Operator** (`monitoring.coreos.com/v1`):
  el chart las consume, no las instala —«este chart no instala el operador»
  (README del chart, precondición en `:141-145`)—; `ServiceMonitor` y
  `PrometheusRule` son opt-in y apagados por defecto, con la precondición
  declarada en sus plantillas (`templates/servicemonitor.yaml:2-5`,
  `templates/prometheusrule.yaml:2-6`). Gestor: el operador Prometheus
  preexistente del clúster; dueño de los objetos de la release: Helm.

## 5. Validación CTR-05, 11, 20, 21 y 23 sobre el perfil introducido

No se introduce ningún perfil; por tanto ningún estado pasa a `probado` por
esta tarea, y el registro no cambia (§5.1). Lo que sí queda verificado es que
las condiciones de desbloqueo vigentes describen exactamente lo que tendría
que ejecutarse si uno de estos candidatos se reabriera:

| Contrato | Estado en [`registry.json`](registry.json) | Qué confirma esta evaluación |
| --- | --- | --- |
| CTR-05 Autoridad de atributos | `bloqueado` | SCIM, federación y segundo almacén serían productores nuevos; sin consumidor no hay fixture de resolución por puertos de dueño que ejecutar. Desbloqueo intacto: fixtures IAM/producto/policies + recorrido integrado. |
| CTR-11 Frescura, caché y revocación | `omitido` (`core` probado en su alcance) | Sin proyección ni caché nueva, la frescura acotada sigue siendo el recorrido pendiente al introducirla. Desbloqueo intacto: traversal TTL con caché al reloj fijo. |
| CTR-20 Composición por capacidades | `probado` en `core`/`embedded`; `omitido` en `grpc`/`web-oidc` | El vocabulario acepta los tres perfiles (incluida la proyección) solo como configuración; ningún runtime nuevo los sirve (§2.7, §2.8). La evidencia registrada de CTR-20 es solo cargo; la fase Helm de (d) es evidencia de CTR-25 (§5.1), no de este contrato: el chart rechaza combinaciones contradictorias antes del rollout. |
| CTR-21 Compatibilidad de contratos | `omitido` | Ningún candidato presente introduce versión ni proto nuevos; `UNSPECIFIED` o resultado desconocido sigue sin poder permitir, y la fidelidad `EvaluationError` sobre gRPC sigue bloqueada por el gap `RawDecision::Indeterminate` que el `unlockCondition` vigente declara (API publicada de HSP-568, no extendida aquí). Desbloqueo intacto: fixtures de versión sobre transporte real. |
| CTR-23 Migración y reversión | `bloqueado` | No hay transferencia de escritor ni segundo almacén que migrar (§2.2). Desbloqueo intacto: contrato de migración por dueño sobre conjunto controlado, sin dual-write permanente. |

### 5.1 Registro CTR: sin cambios, y por qué

El registro `contracts/shared/registry.json` (y su copia sincronizada en
`crates/hodei-hrn/tests/fixtures/shared/`) **no se modifica**: la evidencia
de HSP-576 no mueve ningún estado (nada nuevo se ejecutó contra CTR-05, 11,
20, 21 o 23 más allá de la fase rápida Helm ya citada por CTR-25 —la
evidencia registrada de CTR-20 es solo cargo—) ni
precisa ningún desbloqueo más allá de lo ya declarado. Marcar algo `probado`
sin ejecución violaría la semántica del propio registro («partial coverage is
never presented as full execution», `registry.json` →
`statusSemantics.probado`). Las condiciones exactas de reapertura de cada
candidato quedan en §2 y §3 de este documento, referenciando los
`unlockCondition` vigentes.

## 6. Fuentes

- Paquete `hodei-base-reutilizable-2026-12-18.zip`: `PROP-I-11` en
  `PLAN-CONVERGENCIA-HODEI-2026-12-18.md`; criterios CTR-05/11/20/21/23 en
  `HODEI-CONTRATOS-2026-12-18.csv`; anexo
  `DESPLIEGUE-HELM-OPERADORES-2026-12-18.md` (§5 propietarios, §6 estado y
  escalado).
- Tarea HSP-576 (`backlog task view HSP-576` desde `hodei-home`): AC#1-#7.
- Código contrastado en `origin/main` de `hodei-authz`, `hodei-artifacts` y
  `hodei-security-contracts` según las citas `archivo:línea` de §2 y §4.
- Validación Helm ejecutada en esta tarea (§4d): lint, cinco renders y
  rechazo de fixtures inválidas contra el chart extraído de `origin/main`.


