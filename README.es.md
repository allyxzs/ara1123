<p align="center"><img src="assets/demo.gif" alt="Demo de ARA 1123" width="720"></p>

<p align="center"><img src="assets/logo.svg" alt="Logo de ARA 1123" width="120"></p>

# ARA 1123 — Apoyo para la Ansiedad

**Un kit práctico de grounding para momentos de ansiedad: sentidos 5-4-3-2-1, respiración acompasada y una tarjeta para tu situación, del tamaño de los minutos que tienes, solo en tu máquina.**

[English](README.md) · [Português](README.pt-BR.md) · [Español](README.es.md)

![CI](https://github.com/allyxzs/ara1123/actions/workflows/ci.yml/badge.svg)

> **Lee antes.** Esto es solo apoyo práctico de autocuidado. **NO es terapia**, **NO diagnostica** nada y **NO sustituye a un profesional de salud mental**. No se promete ningún efecto. Si la intensidad es alta, o hay una crisis o cualquier riesgo de lastimarte o lastimar a otros, busca ayuda profesional, una persona de confianza y el servicio de emergencia local de inmediato (en Brasil, el **CVV 188** es gratuito y funciona las 24 h).

## Qué hace

ARA 1123 arma una sesión corta de apoyo práctico a partir de tres cosas que declaras: los **minutos disponibles** (2–30), la **situación** (espera, multitud, noche, trabajo, desplazamiento, en casa) y tu **intensidad autodeclarada** (1–10, tu propia lectura, no un diagnóstico).

- **Grounding 5-4-3-2-1** — 5 cosas que ves, 4 que tocas, 3 que oyes, 2 que hueles, 1 que saboreas, con círculos interactivos que tocas al contar cada sentido
- **Respiración acompasada** — ciclos calculados para el bloque (4 s inhalando / 6 s exhalando), un ritmo para seguir, sin promesa terapéutica
- **Tarjeta de la situación** — tres pasos prácticos y específicos de la situación (encontrar el borde de la multitud, escribir el pensamiento que gira por la noche, …)
- **Cierre + lista de progreso** — nombra dónde estás, qué hora es y un paso siguiente pequeño; marca los ítems y sigue el progreso
- **Duración exacta** — grounding 35 % + respiración 35 % + tarjeta 15 % + cierre 15 % suman siempre exactamente los minutos pedidos
- **Ruta de ayuda con intensidad alta** — desde intensidad 7, la propia sesión muestra la ruta hacia ayuda profesional, una persona de confianza y el servicio de emergencia local (en Brasil, CVV 188, gratuito, 24 h)
- Interfaz trilingüe EN (predeterminado) / PT / ES con preferencia guardada, CLI + API JSON local, demo determinista sin conexión, gráfico SVG generado por el propio código

## Interfaz

![ARA 1123](assets/print.png)

## Gráfico generado por el propio código

![gráfico](assets/grafico.svg)

## Cómo ejecutarlo

Sin dependencias externas. Solo biblioteca estándar. (Rust, cero crates externas)

```bash
./bin/ara1123 demo
./bin/ara1123 demo --lang es
./bin/ara1123 support exemplo/sessao.json
./bin/ara1123 grafico assets/grafico.svg
./bin/ara1123 serve   # http://127.0.0.1:11230
make check
```

## Demo determinista

Datos ficticios fijos (fecha de referencia 2026-12-17): 6 minutos, multitud, intensidad autodeclarada 8/10, alta a propósito para que la propia demo muestre la ruta de ayuda.

```text
ARA 1123 — Apoyo para la Ansiedad (demo, 2026-12-17)
6 min · situation crowd · self-declared intensity 8/10 (high) · total 6:00
- grounding 5-4-3-2-1 [2:06]: 5 see (8s each) · 4 touch (8s each) · 3 hear (8s each) · 2 smell (8s each) · 1 taste (8s each)
- paced breathing [2:06]: 12 cycles (4s in / 6s out) + 6s quiet pause
- situation card [0:54]: crowd_edge, crowd_exit, crowd_one_focus
- closing [0:54]: name where you are, the time, one small next step
checklist: check_grounding, check_breathing, check_card, check_water, check_next_step, check_support_person
INTENSIDAD ALTA — ruta de ayuda: busca un profesional de salud mental, una persona de confianza y el servicio de emergencia local si hay riesgo de lastimarte o lastimar a otros. En Brasil, el CVV 188 es gratuito y funciona las 24 h.
Límites: apoyo práctico de autocuidado; NO es terapia, NO diagnostica y NO sustituye a un profesional de salud mental. No se promete ningún efecto.
```

## Ejemplo de entrada

Mira [`exemplo/sessao.json`](exemplo/sessao.json): datos ficticios y fijos, totalmente sin conexión:

```json
{"minutes": 6, "situation": "crowd", "intensity": 8}
```

Situaciones: `waiting`, `crowd`, `night`, `work`, `commute`, `home` (también se aceptan alias en portugués/español como `multidão`, `noite`, `desplazamiento`).

## API local

| Método | Ruta | Descripción |
|---|---|---|
| GET | `/api/health` | `{"ok":true,"agente":"ara1123","porta":11230}` |
| GET | `/api/demo` | sesión de la demo determinista |
| POST | `/api/support` | arma una sesión desde `{"minutes":6,"situation":"crowd","intensity":8}` |

## Pruebas

```bash
make test
make check   # pruebas + diff del gráfico byte a byte + demo + ejemplo
```

Las pruebas cubren la asignación de duración exacta para todos los tamaños de 2 a 30 minutos, la secuencia 5-4-3-2-1, el cálculo de ciclos de respiración, las franjas de intensidad y la ruta de ayuda con intensidad alta, las seis tarjetas de situación, entradas no válidas, la página trilingüe (las mismas 74 claves de diccionario en EN/PT/ES, selector de idioma) y los tres README enlazados.

## Privacidad

Funciona solo en `127.0.0.1`, sin conexión, sin telemetría, sin CDN y sin nube. Nada de lo que escribes — incluido cómo te sientes — sale de tu máquina. La interfaz es trilingüe (EN predeterminado, PT, ES) con la preferencia guardada en `localStorage`.

## Límites honestos

Apoyo práctico de autocuidado solamente. Esto **no es terapia**, **no diagnostica** nada y **no sustituye a un profesional de salud mental**; no se promete ningún efecto, y el número de intensidad es tu propia lectura, no una medida clínica. Si la intensidad es alta, o hay una crisis o cualquier riesgo de lastimarte o lastimar a otros, busca ayuda profesional, una persona de confianza y el servicio de emergencia local de inmediato: en Brasil, el **CVV 188** es gratuito, confidencial y funciona las 24 h. Si los momentos difíciles vuelven siempre, habla con un profesional de salud mental.

## Licencia

MIT © 2026 allyxzs. Mira [LICENSE](LICENSE).
