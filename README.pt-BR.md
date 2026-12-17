<p align="center"><img src="assets/demo.gif" alt="Demo do ARA 1123" width="720"></p>

<p align="center"><img src="assets/logo.svg" alt="Logo do ARA 1123" width="120"></p>

# ARA 1123 — Apoio de Ansiedade

**Um kit prático de grounding para momentos de ansiedade — sentidos 5-4-3-2-1, respiração ritmada e um cartão para a sua situação, no tamanho dos minutos que você tem, só na sua máquina.**

[English](README.md) · [Português](README.pt-BR.md) · [Español](README.es.md)

![CI](https://github.com/allyxzs/ara1123/actions/workflows/ci.yml/badge.svg)

> **Leia antes.** Isto é apenas apoio prático de autocuidado. **NÃO é terapia**, **NÃO diagnostica** nada e **NÃO substitui um profissional de saúde mental**. Nenhum efeito é prometido. Se a intensidade estiver alta, ou houver crise ou qualquer risco de se machucar ou machucar outros, procure ajuda profissional, uma pessoa de confiança e o serviço de emergência local imediatamente (no Brasil, o **CVV 188** é gratuito e funciona 24h).

## O que faz

O ARA 1123 monta uma sessão curta de apoio prático a partir de três coisas que você declara: os **minutos disponíveis** (2–30), a **situação** (espera, multidão, noite, trabalho, deslocamento, em casa) e a sua **intensidade autodeclarada** (1–10, sua própria leitura — não um diagnóstico).

- **Grounding 5-4-3-2-1** — 5 coisas que você vê, 4 que toca, 3 que ouve, 2 que cheira, 1 que saboreia, com círculos interativos que você toca ao contar cada sentido
- **Respiração ritmada** — ciclos calculados para o bloco (4s inspirando / 6s expirando), um ritmo para acompanhar, sem promessa terapêutica
- **Cartão da situação** — três passos práticos e específicos da situação (achar a borda da multidão, escrever o pensamento que gira à noite, …)
- **Fechamento + checklist de progresso** — nomeie onde está, que horas são e um próximo passo pequeno; marque os itens e acompanhe o progresso
- **Duração exata** — grounding 35% + respiração 35% + cartão 15% + fechamento 15% somam sempre exatamente os minutos pedidos
- **Caminho de ajuda em intensidade alta** — a partir de intensidade 7, a própria sessão mostra o caminho para ajuda profissional, uma pessoa de confiança e o serviço de emergência local (no Brasil, CVV 188, gratuito, 24h)
- Interface trilíngue EN (padrão) / PT / ES com preferência salva, CLI + API JSON local, demo determinística offline, gráfico SVG gerado pelo próprio código

## Interface

![ARA 1123](assets/print.png)

## Gráfico gerado pelo próprio código

![gráfico](assets/grafico.svg)

## Como rodar

Sem dependências externas. Só biblioteca padrão. (Rust, zero crates externas)

```bash
./bin/ara1123 demo
./bin/ara1123 demo --lang pt
./bin/ara1123 support exemplo/sessao.json
./bin/ara1123 grafico assets/grafico.svg
./bin/ara1123 serve   # http://127.0.0.1:11230
make check
```

## Demo determinística

Dados fictícios fixos (data de referência 2026-12-17): 6 minutos, multidão, intensidade autodeclarada 8/10 — alta de propósito, para a própria demo mostrar o caminho de ajuda.

```text
ARA 1123 — Apoio de Ansiedade (demo, 2026-12-17)
6 min · situation crowd · self-declared intensity 8/10 (high) · total 6:00
- grounding 5-4-3-2-1 [2:06]: 5 see (8s each) · 4 touch (8s each) · 3 hear (8s each) · 2 smell (8s each) · 1 taste (8s each)
- paced breathing [2:06]: 12 cycles (4s in / 6s out) + 6s quiet pause
- situation card [0:54]: crowd_edge, crowd_exit, crowd_one_focus
- closing [0:54]: name where you are, the time, one small next step
checklist: check_grounding, check_breathing, check_card, check_water, check_next_step, check_support_person
INTENSIDADE ALTA — caminho de ajuda: procure um profissional de saúde mental, uma pessoa de confiança e o serviço de emergência local se houver risco de se machucar ou machucar outros. No Brasil, CVV 188 é gratuito e funciona 24h.
Limites: apoio prático de autocuidado; NÃO é terapia, NÃO diagnostica e NÃO substitui profissional de saúde mental. Nenhum efeito é prometido.
```

## Exemplo de entrada

Veja [`exemplo/sessao.json`](exemplo/sessao.json) — dados fictícios e fixos, totalmente offline:

```json
{"minutes": 6, "situation": "crowd", "intensity": 8}
```

Situações: `waiting`, `crowd`, `night`, `work`, `commute`, `home` (apelidos em português/espanhol como `multidão`, `noite`, `desplazamiento` também são aceitos).

## API local

| Método | Rota | Descrição |
|---|---|---|
| GET | `/api/health` | `{"ok":true,"agente":"ara1123","porta":11230}` |
| GET | `/api/demo` | sessão da demo determinística |
| POST | `/api/support` | monta uma sessão a partir de `{"minutes":6,"situation":"crowd","intensity":8}` |

## Testes

```bash
make test
make check   # testes + diff do gráfico byte a byte + demo + exemplo
```

Os testes cobrem a alocação de duração exata para todos os tamanhos de 2 a 30 minutos, a sequência 5-4-3-2-1, a conta dos ciclos de respiração, as faixas de intensidade e o caminho de ajuda em intensidade alta, os seis cartões de situação, entradas inválidas, a página trilíngue (as mesmas 74 chaves de dicionário em EN/PT/ES, seletor de idioma) e os três READMEs linkados.

## Privacidade

Roda só em `127.0.0.1`, offline, sem telemetria, sem CDN e sem nuvem. Nada do que você digita — inclusive como está se sentindo — sai da sua máquina. A interface é trilíngue (EN padrão, PT, ES) com a preferência salva em `localStorage`.

## Limites honestos

Apoio prático de autocuidado apenas. Isto **não é terapia**, **não diagnostica** nada e **não substitui um profissional de saúde mental**; nenhum efeito é prometido, e o número de intensidade é a sua própria leitura, não uma medida clínica. Se a intensidade estiver alta, ou houver crise ou qualquer risco de se machucar ou machucar outros, procure ajuda profissional, uma pessoa de confiança e o serviço de emergência local imediatamente — no Brasil, o **CVV 188** é gratuito, sigiloso e funciona 24h. Se os momentos difíceis voltam sempre, fale com um profissional de saúde mental.

## Licença

MIT © 2026 allyxzs. Veja [LICENSE](LICENSE).
