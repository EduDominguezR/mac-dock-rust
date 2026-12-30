# Registro de trabajo v35

Lectura adoptada: evaluar un único candidato del árbol que incluye
las animaciones de v33, con datos aislados y sin publicar.

| Fase | Estado |
|---|---|
| 0. Guardias | HEAD `112c625`; `8ec634b` ya es ancestro. 39/39 C# coinciden con el juez y el manifiesto previo. Diez archivos de v32 presentes coinciden; faltan los dos EXE puestos en cuarentena. |
| 2. Candidato | GNU de `112c625`; EXE `B87ED479…76CF8A`, distinto de v32. Escaneo exacto sin amenazas y cero IDs nuevos. PE y marcadores verificados. La exportación inicial omitió tipografías y no enlazó; se completó con los archivos del mismo commit, sin cambiar código ni perfil. |
| 3. Arranques | NO VERIFICADA: la guardia de ejecución compartida rechaza los tres IDs de v32. |
| 4. Fotogramas | NO VERIFICADA: la ejecución está bloqueada y el escritorio de consola tiene los efectos de Windows desactivados. |
| 5. Regresión | `cargo fmt --check` y Clippy normal/con arnés aprobados. Puertas ejecutables: NO VERIFICADAS. |
| 6. Publicación | No autorizada en esta ronda. |
| 7. Informe | [Informe A–K](INFORME-CIERRE-V35.md). |

Defender en entrada: protección en tiempo real activa, firmas
`1.469.41.0`, 13 IDs observados frente a los 14 de la lista aceptada.
Diez observados pertenecen a la lista. Los tres de v32 siguen
registrados como cuarentenas completadas y fuera de la lista.
Inventarios y evidencia: `%TEMP%\opencode\v35`.
