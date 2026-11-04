# Yartis — Estado del Proyecto

> Snapshot: 2026-10-22 · Rama: `feature/sala-pruebas` · Último commit: `bbd6564`

Asistente de voz tipo JARVIS. Pipeline: **wake word "YARTIS" → grabación → noise reduction → Whisper (GPU) → OpenCode → Tauri → React → speechSynthesis**.

---

## Qué tengo

| Capa | Archivos | Estado |
|------|----------|--------|
| `core/` — audio, wake, transcriber, server WS | 8 | ✅ Pipeline completo V1 |
| `brain/` — opencode, clasificador, confirmación, contexto, voz | 6 | ✅ Orquestación funcional |
| `servicios/` — música, esqueleto ML | 2 | 🟡 Música OK, ML sin implementar |
| `src/` — React 19 + Tailwind (12 componentes) | 17 | ✅ UI funcional |
| `src-tauri/` — Rust (sidecar, WS, cripto) | 2 | 🟡 Parcial (ver bug 3) |
| `tests/` — pytest | 8 | ✅ 13/13 pasando |
| `tools/easy-oww/` — entrenamiento wake word | ~30 | ✅ Herramienta aparte |

**Funciona end-to-end hoy:** wake word → transcripción → clasificador local (música/pausa/volumen) → OpenCode (cerebro) → respuesta por voz. CRUD de archivos por voz con confirmación. Encriptación AES-256-GCM + Argon2 para contraseñas. Múltiples perfiles de voz (voice_id).

---

## Bugs vivos (por importancia)

| Prioridad | Ticket | Bug | Dónde | Qué pasa |
|---|---|---|---|---|
| 1 🔴 | [#1](https://github.com/Polo0700/Yartis/issues/1) | Bug 10 — 1x1x1 | `brain/opencode.py:250` | Validación a medias → `endswith(None)` TypeError en todo output. Sin `return`. `int("basura")` crash sigue vivo |
| 2 🟠 | [#4](https://github.com/Polo0700/Yartis/issues/4) | Bug 5 — recarga | `core/server.py:41` | `peticion()` por mensaje → recarga Whisper (~460MB), reinicia TTS, **reescribe `opencode.jsonc`** (pelea con `ocp`, race condition) |
| 3 🟡 | [#3](https://github.com/Polo0700/Yartis/issues/3) | Bug 3 — Tauri | `src-tauri/src/lib.rs:28` | React invoca `check_config`/`show_popup`/`hide_popup` → no registrados → `invoke` falla |
| 4 🟢 | [#2](https://github.com/Polo0700/Yartis/issues/2) | Música — sample-rate | `servicios/musica.py:56` | `sample_rate=self.sr` — audio distorsionado en CPU-only |

### Bugs cerrados
- 6 fixes → `c1dc014` · indentación + return → `8f057d7` · pytest config → `df86e3f` · validador `numeros.py` + 8 tests → `bbd6564`
- Bug 9 (FRASES_VOLUMEN) — declarado resuelto · Bug 4 (placeholder) — TODO propio

---

## Sin commitear

- `brain/opencode.py` — bloque 1x1x1 del bug 10 (roto, ver arriba)
- `brain/numeros.py` — clase `operador` (validador)
- `tests/test_numeros.py` — tests de la clase
- `core/wake.py` — solo whitespace
- `.opencode/opencode.json` + `.bak` + `plugins/` — config local
- `servicios/mercado_libre.py` — esqueleto sin trackear (acordado)

---

## Qué falta (por prioridad)

### Inmediato (bugs)
1. Cerrar bug 10 (validar último campo + `return` + usar `numero`)
2. Bug 5 (singleton `peticion` + config una sola vez)
3. Bug 3 (registrar comandos Tauri o quitarlos de React)
4. Música sample-rate

### V2 — Servicios (ROADMAP en progreso)
- 🟡 Música v2.1 (multi-fuente: MusicBrainz, Last.fm, cache)
- ❌ Correo · ❌ Calendario · ❌ Telegram · ❌ Navegador
- 🟡 Mercado Libre (esqueleto)

> Las extensiones/plugins (osu!, etc.) van **después** de que el núcleo esté funcional.

### V3+ (pendiente)
- Modo JARVIS (escucha ambiental continua)
- Optimización CPU/GPU/RAM (modelos quantizados, lazy loading) — **relevante: app corre CPU-only**
- Skills generales → video → notas interactivas → release 1.0

---

## Deuda / limpieza

- `prompt.json` (1k líneas) — volcado automático de código, no es doc útil
- `practica_bugs/`, `practica_windows/`, `prueba.py`, `_archive/` — material de práctica, considerar borrar o ignorar
- `tests/main.py` — ¿es test o script suelto?
- `pyproject.toml` — `description = "Add your description here"`
- 81 warnings de pytest sin revisar

---

## Comandos útiles

```bash
uv run pytest -q          # suite completa (13 tests)
ocp dev                   # cambiar perfil OpenCode
git status --short        # qué hay sucio
```
