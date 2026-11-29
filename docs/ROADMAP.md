# Hoja de ruta

VRes se construye por **fases**. Cada fase termina en una versión instalable: compila, pasan las pruebas, se publica en [Releases](https://github.com/Gxnza48/VRes/releases) y las instalaciones existentes se actualizan solas. No se empieza una fase con la anterior a medias.

| Fase | Entrega | Versión | Estado |
|---|---|---|---|
| **F0** | Repo, base de la app, documentación, CI y actualizaciones automáticas | v0.1 | ✅ |
| **F1** | Motor de color + pestaña Pantalla | v0.1 | ✅ |
| **F2** | Resolución estirada, Hz y HDR | v0.2 | ✅ |
| **F3** | Vibrance por driver | v0.3 | ✅ |
| **F4** | Crosshair | v0.4 | ✅ |
| **F5** | Looks, Biblioteca, códigos y color avanzado | v0.5 | ✅ |
| **F6** | Perfiles por juego | v0.6 | ✅ |
| **F7** | Dark Boost y Zoom | v0.7 | ✅ |
| **F8** | Personalizar y Más (la pestaña Monitor se quitó en la v0.9) | v0.8 – v0.9 | ✅ |
| **F9** | ~~Control desde el celular~~ | — | ✖ Descartada |
| **F10** | Resoluciones personalizadas, asistentes por juego, firma | v1.0 | 🗓 |

Con **F2**, VRes ya ofrece gratis todo lo que la competencia ofrece en su plan gratuito; con **F7**, todo lo de sus planes pagos.

---

## F0 — Base de la app

- [x] Repositorio público con licencia GPL-3.0
- [x] Workspace de Rust: `vres-core`, `vres-win`, `vres-engine`, `vres-cli` y la app de Tauri
- [x] Interfaz con las 9 secciones, en español, inglés y portugués
- [x] Bandeja del sistema; la ventana se crea a demanda y se destruye al cerrarla
- [x] Instancia única; `vres.exe --shutdown`, `--reset` y `--version`
- [x] `vres-cli status | reset | shutdown`
- [x] CI: formato, clippy, tests de Rust y de la interfaz, traducciones, tokens, compilación
- [x] Release automático firmado (v0.1.0)
- [ ] Verificar la actualización automática con la próxima versión
- [x] Medición del ciclo de vida de WebView2: al cerrar la ventana se liberan ~455 MB ([resultados](hardware/RESULTADOS.md))

## F1 — Motor de color y pestaña Pantalla

- [x] Matemática de color con pruebas de propiedades: matriz de saturación con límite seguro, rampas de gamma monótonas compuestas sobre la calibración de cada monitor
- [x] Enumeración de monitores con nombre real, Hz exactos, GPU y estado de HDR
- [x] `vres-cli monitors | diag | mag | ramp | probe | selftest`, verificados en hardware real ([resultados](hardware/RESULTADOS.md))
- [x] Motor en un hilo propio: aplica solo lo que cambió, lo relee para confirmarlo y reaplica tras Alt+Tab, bloqueo, suspensión o cambio de pantalla
- [x] Red de seguridad: originales guardados antes de tocar nada, restauración al salir, ante un fallo y al próximo arranque (modo seguro); atajo `Ctrl + Alt + Shift + R`; `vres.exe --reset`; verificada de punta a punta en hardware real
- [x] Pestaña **Pantalla**: monitores con tilde, Identificar, estado en vivo, Comparar, Restablecer, saturación 0–300 % y ajuste fino
- [x] Bandeja con Pausar y Restablecer; Más: iniciar con Windows y copiar diagnóstico
- [x] Publicación de la v0.1.0, con el logo y la identidad visual nuevos
- [x] Prueba a ojo de la interfaz (lista manual de la fase)

## F2 — Resolución

- [x] Modos de cada monitor (actual, de Windows y nativa) y cambio **temporal**: nunca se escribe en el registro y, si VRes muere, Windows lo deshace solo
- [x] Presets estirados propios (4:3, 5:4, 16:10 e intermedios) que indican si el monitor ya los admite; lista completa con filtros; constructor personalizado
- [x] Escalado estirado, mantener aspecto o centrado, releído después de aplicar (se avisa si la placa o el monitor lo ignoran)
- [x] Cuenta regresiva "Conservar / Revertir" (10, 15 o 30 s) que vuelve sola aunque la ventana esté cerrada
- [x] HDR on/off por monitor, restaurado al salir
- [x] Atajo nativa ↔ estirada (solo a modos ya conservados) con tonos; grabador de atajos que avisa los choques conocidos
- [x] `vres-cli mode list | test | set`, `hdr get | set`, `probe mode-kill-revert` y `probe engine-modes`, verificados en hardware real ([resultados](hardware/RESULTADOS.md))
- [ ] Prueba a ojo: la estirada llena la pantalla sin barras en cada monitor

## F3 — Vibrance por driver

- [x] NVIDIA (NVAPI, variante `Ex` y clásica) y AMD (ADL), elegidos por monitor según la GPU que lo maneja (LUID); DLL cargadas solo desde System32
- [x] Escala de VRes 0–100 (50 = sin tocar el driver) traducida por tramos al rango real de cada driver
- [x] Nivel original guardado en `restore.json` antes de tocarlo y restaurado al salir, ante un fallo y al próximo arranque; reparación si otro programa lo cambia (sin pelear indefinidamente)
- [x] Planificador: vibrance por driver en los monitores que la tienen, emulada en la matriz si ninguno la tiene, y aproximación de la saturación cuando la matriz queda en pausa
- [x] Tarjeta **Vibrance digital** en Pantalla, con el driver y el valor original de cada monitor
- [x] `vres-cli vibrance get | set` y `probe engine-vibrance`, verificados en las dos GPU ([resultados](hardware/RESULTADOS.md))
- [ ] Intel (IGCL): queda emulada hasta que alguien de la comunidad pueda probarla

## F4 — Crosshair

- [x] Ventana transparente que no intercepta clics ni foco, siempre encima (se vuelve a subir al cambiar de ventana), dibujada por un renderer único en `vres-core` (el mismo de la vista previa)
- [x] Formas por partes (brazos, punto, anillo), contorno, opacidad, rotación, escala, desplazamiento, imagen propia, monitor destino y "ocultar en capturas"
- [x] Presets propios y crosshairs guardados
- [x] `vres-cli overlay test`: centrado exacto al píxel y oculto en capturas, en las dos pantallas ([resultados](hardware/RESULTADOS.md))
- [ ] Código para compartir e historial: llegan con la Biblioteca (F5)
- [ ] A ojo: centrado sobre un juego en ventana sin bordes en cada monitor

## F5 — Looks, Biblioteca, códigos y color avanzado

- [x] Biblioteca local (en `settings.json`): looks guardados con juego y favoritos, crosshairs guardados y resoluciones conservadas, con búsqueda y filtro por juego
- [x] Looks propios: cuatro generales y dos por cada uno de los seis juegos
- [x] Códigos para compartir `VRL1-…` (look), `VRC1-…` (crosshair) y `VRR1-…` (resolución): TLV + CRC-32 en Base32 de Crockford, tolerantes a errores de copiado y a campos desconocidos; pruebas de propiedades de ida y vuelta
- [x] Fórmula de luminancia, giro de tono, oscurecer un color, ayudas para daltonismo (Machado et al., 2009) y cuidado visual
- [x] Popup rápido junto a la bandeja: color, saturación, vibrance y looks
- [x] `vres-cli share encode | decode`
- [ ] Código de perfil `VRP1-…`: llega con los perfiles (F6)
- [ ] A ojo: que los looks incluidos se vean razonables en cada juego

## F6 — Perfiles por juego

- [x] Detección del juego en primer plano por el nombre del ejecutable (foto de la lista de procesos), **sin abrir nunca su proceso**
- [x] Fortnite, VALORANT, CS2, Apex Legends, Rust y Rainbow Six Siege, y cualquier otro juego (elegido entre los programas abiertos)
- [x] Look y crosshair del perfil solo con el juego al frente (Alt+Tab vuelve al escritorio); resolución desde que el juego abre hasta que cierra (se vigila cada 3 s)
- [x] Pestaña Perfiles y aviso en Pantalla cuando un perfil está en uso
- [x] `vres-cli fg watch`
- [ ] Código de perfil `VRP1-…` y submenú de perfiles en la bandeja
- [ ] A ojo: abrir cada juego instalado activa su perfil y Alt+Tab restaura el escritorio, sin parpadeos

## F7 — Dark Boost y Zoom

- [x] Dark Boost: levanta sombras y negros por rampa (funciona aunque el color esté apagado y en pantalla completa exclusiva); tinte e inversión por matriz (la inversión no se usa con HDR)
- [x] Zoom de 1,5× a 4× sobre el centro de la pantalla elegida (también con el monitor en coordenadas negativas)
- [x] Mantener o alternar, con una tecla (también Shift, Ctrl, Alt o Bloq Mayús solos) o un botón del mouse (derecho, rueda, Mouse 4 y 5)
- [x] La tecla se **lee** (`GetAsyncKeyState`, sin hooks y sin consumirla) solo mientras la función está armada y en su alcance: con un juego al frente, o en cualquier programa
- [x] Vienen desarmados, con aviso de anti-cheat y de fotosensibilidad; se sueltan al salir del juego, con la pausa y con el atajo de emergencia
- [x] `vres-cli zoom test`, `vres-cli input probe` y `vres-cli probe engine-enhancers`
- [ ] Dark Boost y Zoom por perfil de juego
- [ ] A ojo: mantener el botón hace zoom al instante y soltarlo lo quita; el juego sigue recibiendo el botón; Dark Boost aclara las sombras sin lavar todo

## F8 — Monitor, Personalizar y Más

- [x] Pestaña Monitor: ficha de cada pantalla (resolución, Hz, escala, GPU, HDR, vibrance por driver)
- [x] Brillo, contraste y ganancia RGB por hardware (DDC/CI) en monitores externos; brillo del panel de la notebook por WMI. VRes guarda los valores de antes y vuelve a ellos con un botón
- [x] Gamma, calidez y RGB propios de cada pantalla (por rampa, sobre el look)
- [x] Pestaña Personalizar: temas Negro y Grafito, imagen o GIF de fondo (el GIF se queda quieto con la ventana sin foco)
- [x] Más: cerrar a la bandeja o salir, reporte de diagnóstico sin datos personales (se ve antes de copiarlo), licencias y "restablecer todo"
- [x] `vres-cli ddc get`, `vres-cli ddc test` (brillo ±1 y vuelta) y la versión de Windows en `vres-cli diag`
- [ ] A ojo: el brillo y el contraste del monitor cambian al soltar el control; el tema Grafito y el fondo se ven bien

## v0.9 — Personalizar completo

- [x] Color de acento (lima, cian, azul, violeta, rosa, rojo, naranja y amarillo), tamaño de la interfaz (90 % a 125 %) y desenfoque del fondo
- [x] Se quita la pestaña Monitor: era redundante con Pantalla (`vres-cli ddc` sigue para diagnóstico)
- [x] Enlace a la comunidad en Discord desde la app y el README

## v0.9.1 — Atajo del crosshair

- [x] Atajo para mostrar u ocultar el crosshair (si un perfil de juego lo controla, el cambio vale mientras ese juego siga al frente)
- [x] La misma combinación no se puede usar para dos atajos, y un atajo que ocupa otro programa ya no impide guardar los demás ajustes
- [x] `vres-cli lut`: un look como LUT 3D (`.cube`) para videos (sin publicar todavía)
- [ ] A ojo: el atajo muestra y oculta la mira sobre un juego en ventana sin bordes

## v0.10 — Inicio, miras, pantalla completa y potato

- [x] Pestaña Inicio con la config principal (colores, mira, resolución y atajos) y «solo en juegos»
- [x] Pantalla completa exclusiva detectada (`SHQueryUserNotificationState`): la saturación pasa a la vibrance del driver
- [x] 24 miras propias y galería en la web con sus códigos (la app no la carga)
- [x] Importar códigos de mira de VALORANT y CS2 (`CSGO-…` y `CS…`)
- [x] Gráficos potato para NVIDIA (perfil DRS del juego; administrador solo al guardar) y ROB RUN como juego reconocido
- [x] Casillas, deslizadores y barras de desplazamiento propias
- [x] Se quitan el Zoom y la pestaña Personalizar
- [ ] A ojo: el potato se ve en ROB RUN tras reabrirlo; la saturación sigue en pantalla completa exclusiva

## v0.11 — Más FPS

- [x] Pestaña FPS: preset «máximo FPS» para ROB RUN en su archivo de ajustes (juego cerrado, valores de su menú) con restauración
- [ ] A ojo: los FPS suben en ROB RUN y «Restaurar mis ajustes» devuelve todo

## v0.12 — Potato para Fortnite y FiveM

- [x] Potato (LOD Bias del driver de NVIDIA) para Fortnite (DirectX 11 o modo Rendimiento) y FiveM, con un perfil propio por juego
- [x] Las builds nuevas de FiveM se toman del proceso abierto al aplicar
- [ ] A ojo: las texturas se ven planas en Fortnite (DX11) y en FiveM tras reabrirlos

## v0.12.1 — Estirado por GPU

- [x] La resolución estirada se aplica por CCD con la señal nativa al monitor (escala la placa, no el monitor); respaldo con el cambio de modo clásico
- [x] Verificado a ojo: estira a pantalla completa sin bordes en la RTX 5060 (monitor externo) y en la Radeon 780M (panel interno)
- [ ] Crear resoluciones que el driver no ofrece (1440×1080, 1720×1080…) desde la app: NVIDIA, AMD e Intel

## F9 — Control desde el celular (descartada)

Se decidió no hacerla: VRes no abre ningún servidor ni puerto.

## F10 — Hacia la 1.0

- Resoluciones personalizadas por GPU (NVIDIA, AMD; Intel experimental)
- Asistentes de configuración por juego (siempre con copia de respaldo)
- Instalador firmado y publicación en winget; auditoría de rendimiento y accesibilidad
