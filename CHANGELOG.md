# ViceForge — histórico de versões

Base atual (4.1.8): Clancy 1.9.8 (GPL-3.0-or-later; origem em NOTICE) com as mudanças do ViceForge por cima (rebase), Pacote 1 do PengVIn v0.3.0 (GPL-3.0-or-later) e otimizações de VRAM de curto e médio prazo para GPUs de 8 GB, compilado do código-fonte com `-C target-cpu=znver3` (ramo `main` em `luizIK/ViceForge`), MVFG v2+v4+v5+v6+v7 nativo em `crates/clancy-gpu/src/mvfg.hlsl` e launcher próprio ViceForge com envio de issues/logs e auto-updater via GitHub Releases, e OptiScaler v10 + FixFel + MFG Unlocker no zip completo da release (`third_party/optiscaler/`); opcional: OptiScaler v10 + FixFel + MFG Unlocker no lugar do frame gen do ViceForge (`optiscaler-ligar.cmd`) e no VODKA (`optiscaler-vodka-ligar.cmd`). Instalar: `atualizar-para-4.0.cmd`; recompilar: `tools\compilar-clancy.cmd`; voltar: `voltar-para-3.5.3.cmd`. Versões 3.0–3.5.3 usavam base Clancy 1.9.1; 1.0–2.7, Clancy 1.7.8.

SHA-256 dos binários:

| Arquivo | Base / Patch | SHA-256 |
|---|---|---|
| bin/clancy.exe (4.1.4) | Clancy 1.9.8 + ViceForge 4.1.4 (Tier 1 + Tier 2: evicção real de buffers ReBAR + teto 50% `owned_copy`, reaper em lotes ≤ 32 MiB, slabs RT 2 MB + reuso + orçamento de compactação por frame, `CreateHeap` fora do mutex `REUSE` + `IDLE_US_TIGHT` 1,5 s, eliminação RDNA2-safe da 2ª espera `RETIRED_LISTS`, pool VRAM de 8 MiB p/ arrays TLAS, `slab_clears` pela fence de cópia, `trim_spill` completo + recuperação anti-fome do piso elástico; `znver3`) | 947ff1ac18a0eb8c0f4566cc1769adaea5ac816e27ca8d97ac9c718ffe4151b9 |
| ViceForge Launcher.exe (4.1.4) | ViceForge Launcher 4.1.4 (`VICEFORGE_VERSION` 4.1.4; `znver3`) | 708fbae20da89b71081487b7976c0732cf7c52f16da81f5b62a8d91d7e3460eb |
| bin/clancy.exe (4.1.3) | Clancy 1.9.8 + ViceForge 4.1.3 (PSO LRU 100% em thread background `pso-lru` com relógio real 180 s + gate de folga de VRAM, teto elástico de streaming `1856–2000–2400 MB`; `znver3`) | e6292a53775c44b4537ff44ea4467b726d21f8c26540bb837915e6ed2214fc38 |
| ViceForge Launcher.exe (4.1.3) | ViceForge Launcher 4.1.3 (`VICEFORGE_VERSION` 4.1.3; `znver3`) | 4b6b2fd5b4c411d46bde33467cca3ff8beb2b6ebe4fdca8083872472a00f7ff1 |
| bin/clancy.exe (4.1.2) | Clancy 1.9.8 + ViceForge 4.1.2 (VRAM médio prazo 8 GB: PSO LRU `2400`, pool de posições RT em RAM L0, slabs RT 1 MB, heaps de tiles 8 MB + prioridade `Elevated`, `CLANCY_SLAB_REUSE` ativo, piso elástico `1856–2000–2150 MB` + trava anti-recusa; `znver3`) | 5318c8e0e801f8de227f0f2af372a69f77c1e2bd097532603d02e2fd8645f922 |
| ViceForge Launcher.exe (4.1.2) | ViceForge Launcher 4.1.2 (`VICEFORGE_VERSION` 4.1.2; `znver3`) | 95c1cce07bbf03fa9e7bbe7b04ae12642ee52c32400d95560f2c8fb39c9eae4c |
| bin/clancy.exe (4.1.1) | Clancy 1.9.8 + ViceForge 4.1.1 (VRAM curto prazo 8 GB: `BUFOBJ_MAPPED`/`CARD_COPIES` 128 MB + fast-spill L0 + evicção de buffers frios, budget de streaming elástico para baixo `1600–2000–2150 MB` com histerese assimétrica; `znver3`) | 30bee5b07f33f7756760b22aa9d86085cc1c8582c0d79cd8ad1fc1bf04e6e338 |
| ViceForge Launcher.exe (4.1.1) | ViceForge Launcher 4.1.1 (`VICEFORGE_VERSION` lida automaticamente de `VERSION`; `znver3`) | 7548b7a4796a41fe976222b812a670eae9a80a0216f3b60ef33f1d27d4a67481 |
| bin/clancy.exe (4.1.0) | Clancy 1.9.8 + ViceForge 4.1.0 (PengVIn Pacote 1: FSR 4 Lite INT8, Mip LOD bias, pulo real de DoF + Heat Haze, 4 hot-jobs AVX2, atMemoryPool 4×, watchdog load-time, correções vidro/celular/HDR; `constant_heap` opt-in p/ preservar `CLANCY_FED_MAPPED`; `znver3`) | 44ac3f52659f509ecf6a70b6b6daecbf73acbabc53501cf76b154610ceb2228a |
| ViceForge Launcher.exe (4.1.0) | ViceForge Launcher 4.1.0 (opção **FSR 4 Lite (INT8)** em Versão do FSR + saves sempre na pasta `data` da instalação; `znver3`) | 0b52ac731c88938afe665ece51c78b908c4321475ee928d4222d82d5d317f424 |
| ViceForge Launcher.exe (4.0.7) | ViceForge Launcher 4.0.7 (issue preenchida + zip local e auto-updater via `luizIK/ViceForge` Releases com SHA-256) | 9f17eae87b322f4b94aeaf460e8538d7b7aaf4bbbe7a2a888fdfc7757de94ce0 |
| bin/clancy.exe (4.0.6) | Clancy 1.9.8 + ViceForge 4.0.6 (teto VRAM 2000–2150 MB sem ciclo de texturas, RT BLAS/texheap adaptativos sob pressão, sem F8/mvfgdump) | 02fd1ffe405f8a3b2aa35c3fe32fddefa45c8a39c3dff1d8fe138eed4081d2aa |
| ViceForge Launcher.exe (4.0.6) | ViceForge Launcher 4.0.6 (identidade própria, sem Discord/PIX/Ko-fi/apoiadores/auto-updater, ícone `.ico` ViceForge) | c36dc9c2e430d91aac804cbc992f144ab632153e44cd2242f060d1d54f3c441c |
| bin/clancy.exe (4.0.5) | Clancy 1.9.8 + ViceForge 4.0.5 (anti-spikes: texheap por frame/backoff, pool L0 em heaps compartilhados, compactação RT BLAS limitada) | 4d434425974ab2618f77bc88efddd4466553ddb64ca2cc1d34619d5a8c3cf03b |
| bin/clancy.exe (3.3) | Clancy 1.9.1 + MVFG v7 (tempo em perspectiva + movimento refinado; chaves nopersp/norefine/nov6) | b2a2445e2e45fce65f8917bd3a625331f1d29de6fc21c2c960bcf8fcd1f8f066 |
| bin/clancy.exe (3.2) | Clancy 1.9.1 + MVFG v6 (anti-artefatos em aceleração) | ecaa4facceca307894492898315040122fd69f63eab442aef3da6dd4b2f6e2d9 |
| ViceForge Launcher.exe (3.2) | Clancy 1.9.1 Launcher + rotação automática de logs + UI 3.2 | 9e92c0694eae90b547e8a051b621f644d2ce764daeaacfc2c8cd87239b024387 |
| bin/clancy.exe (3.1) | Clancy 1.9.1 + MVFG v5 + Sair no menu de pausa & F10 | 4f27b844d363a20b6f8b0ebfafcbe2e9dd3eef011d97a0d67f2279211ca3c1ab |
| ViceForge Launcher.exe (3.1) | Clancy 1.9.1 Launcher + UI ViceForge 3.1 | faf337ac1327947ca09d61ca02d426a3de24c5d09a660687725fea8adb17058d |
| bin/clancy.exe (3.0) | Clancy 1.9.1 + MVFG v5 nativo + tuning RX 6600 / Zen 3 | 3bf3e7ddd04a9a5868e6cb8ae8ee581abec598ebdf9347ba267c5c7dbbce1b7d |
| ViceForge Launcher.exe (3.0) | Clancy 1.9.1 Launcher + UI ViceForge 3.0 | 9a469a72cb502403b08a8f0a00ff81d53614075ec4301cee2d950ec31aab2789 |
| clancy-original.exe | nenhum (1.7.8) | b6f59d228970cac0611677f88076e62cebf273d7ce9f644fa03c171c4ab71a4d |
| clancy-mvfg-v2.exe | patches/mvfg-v2.hlsl | 88fc6c8b91f9a55496cfc7dedc363dd2fe472bdb86f9816eebfe0407ba52cb3a |
| clancy-mvfg-v3.exe | patches/mvfg-v3.hlsl | f3a65d17d8b011d7b4f396d5284196498fdd64e1a8e5241469fcce8383ab7f33 |
| clancy-mvfg-v4.exe | patches/mvfg-v4.hlsl | ade2dbbc6160e5dd90f11182a0dc2d1fc13494748e08d3db1778e952c5a94cb5 |
| clancy-mvfg-v5.exe | patches/mvfg-v5.hlsl | a3d4ff749c7a868b6ac6514e9f35ebd07fe683eeff0d1342fd7efffee6be4838 |

## 4.1.8 — 19/12/2026
**Opção de prioridade normal para a leitura de texturas e modelos** (`crates/clancy-hle/src/modules/dstorage.rs`; cache de shaders intacto):
- **Diagnóstico (sessão de 19/12 21:15, 65% de população, `CLANCY_FAST_BCPACK=1`, 6 workers, 10 texturas melhoradas por quadro)**: o pool não encheu (1600–2350 MB, poucas recusas) e a pressão quase não afinou texturas, mas dirigindo rápido o jogo pediu 150–217 mil leituras por minuto, cada uma levando 24–47 ms do pedido ao fim (7 ms com 52 mil). O jogo está limitado pelo processador (a GPU espera 2–11 ms de um quadro de ~45 ms), e os workers do DirectStorage rodam abaixo do normal: recebem o processador por último justamente quando mais precisam dele.
- **`CLANCY_DSTORAGE_PRIORITY=normal`** (nova, em `RUNTIME_ONLY`; sem ela, como antes): os workers de leitura e descompressão rodam na prioridade normal, ao lado das threads do jogo, para modelos e texturas chegarem antes ao dirigir, com algum custo no quadro.
- Teste novo em `dstorage.rs`; testes de `dstorage` e `pipeline::manifest` aprovados (os que usam arquivos e handles do Windows só rodam no Windows).

## 4.1.7 — 19/12/2026
**Mais passos na densidade de pedestres e de tráfego** (`crates/clancy-game/src/settings.rs`): além de 25%, 50%, 75% e 100%, agora também 60%, 65% e 70% — no launcher (grupo População) e no menu F10, valendo com o jogo aberto, como as outras. `CLANCY_CROWD_DENSITY` / `CLANCY_TRAFFIC_DENSITY` aceitam os mesmos valores. Teste novo em `settings.rs`; cache de shaders intacto.

## 4.1.6 — 19/12/2026
**Texturas voltam a carregar rápido mantendo o fps da 4.1.5** (cache de shaders intacto em `manifest 290cb6fb8c87a80d.12`):
- **O problema da 4.1.5**: com a folga de 320 MB, o pool ficou parado em 2000 MB mesmo com 300–700 MB livres na placa, e as recusas do jogo passaram a contar como falta de memória. A pressão de streaming afinou as texturas distantes até o nível 4 em 57% de uma sessão de 37 min (4% numa sessão da 4.1.4): texturas demorando a carregar.
- **Folga padrão 320 → 128 MB (`crates/clancy-gpu/src/pager.rs`)**: pelo log da 4.1.5, o fps se mantém a partir de ~300 MB livres abaixo do orçamento do Windows (21,8–24,6 fps) e cai abaixo disso (17,9–19,7). Com 128 MB o pool sobe enquanto a placa estiver ~370 MB abaixo do orçamento e devolve a subida perto de ~310 MB.
- **Histerese de um passo (32 MB)** entre a linha de subida e a de devolução, para o pool não subir e descer alternadamente.
- O resto da 4.1.5 continua: devolução mesmo com recusas, descida acima do orçamento do Windows e saída da fome só 256 MB abaixo dele. `CLANCY_STREAM_RISE_MARGIN_MB` continua valendo (`0` = 4.1.4, `320` = 4.1.5).

## 4.1.5 — 19/12/2026
**Folga de VRAM para o pool de streaming elástico em placas de 8 GB** (fim das quedas para 10–12 fps quando a placa encosta no orçamento do Windows; cache de shaders intacto em `manifest 290cb6fb8c87a80d.12`):
- **Diagnóstico (logs de 18–19/12, RX 6600)**: o fps acompanha a folga entre o uso da placa e o orçamento do Windows. Com 450 MB ou mais de folga o jogo roda a 22–24 fps; com 0–150 MB cai para ~17; passando do orçamento, 14–15, com o tempo de GPU por draw 2 a 5 vezes maior e a memória do PC compartilhada com a placa subindo (o Windows tirando memória da camada da placa). Nas quedas longas para 10–12 fps (19/12 19:01 e 18:35), o pool tinha subido acima da base (até 2400 MB desde a 4.1.3) enquanto a placa estava a só um passo do `target` (orçamento − ~213 MB), e um salto das estruturas de ray tracing (250 → 600–940 MB) jogou a placa acima do orçamento por minutos.
- **O pool só sobe acima da base com folga (`crates/clancy-gpu/src/pager.rs`)**: em placas cujo orçamento é de 6 a 9 GiB, o elástico só cresce acima da base (2000 MB) quando sobram mais 320 MB abaixo do `target`, e devolve essa subida assim que a folga some, mesmo com o jogo recusado (a 4.1.4 segurava a subida enquanto houvesse recusas). Nunca abaixo do que o pool usa, então não cria tempestade de recusas.
- **Acima do orçamento do Windows o pool desce mesmo com recusas**: a trava anti-fome (≥ 256 recusas/frame) continua valendo entre o `target` e o orçamento; acima do orçamento o pool acompanha o que o jogo libera, descendo rumo ao piso de 1856 MB.
- **A saída da fome só volta a subir 256 MB abaixo do orçamento** (antes: qualquer valor abaixo), para não alternar com a descida bem na linha do orçamento.
- `CLANCY_STREAM_RISE_MARGIN_MB` (nova, em `RUNTIME_ONLY`): a folga em MB (padrão 320; `0` volta exatamente ao comportamento da 4.1.4). Placas de 6 GB e de 10 GB ou mais não mudam.
- **Validação**: 2 testes novos em `pager.rs`; testes de `pager`, `cardmem` e `pipeline::manifest` aprovados (os que chamam a API do Windows só rodam no Windows).

## 4.1.4 — 19/12/2026
**Pacote Tier 1 + Tier 2 de estabilidade de frametime, fim de engasgos de liberação/RT e gerenciamento proativo de VRAM** (backup prévio `v4.1.3` / `viceforge-4.1.3` via `tools\backup-git.ps1`; cache de shaders intacto em `manifest 290cb6fb8c87a80d.12`; zero novas variáveis de ambiente):
- **Evicção real de buffers ReBAR frios + teto de 50% para `owned_copy` (`crates/clancy-gpu/src/shadow.rs`)**: corrigido o código morto em `let_go_idle()` para que `trim_cold_uploaded_mapped(false)` rode mesmo quando `LOOSE` está vazio, e limitada a fatia não evictável de `owned_copy` em `UPLOAD_MAPPED` a ~50% sob L0 spill, preservando espaço em ReBAR para buffers quentes sem alterar `CLANCY_FED_MAPPED`.
- **Reaper assíncrono em lotes ≤ 32 MiB sem travar a thread de submissão (`crates/clancy-gpu/src/host.rs`)**: callbacks síncronos de conclusão (`Landed`, `rt::Remake`, `Cleared`, `RtStructure`) permanecem na fila `RETIRED`, enquanto drops COM puros promovidos de `RETIRED_LISTS` (`PlacedTexture`, `PlacedHeap`, `RtPrebuilt`) seguem para `RETIRED_RELEASE` → `clancy-reaper` fatiados em sub-lotes ≤ 32 MiB (orçamento de 64 MiB), evitando picos de submissão em rajadas de 355–685 MB.
- **Slabs de Ray Tracing de 2 MiB + cache de reciclagem + orçamento de compactação por frame (`crates/clancy-gpu/src/rt.rs`, `launcher.ini`)**: `SLAB_SMALL` padrão elevado de `1 → 2 MiB` (`CLANCY_RT_SLAB_MB=2` no `launcher.ini`) com pool de reciclagem (até 4 slabs padrão aposentados) para cortar churn de `CreateCommittedResource`/`SetResidencyPriority`; `compact_prebuilt` passa a ter teto por **frame** e suprime o boost `(32, 8 MiB) → (96, 24 MiB)` enquanto `RETIRED_LISTS` retiver bytes pendentes de RT.
- **`CreateHeap` fora do mutex global `REUSE` + folga de unmap de tiles (`crates/clancy-gpu/src/ownedslab.rs`, `sparse.rs`)**: `ownedslab::reuse_buffer()` solta o mutex `REUSE` antes de chamar `make_reused()` (`CreateHeap`) e descarta heaps redundantes fora do lock; `IDLE_US_TIGHT` elevado de `500 ms → 1,5 s` reduzindo thrash de unmap sob pressão.
- **Eliminação segura em RDNA2 da segunda espera `RETIRED_LISTS` em slabs RT (`crates/clancy-gpu/src/rt.rs`, `host.rs`)**: carimbo `last_drop_stamp` nos slabs + propagação `CLEARED_LIST_STAMP` no dreno de `RETIRED` evita a segunda espera redundante somente quando já superou a marca d'água das listas vivas, preservando a proteção anti-page-fault RDNA2 para drops diretos (`rt::released`/`Compaction::land`).
- **Pool dedicada em VRAM (8 MiB) para arrays de instâncias TLAS (`crates/clancy-gpu/src/rt.rs`)**: arrays TLAS (`array: true`) alocados em pool VRAM dedicada `ARRAYS_POOL` (`8 MiB`, chunks de `512 KiB`, `CardTiles`), mantendo posições de triângulos BLAS em RAM `L0Tiles`.
- **Aposentadoria de `slab_clears` pela fence da fila de cópia (`crates/clancy-gpu/src/host.rs`)**: `slab_clears_send()` executado após `signal_copies()` com `copy_fence_seq` dedicado e fila `RETIRED_COPIES` drenada em `bury()` apenas quando `copy_fence.GetCompletedValue() >= clear_fence`, eliminando bolhas `gfx.Wait(copy)` sem data race na fila de cópia.
- **`trim_spill` completo + recuperação anti-fome do piso elástico (`crates/clancy-gpu/src/cardmem.rs`, `pager.rs`, `poolheap.rs`, `mips.rs`)**: `cardmem::trim_spill()` aciona `heaps::let_go_empty_card_spares()`, `shadow::trim_cold_uploaded_mapped_now()`, `poolheap::trim_spares()`, `rt::trim_slab_cache()` e `mips::trim_spill()` (sem derrubar texturas visíveis e mantendo `Elevated` em `CardTiles`/`RtPrebuilt`); `pager::elastic_next_with_starve()` recupera `+32 MiB` rumo à base diante de recusas sustentadas (>1000/frame) apenas enquanto `card < budget`.
- **Validação**: `shader-key` intacto (`manifest 290cb6fb8c87a80d.12`), **969 testes unitários de `clancy-gpu` aprovados (0 falhas)**.

## 4.1.3 — 19/12/2026
**Eliminação dos spikes de 5 em 5 segundos + fim da queda temporária de resolução de texturas** (backup prévio `v4.1.2` / `viceforge-4.1.2` via `tools\backup-git.ps1`; cache de shaders preservado em `manifest 290cb6fb8c87a80d.12`):
- **PSO LRU 100% assíncrono em thread dedicada (`crates/clancy-gpu/src/pipeline/make.rs`)**:
  - Na 4.1.2, `trim_cold_pipelines` rodava de forma síncrona na thread de submissão dentro de `host::sweep()`, segurando o lock `SHARED` enquanto consultava `manifest::expected` + `blobs::on_disk` e causando spikes periódicos de **85–119 ms a cada 5,0 s**.
  - Agora `trim_cold_pipelines` apenas inicia uma thread de baixa prioridade (`pso-lru`, `THREAD_PRIORITY_BELOW_NORMAL`), retornando em ~1 ns na thread de submissão. A varredura roda a cada 10 s, faz snapshot rápido de atômicos sob `SHARED`, solta o lock antes de consultar `manifest`/`blobs`, usa relógio real (`used_ms`: **180 s** ocioso normal / **90 s** acima do budget — sem acelerar em menus a 60 FPS), sobe o cap padrão para `3000` e só atua quando a VRAM está a `< 384 MiB` do `target` (ou acima de `4500` PSOs), evitando churn quando há 400–700 MB de VRAM sobrando.
- **Teto elástico de streaming ampliado para `2400 MB` (`crates/clancy-gpu/src/pager.rs`)**:
  - Com a economia de VRAM da 4.1.2 mantendo a RX 6600 com **320–733 MB abaixo do budget** (`5,96–6,37 / 6,70 GB`, RT em `182–222 MB`), o teto antigo de `2150 MB` (`SEPARATE_RISE = 150 MiB`) passou a segurar o streaming artificialmente e disparar `pressure level 4` mesmo com centenas de MB livres.
  - `SEPARATE_RISE` elevado de `150 → 400 MiB` (`elastic 1856-2000-2400`): o pool só expande acima de `2000 MB` quando existe folga real de VRAM abaixo do `target` e recua automaticamente se a VRAM apertar.
- **Validação**: `shader-key` intacto (`manifest 290cb6fb8c87a80d.12`), **964 testes unitários de `clancy-gpu` aprovados (0 falhas)**.

## 4.1.2 — 19/12/2026
**Pacote de médio prazo de VRAM para GPUs de 8 GB + correção da fome de texturas sob captura externa** (backup prévio `v4.1.1` / `viceforge-4.1.1` criado via `tools\backup-git.ps1`; cache de shaders 100% preservado em `manifest 290cb6fb8c87a80d.12`):
- **Evicção LRU de PSOs gráficos frios (`crates/clancy-gpu/src/pipeline/{make.rs,make/hydrate.rs}`, `pipeline.rs`, `draw.rs`, `host.rs`)**:
  - `Pending.made` migrado de `OnceLock` permanente para `MadeSlot` (`RwLock<Made>`) com `Arc<HostPipeline>`.
  - Nova varredura `trim_cold_pipelines` a cada 5 s (`CLANCY_PSO_LRU_CAP`, padrão `2400` em GPUs ≤ 8 GB; `0` desativa): libera até 64 PSOs gráficos frios por ciclo (sem uso há ≥ 1800 frames, ou ≥ 900 frames acima do budget até 1800) **somente quando o blob compilado já está em disco** e nunca descartando compute/lasting (sombras, culling, skin-bake). Os PSOs descartados são aposentados via `host::retire` após listas em voo e recarregam do blob em cache caso precisem voltar — atacando os **1.788 MB** de `no pool` (`8.297` PSOs mantidos em 98 min).
- **Pool de posições de triângulos do Ray Tracing em RAM L0 (`crates/clancy-gpu/src/sparse.rs`, `heaps.rs`)**:
  - Novo `heaps::Kind::L0Tiles` (`D3D12_HEAP_TYPE_CUSTOM`, `NOT_AVAILABLE`, `L0`) para `Class::Positions` (`Copies._pool`, usado apenas pelos 6 shaders de reflexo `RaytraceVBuffer_*` em hit confirmado), controlado por `CLANCY_RT_POSITIONS_L0` (ativo por padrão em GPUs dedicadas ≤ 8 GB, com fallback automático para `CardTiles` se o driver recusar; `0` volta para VRAM) — libera **~150–250+ MB** direto do pool `ray tracing` sem perda visual.
- **Slabs de Ray Tracing menores + desmapeamento rápido sob pressão (`crates/clancy-gpu/src/rt.rs`, `sparse.rs`, `launcher.ini`)**:
  - `SLAB_SMALL` reduzido de `2 → 1 MiB` (`CLANCY_RT_SLAB_MB=1` no `launcher.ini`), reduzindo fragmentação interna dos BLAS pré-construídos.
  - `sparse::send` reduz o tempo ocioso de unmap de tiles de `2,0 s → 0,5 s` quando a VRAM está acima do `target`.
- **Menos folga perdida em heaps + reuso de slabs de cópias + correção de prioridade WDDM (`crates/clancy-gpu/src/heaps.rs`, `ownedslab.rs`)**:
  - `Kind::CardTiles` (TLAS, BLAS dinâmicos e geometria streamada) corrigido de `Priority::Low` para **`Priority::Elevated`**, evitando que o WDDM despeje TLAS/malhas antes de texturas frias.
  - `SMALL_HEAPS_TILES` reduzido de `16 → 8 MiB` e `CLANCY_SMALL_HEAPS` ativado por padrão em GPUs ≤ 8 GB (libera heaps reservas após 1 sweep acima do budget), atacando os `224–566 MB` de `free in heaps`.
  - `CLANCY_SLAB_REUSE` ativado por padrão em GPUs ≤ 8 GB (limpa na fila de cópia e reutiliza espaços livres nos slabs de 16 MiB de `owned_copy`), atacando os `493–593 MB` de `title memory copies`.
- **Correção do piso elástico + trava anti-fome de texturas (`crates/clancy-gpu/src/pager.rs`)**:
  - Piso elástico inferior elevado de `1600 → 1856 MiB` (`elastic 1856-2000-2150`), protegendo ~900+ MB de texturas ao lado de ~900–940 MB de geometria mesmo quando o AMD Instant Replay reduz o budget DXGI.
  - Nova trava anti-recusa (`ELASTIC_STARVE_REFUSALS = 256` recusas/frame) impede qualquer redução adicional quando o streaming já está sob pressão, e a margem de recuperação foi suavizada de `192 → 128 MiB`.
- **Cache intacto & validação**: `CLANCY_PSO_LRU_CAP` e `CLANCY_RT_POSITIONS_L0` registradas em `RUNTIME_ONLY` (`168 → 170`), `shader-key` preservado (`manifest 290cb6fb8c87a80d.12`), **964 testes unitários de `clancy-gpu` aprovados (0 falhas)**.

## 4.1.1 — 19/12/2026
**Otimizações de curto prazo de VRAM para GPUs de 8 GB** (mantendo 100% intacto o cache `manifest 290cb6fb8c87a80d.12` e o `CLANCY_FED_MAPPED` zero-copy; backup prévio `v4.1.0` / `viceforge-4.1.0` verificado via `tools\backup-git.ps1`):
- **Redução do teto de cópias em VRAM + fast-spill L0 + evicção de buffers frios (`crates/clancy-gpu/src/shadow.rs`)**:
  - Teto padrão em GPUs ≤ 8 GB reduzido de `384 → 128 MiB` em `CLANCY_BUFOBJ_MAPPED_MB` e de `256 → 128 MiB` em `CLANCY_CARD_COPIES_MB` (liberando ~256 MiB imediatos de VRAM; overflow vai sem staging para RAM L0 via `CLANCY_BUFOBJ_L0_SPILL`).
  - Quando a VRAM já está no/acima do `target` do WDDM, novos buffer objects (`Shadow::uploaded_copy`) vão direto para RAM L0 sem ocupar mais VRAM.
  - Varredura de evicção de buffers ReBAR frios (`trim_cold_uploaded_mapped`, controlada por `CLANCY_BUFOBJ_EVICT=0` para desativar; máx. 1×/s sob pressão de VRAM): libera cópias ReBAR sem uso há ≥ 15 s (≥ 5 s acima do budget) que não estão em nenhuma lista nem descriptor slot, e reporta a contagem/MB despejados na linha de `CLANCY_BUFOBJ_MAPPED`.
- **Budget de streaming elástico para baixo com histerese assimétrica (`crates/clancy-gpu/src/pager.rs`, `cardmem.rs`)**:
  - Novo piso elástico inferior `ELASTIC_FLOOR` (`1600 MiB` para base `2000 MiB` em GPUs de 8 GB; `CLANCY_STREAM_ELASTIC_FLOOR_MB=0` desativa): quando a VRAM passa do `target`, o budget acompanha qualquer memória que o jogo libera (ratchet em passos de 32 MiB, **nunca abaixo do uso atual** para não gerar tempestade de recusas e **sem reduzir os budgets de categoria** para evitar "texturas massinha"), impedindo saltos de +400 MB de volta ao estouro WDDM.
  - Recuperação assimétrica de volta até `2000 MiB`: exige folga real de **≥ 192 MiB abaixo do `target` por ~3 s (90 frames)**, subindo suavemente +32 MiB a cada 15 frames para eliminar oscilações.
  - `session watch` agora exibe a faixa completa (`elastic 1600-2000-2150`).
- **Versão automática no Launcher (`apps/clancy-launcher/{build.rs,src/paths.rs}`)**: `VICEFORGE_VERSION` agora é lida em tempo de compilação do arquivo `VERSION` (em vez de ficar fixa em `"4.0.9"`), exibindo corretamente `v4.1.1` no cabeçalho e no auto-updater.
- **Cache intacto & validação**: `CLANCY_BUFOBJ_EVICT` e `CLANCY_STREAM_ELASTIC_FLOOR_MB` registradas em `RUNTIME_ONLY` (`166 → 168`), `shader-key` preservado (`manifest 290cb6fb8c87a80d.12`), **961 testes unitários de `clancy-gpu` aprovados (0 falhas)**.

## 4.1.0 — 18/12/2026
**PengVIn v0.3.0 — Pacote 1 (Quick Wins de GPU, CPU, nitidez, estabilidade longa e polimento visual)** portado para Windows D3D12 preservando 100% o cache de shaders (`manifest 290cb6fb8c87a80d.12`; backup prévio `v4.0.7` / `viceforge-4.0.7` criado via `tools\backup-git.ps1`):
- **Seletor de modelo FSR 4 Lite INT8 (`crates/clancy-gpu/src/fsr4_models.rs`, `ffx.rs`, `fsr.rs`, `apps/clancy-launcher`)**:
  - Localiza via RTTI MSVC x64 os 4 provedores embutidos na `amd_fidelityfx_upscaler_dx12.dll` (`FP8`, `INT8`, `INT8 RDNA 2`, `Lite INT8`) e permite selecionar o modelo via `CLANCY_FSR4_MODEL=auto|fp8|int8|int8_rdna2|lite`.
  - Adicionada a opção **FSR 4 Lite (INT8)** diretamente em **Gráficos > Versão do FSR** no ViceForge Launcher (muito mais leve na RX 6600 DP4a que o FSR 4 INT8 completo e bem mais limpo que o FSR 3.1).
- **Mip LOD Bias negativo automático para upscaling (`crates/clancy-gpu/src/sampler.rs`, `dlss.rs`)**:
  - Soma `log2(render / output)` automaticamente aos samplers anisotrópicos com mipmap linear quando o upscaler (FSR / DLSS / DittoSR) renderiza abaixo de 100%, melhorando a nitidez das texturas sem custo de FPS (`CLANCY_UPSCALE_LOD_BIAS=0` desativa).
- **Pulo real do passo de Depth of Field + toggle de Heat Haze (`crates/clancy-hle/src/screenfx.rs`, `settings.rs`, `locales/*.json`)**:
  - Stub ao vivo em `+0x574_5131` escreve `0` no modo DoF quando **Profundidade de campo** está desligada no menu F10 (pulando todo o pipeline de shaders de DoF em vez de apenas fechar a abertura para `f/1000`; `CLANCY_DOF_SKIP=0` volta ao comportamento anterior).
  - Novo toggle **Distorção de calor (Heat Haze)** no menu F10 (nos 11 idiomas) com detour do predicado em `+0xAA_1290` (`CLANCY_HEAT_HAZE=0` força desligado).
- **4 hot-jobs nativos em AVX2 + FMA + POPCNT (`apps/clancy/src/native_jobs.rs`)**:
  - Substitui `index_lookup` (`+0x4_7DC0`), `sphere_select` (`+0x54C_03E0`), `recycle_buckets` (`+0x55A_E100`) e `release_dependencies` (`+0x4E5_3AD0`) com detecção em runtime de instruções SIMD (`CLANCY_NATIVE_JOBS=0` desativa).
  - *Nota técnica*: o `lighting.rs` do PengVIn já é superado pela reordenação dinâmica completa de fases (`apps/clancy/src/phase_order.rs`, ligada por padrão no mesmo anel `0x9C3_BA30`), portanto não foi duplicado para evitar conflito.
- **Estabilidade em sessões longas e correções visuais (`crates/clancy-loader/src/{at_pool,constant_heap,watchdog,glass_scene,phone_exposure,hdr_calibration}.rs`)**:
  - `atMemoryPool` expandido em 4× (`20.000 → 80.000` entradas, `+0xCC_83EC`), evitando crashes em `+0x4F3FC13` após minutos em áreas movimentadas (`CLANCY_AT_POOL_GROW=0` desativa).
  - Overflow sob demanda para o heap de constantes de shaders (`+0xF9F00` / `+0x1E8645F`) mantido **desligado por padrão** no D3D12 (opt-in via `CLANCY_CONSTANT_HEAP_OVERFLOW=1|<MiB>`), pois estender a reserva com páginas não mapeadas desativa o `heapfeed` zero-copy (`CLANCY_FED_MAPPED`) e causa readbacks pesados na GPU.
  - `CLANCY_TITLE_WATCHDOG=0` agora aplica patch limpo em tempo de carga nos 4 pontos (loops de 30 s, heartbeat de 300 s e trap `+0x23cf683`, sem thread de polling; créditos `pengvin-linux-nvidia` Kowalski & Sqaarf).
  - Correção do vidro preto submerso (`+0x20_5046`, `#2158`), suavização da auto-exposição ao abrir/fechar o celular (`+0x3C2_3680`/`+0x3C3_5F40`) e correção da corrida de inicialização da calibração HDR (`+0xCAB420`/`+0x2246720`/`+0x1E777E0`).
- **Cache intacto & validação**: todas as 10 novas variáveis registradas em `RUNTIME_ONLY` (`pipeline/manifest.rs`), `shader-key` preservado (`manifest 290cb6fb8c87a80d.12`), **2.046 testes unitários aprovados (0 falhas)** e créditos GPL-3.0-or-later registrados em `NOTICE`.

## 4.0.9 — 18/12/2026
Saves sempre na pasta `data` da própria instalação; trazer saves de outra pasta só pelo **Importar...**, que copia.
- **Removida a opção "Pasta dos saves"** (Ferramentas, `data_dir` no `launcher.ini`): com ela apontando para a pasta de outro port/versão, o jogo abria os saves de lá e convertia no próprio lugar os saves do formato antigo (um arquivo por blob + `.display`) para o formato com versões (`Nome~hash\vN\…`, `migrate()` em `crates/clancy-hle/src/modules/xgamesave.rs`), apagando os originais. O outro port não achava mais os saves dele. Agora o jogo usa sempre `data` ao lado do `bin`, e outra pasta só é lida.
- **Quem tinha uma pasta escolhida**: ao abrir a 4.0.9, o launcher limpa o `data_dir` e, se aquela pasta tem saves do jogo, pergunta uma vez se quer importá-los. O Importar faz backup dos saves desta instalação em `backups\saves-<data>` antes e não muda nada na outra pasta. Dá para fazer depois pelo **Importar...** em Ferramentas.
- **Backups guardados de vez**: na mesma hora, os backups de saves que já existem (`backups\saves-<data>`) viram `backups\antes-4.0.9-saves-<data>`, que a limpeza dos 5 mais novos não apaga. O mais antigo pode ser a única cópia dos saves do outro port como eram antes da conversão.
- **Para recuperar saves já convertidos pela 4.0.7/4.0.8**: o backup feito antes do primeiro início com a pasta trocada ainda tem os saves no formato antigo; com o jogo fechado, copie o `saves` e o `storage` de lá de volta para a pasta do outro port.

## 4.0.8 — 18/12/2026
OptiScaler no pacote completo da release, sem pesar nas atualizações. Os binários da release são compilados sem `-C target-cpu` (x86-64 portável), para rodar em qualquer CPU.
- **OptiScaler v10 + FixFel + MFG Unlocker no repositório (`third_party/optiscaler/`)**: o pacote "Optiscaler v10 — FixFel & MFGUnlocker" v2 do xnake1, já na forma do `bin\` do jogo (`d3d12.dll`, pasta `OptiScaler\` com os plugins), com o `OptiScaler.ini` do ViceForge para AMD (FSR 3.1, FG 3x, Anti-Lag 2, menu na tecla Delete), um `OptiScaler-NVIDIA.ini` (DLSS, `XeFGFlipQueue=off`, `FTInput=auto`) e as licenças de tudo em `bin\Licenses`. O `.gitignore` libera binários só nessa pasta. Fora do pacote do xnake1 ficam os arquivos de Vulkan, os `.bat` e o `dlssg_to_fsr3_amd_is_better.dll` (não usado com `FGInput=upscaler` / `FGOutput=xefg`). Detalhes, origem e SHA-256 em `third_party/optiscaler/README.md`.
- **Dois zips na release (`tools/package.ps1 -Zip`)**: `ViceForge-<versão>-completo.zip` para a primeira instalação, com o OptiScaler, e `ViceForge-<versão>.zip` para a atualização, sem ele. O auto-updater continua baixando o `ViceForge-<versão>.zip` (mesmo nome de antes, então os launchers 4.0.7 já instalados seguem atualizando), e as atualizações não baixam o OptiScaler (~240 MB) de novo nem sobrescrevem o `OptiScaler.ini` do jogador. Novo `-OptiScaler` põe o OptiScaler na pasta `-Out`, mantendo um `OptiScaler*.ini` que já esteja lá.
- **Zips com `/` nos caminhos**: os dois são montados entrada por entrada (`System.IO.Compression`), com `/` como o formato zip pede; o `Compress-Archive` do Windows PowerShell 5.1 gravava `bin\clancy.exe`, que o 7-Zip e outros programas extraem como um arquivo só com a barra no nome.
- `README.md`, `README.pt-BR.md` e o `LEIA-ME.txt` do pacote explicam qual zip baixar e como usar o OptiScaler (tecla Delete, Frame Generation do launcher desligado, troca para NVIDIA).

## 4.0.7 — 18/12/2026
Integração oficial do **ViceForge Launcher** com o repositório GitHub **`https://github.com/luizIK/ViceForge`**:
- **Envio de logs e issues para o GitHub mantendo o `.zip` local (`services.rs`, `ui/page_tools.rs`, `ui/mod.rs`)**:
  - Em **Suporte > Logs e arquivos**, o card agora traz dois botões lado a lado: **Gerar zip** (somente local, sem usuário do Windows) e **Abrir issue** (gera o `.zip`, mostra no Explorer e abre uma issue preenchida em `luizIK/ViceForge/issues/new` com versão do ViceForge, GPU/VRAM, RAM e stack de upscaler/Frame Gen).
  - O card **Último crash** também oferece **Relatar no GitHub** e **Gerar zip**, e o aviso de crash ao abrir volta a abrir o relato já preenchido no repositório do ViceForge.
- **Atualizador automático via Releases do GitHub (`update.rs`, `paths.rs`, `main.rs`, `ui/`)**:
  - Verifica e baixa releases oficiais (`ViceForge-<versão>.zip` + `.sha256`) em `luizIK/ViceForge/releases`, confere o SHA-256 antes de substituir qualquer arquivo, preserva `data`, `cache`, `logs`, `backups`, `launcher.ini` e DLLs de terceiros, e reabre o `ViceForge Launcher.exe` automaticamente.
  - Banner de atualização disponível no **Início**, indicador visual na aba **Suporte**, botão **Procurar agora / Atualizar**, link **Ver notas da versão**, chaves **Procurar atualizações ao abrir** (`update_check = on` por padrão) e **Versões de teste** (`-test.N`), link **ViceForge no GitHub**, e CLI `--update`.
  - Tratamento limpo quando ainda não há release publicada no repositório (sem exibir erro `404`).
- **Empacotamento de release (`tools/package.ps1 -Zip`)**: adicionado o parâmetro `-Zip` para gerar `ViceForge-<versão>.zip` e `ViceForge-<versão>.zip.sha256` prontos para publicar em GitHub Releases.
- **Validação**: `cargo test -p clancy-launcher` (`106 passed, 0 failed`), zero avisos de compilação, `--dry-run` `EXIT=0` e `--update` testado contra `luizIK/ViceForge`.

## 4.0.6 — 18/12/2026
Base: log da sessão longa de 78 min no 4.0.5 (`logs\play.log`, 927 intervalos). Nos primeiros 29 min o 4.0.5 cortou o jitter quadro-a-quadro `d95` em **-41%** (`10,1 → 6,0 ms`), `Prep` em **-16%** e `texheap no_room` em **-91%/min**; a partir do minuto 30 (`12:22:45`), o crescimento de `noPool` (+238 MB / 8.314 pipelines), o aperto de `-150 MB` no orçamento DXGI do Windows (`6.966 → 6.816 MB`), o pico de ray tracing (`912 MB` sob teto fixo de 32 BLAS) e `streamed textures` (`1.263–1.421 MB`) causaram 65 intervalos acima do orçamento e 5 avisos de despejo de VRAM pelo WDDM (`GpuWait` 21 ms, queda de `22,8 → 17,0 fps`). Backup prévio criado via `tools\backup-git.ps1` (`v4.0.5` / `viceforge-4.0.5`).
- **Folga extra de 250–300 MB de VRAM sem ciclo de texturas (`crates/clancy-gpu/src/pager.rs`)**:
  - `AUTO_SEPARATE_MB` reduzido de `2250 → 2000 MB` e `SEPARATE_RISE` de `200 → 150 MB` (teto elástico GPU cai de `2450 → 2150 MB`), liberando folga para absorver o crescimento de `noPool` e oscilações do orçamento DXGI em sessões de mais de 1 hora.
  - `default_category_extra(true, _)` elevado de `1000 → 1250 MB` (`2000 + 1250 = 3250 MB`), preservando exatamente o teto da maior categoria de streaming em `840,9 MB` para impedir qualquer retorno do ciclo de texturas.
- **Compactação de RT BLAS adaptativa por pressão (`crates/clancy-gpu/src/rt.rs`, `hostmem.rs`)**:
  - Adicionado `hostmem::pool_bytes(Pool, Place)` (leitura atômica sem lock). Em regime calmo, mantém o limite suave de `32 BLAS / 8 MB` por TLAS do 4.0.5; quando `Pool::RayTracing >= 384 MB` ou a VRAM excede o alvo, acelera automaticamente para `96 BLAS / 24 MB` para drenar picos de geometria RT antes de pressionar o orçamento DXGI.
- **Compactação de texheap com modo de emergência (`crates/clancy-gpu/src/mips.rs`)**:
  - `CompactPacer` passa a operar em 3 níveis (`Calm`, `OverTarget`, `Emergency` quando `used + 96 MB >= budget`): em `Emergency`, compacta a cada quadro (`20 texturas / 16 MB`, cooldown reduzido de `8..=45` quadros) para devolver blocos ao Windows antes do despejo WDDM, preservando o ritmo suave do 4.0.5 no restante do tempo.
- **Remoção completa da captura no F8**:
  - Removido `crates/clancy-gpu/src/mvfgdump.rs` (gatilho `GetAsyncKeyState(0x77)`), suas referências em `crates/clancy-gpu/src/lib.rs` e `dlssfg.rs`, e `CLANCY_MVFG_DUMP` de `launcher.ini`.
- **Identidade própria no ViceForge Launcher 4.0.6 (`apps/clancy-launcher/`)**:
  - Removidas todas as menções visíveis ao Clancy na interface e nos 11 arquivos de idioma (`texts/*.txt`), botão/link do Discord, doações (LivePix, código PIX e Ko-fi), lista de apoiadores (`donors.rs`), atualizador automático e links/relatos no GitHub do `ka1qux/clancy-larp` (o aviso de crash passa a oferecer apenas a geração do zip local de logs).
  - Atualizados badge/cabeçalho/hero para **ViceForge 4.0.6** e o ícone `.ico`/`.res` do executável para o emblema próprio do ViceForge (`NOTICE` e licença GPL-3.0 mantidos intactos no repositório).
- **Validação**: `cargo test -p clancy-gpu --lib` (`954 passed, 0 failed`), `cargo test -p clancy-launcher` (`102 passed, 0 failed`), zero avisos de compilação Rust, `shader-key` preservado (`manifest 290cb6fb8c87a80d.12`) e `ViceForge Launcher.exe --dry-run` `EXIT=0` sem `CLANCY_MVFG_DUMP`.

## 4.0.5 — 18/12/2026
Base: log da sessão de 52 min no 4.0.4 (`06:37–07:36`, 620 intervalos): zero estouro de VRAM (`over budget = 0`, `moved memory = 0`, mediana de 22,3 fps), mas 28% dos intervalos tiveram picos `>= 80 ms` e 8% `>= 100 ms` (piores rajadas de 188–256,7 ms com espera de GPU até 20,5 ms e preparo até 15,5 ms).
- **Compactação de heaps de texturas ritmada por quadro (`crates/clancy-gpu/src/mips.rs`, `texheap.rs`)**:
  - Com `CLANCY_TEXHEAP_MB=16`, o piso `3 × bloco` havia caído de 96 MB para 48 MB, disparando compactação quase sem pausa perto do alvo (`38.714` texturas / `4.269 MB` movidos e `23.541` `no_room`), e `compact()` rodava a cada 4 envios (6–10× no mesmo quadro) movendo até 48 texturas / 32 MB por passada sob o lock global `MIPS`.
  - Mantido o piso mínimo de 96 MB (`COMPACT_SLACK_MIN_BYTES`), `mips::submission()` passou a travar `MIPS` no máximo 1× por quadro (fast-path atômico nos demais envios), e `CompactPacer` limita a compactação a no máximo 1 passada a cada 2 quadros acima do alvo (ou 4 abaixo), com teto suave de 12 texturas / 8 MB por passada e backoff exponencial (15 → 30 → 60 → 120 quadros) quando `no_room` impede progresso.
- **Pool de heaps L0 para buffer objects excedentes (`crates/clancy-gpu/src/host.rs`, `shadow.rs`)**:
  - Após encher os 384 MB de `CLANCY_BUFOBJ_MAPPED_MB`, `104.892` buffer objects (~34/s, picos >100/s) chamavam `Host::shared_buffer` (`CreateCommittedResource` + `SetResidencyPriority` + destruição no kernel WDDM para cada buffer).
  - Novo `Host::shared_buffer_pooled` corta esses buffers de heaps `Kind::Shared` já existentes em RAM L0 write-back (`crates/clancy-gpu/src/heaps.rs`, zerados pela CPU para preservar a semântica exata), reutilizando slots sem alocações no kernel e mantendo fallback committed acima de 8 MB.
- **Compactação de BLAS de ray tracing suavizada e sem lock durante alocação (`crates/clancy-gpu/src/rt.rs`, `pipeline/manifest.rs`)**:
  - As piores rajadas de spikes coincidiam com `+1.100` a `+1.821` BLAS compactados (`+450–566 MB`) em 15 s (teto de 128 BLAS sem limite de bytes por construção de TLAS, emitindo até 128 `CopyRaytracingAccelerationStructure` + 2 barreiras UAV seguidas na GPU já a 98–100%).
  - Limite por TLAS reduzido para 32 BLAS em placa de <= 8 GB (`CLANCY_RT_COMPACT_MOST` configurável e listado em `RUNTIME_ONLY` para preservar o cache de shaders) com teto de 8 MB por construção (sempre permitindo ao menos 1 BLAS grande), registro em lote com 1 único lock em `MAP` e liberação do lock `SLABS` durante a criação de novos slabs de 2 MB.
- **Validação**: `956 passed, 0 failed` em `cargo test -p clancy-gpu --lib`, `shader-key` preservado (`manifest 290cb6fb8c87a80d.12`), backup git anterior criado em `v4.0.4` / `viceforge-4.0.4`.

## 4.0.4 — 18/12/2026
Base: o log da sessão das 05:42 às 06:15 (4.0.3). O jogo ficou instável, com quedas e 15–18 fps na maior parte do tempo (contra 21–25 no 4.0.2).
- **O que deu errado no 4.0.3**: o `stream_budget = 2600` nem chegou a valer, porque o launcher regravou o `launcher.ini` com `default`. O espaço de streaming ficou em 3000 MB e não tinha como descer. Com a margem de 512 MB, a placa ficou acima do alvo em 95% do tempo (no 4.0.2 eram 29%). Acima do alvo, a camada fica o tempo todo soltando texturas guardadas e mudando texturas de heap: o preparo de cada quadro foi de ~5 para ~11 ms e a espera pela GPU de ~5 para ~13 ms. No minuto 8, as texturas transmitidas pularam para 1080 MB, a placa passou do limite do Windows e o Windows tirou memória dela, como no 4.0.2.
- **A causa de fundo**: no Clancy 1.9.8, o orçamento de 3000 MB conta junto os pedaços que ficam só na RAM do PC (CPU) e os que ficam na placa (GPU). Quanto disso fica na placa muda com o que o jogo está carregando, então a placa encosta no limite. O 3.5.3 contava os pedaços da CPU à parte (`CLANCY_STREAM_CPU_SEPARATE`) e dava à GPU um orçamento só dela, de 2250 MB: ficou em ~6,0 de 6,4 GB por 2h30.
- **`crates/clancy-gpu/src/pager.rs`**: os pedaços da CPU contados à parte voltam, trazidos do 3.5.3 para o código do 1.9.8. Ficam ligados por padrão em placa dedicada de 7 a 10 GB (`CLANCY_STREAM_CPU_SEPARATE=0` desliga). Os pedaços da CPU usam a RAM até 6144 MB (`CLANCY_STREAM_CPU_CAP_MB`). O orçamento passa a ser só da GPU, 2250 MB, e só pode subir até 2450 (`CLANCY_STREAM_ELASTIC_MOST_MB`), não mais até 3977. As categorias do jogo ficam como no 3.5.3 (a maior em 840,9 MB).
- **`cardmem.rs`**: a margem de 512 MB do 4.0.3 fica desligada por padrão (`CLANCY_CARD_MARGIN_MB` continua existindo).
- **Mantido do 4.0.3**: ray tracing e cópias da memória do jogo com prioridade acima das texturas.
- O instalador volta a pôr `stream_budget = default` e avisa para só abrir o launcher depois de terminar.

## 4.0.3 — 18/12/2026
Base: o log da sessão das 04:49 às 05:29 (4.0.2). O ciclo de texturas não apareceu, mas aos 36 minutos o jogo caiu de ~22 para ~10 fps e ficou assim até fechar.
- **Por quê**: a placa trabalhou o tempo todo encostada no limite que o Windows dá ao jogo (6816 MB dos 8 GB), muitas vezes acima dele. Às 05:25 houve um pico: estruturas de ray tracing de 400 para 873 MB e texturas transmitidas a ~1000 MB. A placa ficou 325 MB acima do limite, e o Windows mudou parte da memória da camada para a RAM do PC. Daí em diante a espera pela GPU passou de 5–8 ms para ~50 ms por quadro. O próprio Clancy registra isso no log ("the system has likely moved memory of the layer's off the card... starting the title again undoes it"). A mesma queda aconteceu no 4.0 do dia 17 (9 fps no minuto 19). No 3.5.3 (sessão de 2 h 30 no dia 16) a placa ficou em ~6,0 de 6,4 GB e isso nunca aconteceu.
- **Margem maior na placa de 8 GB** (`crates/clancy-gpu/src/cardmem.rs`): quando o limite do Windows fica entre 6 e 9 GB, o alvo da camada fica pelo menos 512 MB abaixo dele (6304 de 6816 MB), em vez dos 213 MB do Clancy 1.9.8. Essa folga é o espaço para os picos. `CLANCY_CARD_MARGIN_MB` muda o valor (0: como o Clancy 1.9.8).
- **Piso do pool em 2600 MB** (`launcher.ini`, `stream_budget = 2600`, posto pelo instalador): o pool continua subindo até 3977 MB quando sobra memória e agora volta até 2600, e não só até 3000, quando a placa enche. É mais ou menos o que o 3.5.3 usava somando a parte na placa (2000–2450) e a parte na RAM (~1000).
- **Categorias do jogo** (`pager.rs`): numa placa de 7 a 10 GB elas ficam calculadas como para um pool de pelo menos 3800 MB (o maior em 983 MB, como no 4.0.2), mesmo com o pool em 2600. Assim o ciclo de texturas não volta.
- **Prioridade na memória da placa**: as estruturas de ray tracing (`rt.rs`) e as cópias da memória do jogo que a GPU lê em todo quadro (`ownedslab.rs`) passam a ter prioridade acima das texturas transmitidas. Se o Windows ainda precisar tirar algo da placa, tira primeiro as texturas, que custam menos ficando na RAM.
- Testes novos para a margem e as categorias, conferidos aqui junto com a checagem de tipos.

## 4.0.2 — 18/12/2026
Base: o vídeo das 04:27 e o log da sessão: no 4.0.1, as janelas dos andares de cima de um prédio ficavam borradas e voltavam a ficar nítidas a cada 1–2 s com a câmera parada. A pressão de streaming do 4.0.1 não mudou nada (estava parada no nível 4 o tempo todo do vídeo e, com as texturas em "2 níveis abaixo", ela não tira mais nada: o máximo dela também é 2 níveis).
- **Por quê**: quando o Clancy abaixa o espaço de streaming do jogo de 3977 para 3000 MB, ele também abaixa, na mesma proporção, os limites por categoria que o próprio jogo usa (o maior, provavelmente o das texturas, de 1029 para 776 MB). As texturas transmitidas na placa ficavam em 793–869 MB, acima desse limite, e o jogo tirava e carregava de novo as mesmas texturas sem parar. No ViceForge 3.5.3 (Clancy 1.9.1) esse limite era calculado como para um espaço 1000 MB maior que o orçamento, e ficava em 983 MB; as texturas na placa (761–771 MB) cabiam com folga e não havia o ciclo. O próprio Clancy registra o sintoma no código ("going coarse and sharp again") como coisa de orçamento pequeno em placa de 8 GB.
- **`crates/clancy-gpu/src/pager.rs`**: em placa dedicada de 7 a 10 GB, os limites por categoria do jogo são calculados como para um espaço 800 MB acima do orçamento (3000 → 3800: o maior volta a 983 MB, o valor do 3.5.3). O orçamento do espaço em si continua 3000 MB, então a VRAM usada não muda. `CLANCY_STREAM_CATEGORY_EXTRA_MB` no `extra` muda os 800 (0: como o Clancy 1.9.8). O log diz uma vez "category budgets lowered as for a pool of 3800 MB".
- **`CLANCY_STREAM_PRESSURE_STEADY`** (do 4.0.1) passa a vir desligada (1 liga): com as texturas em 2 níveis abaixo ela não fazia diferença, e a causa do ciclo era outra.
- **`CLANCY_SPILL_GUARD=1`** no `extra` (o instalador põe): a guarda do Clancy 1.9.8 que, quando a placa passa do orçamento do Windows, solta na hora os heaps vazios da camada (nada em uso), em vez de esperar 5 segundos. Na sessão do vídeo havia 220–320 MB livres nos heaps da camada enquanto a placa passava do limite; a guarda solta só os que estiverem inteiros vazios.
- Teste novo para a conta (3000 + 800 → o maior em 983 MB), conferido aqui junto com a checagem de tipos. `atualizar-para-4.0.cmd` agora também atualiza quando o código-fonte já está no ramo `viceforge-4.0` (avanço rápido).

## 4.0.1 — 17/12/2026
Base: o teste do 4.0 das 18:10–18:22 (OptiScaler, XeFG): "as texturas de coisas ficavam borradas do nada e voltavam, num ciclo, e toda vez que mudava a qualidade o jogo dava uma travadinha".
- **Por quê** (log da sessão): a pressão de streaming do Clancy 1.9.8 mudou de nível 18 vezes em 12 minutos, indo de 0 a 4 e voltando. A placa ficou no alvo de VRAM o tempo todo (6,4–6,8 GB de um limite de ~6,7 GB): o 1.9.8 guarda ~350–450 MB a mais de geometria na placa que a 1.9.1 (1000–1160 MB contra 650–830), e o XeFG do OptiScaler ocupa mais. Com o pool no orçamento, o jogo pede de novo as texturas recusadas sem parar (milhões por minuto), e no 1.9.8 essas recusas sobem a pressão até o topo em meio segundo: as texturas a alguma distância afinam. Depois de uns segundos de calma ela desce, as texturas voltam, as recusas voltam, e a pressão sobe de novo. Cada troca recarrega texturas, daí a travadinha. O Clancy 1.9.8 sozinho fez o mesmo na sessão de hoje (8 trocas em uns 2 minutos).
- **`crates/clancy-gpu/src/cardmem.rs`**: pressão "estável" (`CLANCY_STREAM_PRESSURE_STEADY`, ligada por padrão em placa com menos de 10 GB). As recusas no orçamento do pool ficam com o próprio jogo, como antes do 1.9.8, e a pressão passa a seguir só a memória da placa: sobe até o nível 2 (texturas distantes e médias afinadas, as próximas inteiras) quando a placa passa do alvo, e fica ali enquanto ela estiver acima; vai até o 4 só se a placa passar do orçamento de verdade (onde o Windows começaria a jogar memória para a RAM). `CLANCY_STREAM_PRESSURE_STEADY=0` no `extra` volta ao comportamento do 1.9.8; `CLANCY_STREAM_PRESSURE=0` desliga a pressão de vez.
- Teste novo (`a_steady_pressure_follows_the_card_alone`), conferido aqui; a chave entra na lista das que não mudam o cache.
- `fonte/viceforge-4.0.bundle` atualizado (o ramo `viceforge-4.0` ganha o commit do 4.0.1); o `atualizar-para-4.0.cmd` é o mesmo.

## 4.0 — 17/12/2026
Base: o Clancy 1.9.8 (326 commits depois da 1.9.1) no lugar da 1.9.1, a pedido, depois da sessão de hoje no Clancy 1.9.8 (`Downloads\Clancy\logs\play.log`). Backup antes: `tools\backup-git.cmd` (tag `v3.5.3` nesta pasta, `viceforge-3.5.3` no código-fonte).
- **Comparação pelos logs** (quadros reais por segundo, mediana):
  - Clancy 1.9.8, XeSS 2×, FSR **4** (4.1.2), 1664×936: **23,9** (10% piores 20,0; 10% melhores 27,0), 6025 draws por quadro, preparo na CPU 7,7 ms, placa 98% ocupada, VRAM 6,6–6,75 GB de 6,85 GB. Só uns 3 minutos de jogo, então é uma amostra curta.
  - ViceForge 3.5.3, XeSS 2×, FSR 3.1 (16/12 de manhã, 2,5 h): **23,7**, 5028 draws, preparo 4,1 ms, placa 91%.
  - Mesmo fps real, mas o 1.9.8 chegou lá com o FSR 4 (mais pesado) e 20% mais draws: o trabalho na placa ficou mais leve por quadro. O preparo na CPU do ViceForge continua menor (os ajustes do `extra`, como `CLANCY_SUBRENDER_WORKERS=8`, seguem valendo no 4.0).
- **O que vem do 1.9.8** (código do ka1qux e dos forks creditados no NOTICE):
  - `bin\shader-replace` da 1.9.8: os shaders do jogo que o Clancy troca por versões corrigidas (88 usados na sessão de hoje; a origem é o larp, creditado no NOTICE), em versão nova (quase todos os `.dxil` mudaram de tamanho desde a 1.9.1). Eles vêm no pacote do Clancy, não no código, então o `atualizar-para-4.0.cmd` copia os do `Downloads\Clancy\bin` (os da 1.9.1 ficam em `backups\3.5.3`).
  - Caminhos rápidos do host ligados por padrão: `OPT_FENCE_WAIT`, `LIST_REUSE`, `RECORD_PRIORITY`, `COPY_BATCH`, `RELEASE_HELD`, `VIEW_MIRROR`, `FED_MAPPED`, `FAST_HEAP_TABLES`, `COPY_SLAB`, `INDIRECT_PARTS` e, em AMD, `RETIRE_HOLD_HEAPS`.
  - Orçamento de texturas **elástico** + **pressão de streaming**: começa no automático da placa (3000 MB numa de 8 GB), sobe de 32 em 32 MB quando o jogo é recusado e a placa tem folga (até 3977 MB, o do próprio jogo) e, quando a placa passa do alvo de VRAM, afina primeiro as texturas distantes.
  - Cópias da placa (`ownedslab`) que reaproveitam faixas liberadas, com folga de 16 MB em AMD abaixo de 10 GB (a mesma do ViceForge).
  - FSR 4 nesta placa (a sessão de hoje rodou o 4.1.2 com `fsr_version = newest`; o `launcher.ini` do ViceForge continua no 3.1, que pesa menos), DirectStorage com libdeflate, e as correções das versões 1.9.2–1.9.8.
- **O que sai do ViceForge**: o orçamento adaptativo próprio (`CLANCY_STREAM_ADAPT_MIN_MB`/`MAX_MB`, `CLANCY_STREAM_BUDGET_MB`, `CLANCY_STREAM_CPU_SEPARATE`/`CPU_CAP_MB`): o 1.9.8 faz o mesmo trabalho com o elástico e a pressão, e os dois mexeriam no mesmo valor. O instalador tira essas chaves do `extra` (continuam na lista de chaves que não mudam o cache, para não invalidar nada) e põe `stream_budget = default`. **Atenção**: no 4.0 o orçamento conta também a parte da CPU do streaming (~1 GB), então um valor fixo como 2800 daria menos textura do que dava na 3.5.3. Os heaps de 4 MB do `ownedslab` do ViceForge também saem (fica o do 1.9.8).
- **O que fica do ViceForge** (rebase de 37 arquivos, +2696/−417 sobre o 1.9.8): MVFG v7 + captura (F8), heaps de 16 MB em placa pequena (`max_piece`), `CLANCY_BIND_SPARE_MB`, `CLANCY_RT_SLAB_MB` e as lajes compactadas de RT, `CLANCY_CARD_COPIES_MB`, `CLANCY_BUFOBJ_MAPPED_MB`/`L0_SPILL`, `CLANCY_TEXHEAP_MB` 16 MB, `CLANCY_OUTPUT_FPS`, faixas de descritor em 1, a barra de pausa e o Sair (F10), o mouse, o launcher ViceForge (agora “4.0 · base 1.9.8”, MVFG v7).
- **Conferido aqui**: `clancy-gpu` (com os testes), `clancy-hle` e o launcher passam na checagem de tipos como Windows; a compilação de verdade é no PC.
- **Novos scripts**: `atualizar-para-4.0.cmd` (`tools\atualizar-4.0.ps1`: confere, guarda o 3.5.3 em `backups\3.5.3`, traz o código do `fonte\viceforge-4.0.bundle` para o ramo `viceforge-4.0`, compila, troca o `shader-replace`, `VERSION` 1.9.8 e o `launcher.ini`) e `voltar-para-3.5.3.cmd` (`tools\voltar-3.5.3.ps1`). `tools\compilar-clancy.cmd` agora compila e instala também o `ViceForge Launcher.exe` (o anterior fica como `ViceForge Launcher-anterior.exe`).
- `tools\optiscaler.ps1`: não mexe mais no orçamento de texturas (fica com o 1.9.8). `tools\backup-git.ps1`: o commit do código-fonte vai para o ramo em que ele está. `NOTICE`: o do 1.9.8.
- O cache de shaders continua o do Clancy (`cache_dir`): o 4.0 traduz os shaders igual ao Clancy 1.9.8, então aproveita o que o 1.9.8 já compilou.

## 3.5.3 — 17/12/2026
Base: o mesmo frame gen do OptiScaler (3.5) no VODKA 0.7.7 (`%LOCALAPPDATA%\VODKA`), a pedido.
- **`optiscaler-vodka-ligar.cmd` / `optiscaler-vodka-desligar.cmd` + `tools/optiscaler-vodka.ps1`**: usam a cópia do pacote em `optiscaler\pacote`. Ligar põe `OptiScaler.dll` como `d3d12.dll` ao lado do `vodka.exe` (o `vodka.exe` importa `d3d12.dll` direto, então o da pasta dele vem primeiro), a pasta `OptiScaler` (com `plugins\MFGUnlocker.asi` e `Licenses`) e o `OptiScaler.ini` do ViceForge (menu no Delete, FSR 3.1, 3×, Anti-Lag 2) se ainda não houver um; e desliga o frame gen do VODKA no `settings.ini` dele (`%APPDATA%\app.skuza.vodka\data\7952987A`), com cópia de segurança em `optiscaler\vodka-settings-antes-do-optiscaler.ini` e o valor anterior guardado. Desligar apaga só o `d3d12.dll` (conferindo que é o OptiScaler) e volta o frame gen do VODKA.
- **Sem o FixFel**: o VODKA já tira a trava de ~330°/s no giro da câmera sozinho (mesmo endereço, `0x87_52D4`; `LARP_TURN_LIMIT=1` desliga), então o `FixFel.asi` não vai para a pasta dele.
- O `mfg\MFGUnlocker.dll` do próprio VODKA só é carregado no caminho de DLSS da NVIDIA (`LARP_MFG_UNLOCKER`); na RX 6600 o que carrega é o plugin do OptiScaler.

## 3.5.2 — 16/12/2026
Base: a sessão das 20:02–21:29 com o 3.5.1 (OptiScaler 4×): quadros reais 19,2 por segundo (13,6 antes), mas texturas embaçadas ou demorando a carregar.
- **Por quê**: o limite de VRAM do Windows continuou baixo (5,64 GB; 6,43 GB de manhã), então o Clancy desceu o orçamento de texturas ao mínimo de 1450 MB logo no primeiro minuto e ficou nele a sessão toda, recusando milhões de carregamentos por minuto (as texturas de streaming caíram de 777 para 448 MB). Mesmo assim o jogo ficou 50–290 MB acima do limite: o que falta é a VRAM ocupada pelos outros programas.
- **`tools/optiscaler.ps1` e `launcher.ini`**: com o OptiScaler ligado, o orçamento de texturas volta a começar e ir até o normal (`CLANCY_STREAM_BUDGET_MB=2250`, `ADAPT_MAX=2450`); só o piso fica mais baixo (`ADAPT_MIN` 2000→1450). Com a placa livre as texturas voltam inteiras; com outros programas ocupando a placa o Clancy desce as texturas, não o fps.

## 3.5.1 — 16/12/2026
Base: as três sessões com o OptiScaler (19:05–19:54) contra a de XeSS 2× do Clancy de manhã (11:45–14:15), pelos logs do Clancy e do MFG Unlocker.
- **O que derrubou o fps** (quadros reais: 23,7 no XeSS 2× → 12,8–14,5 no OptiScaler 3×/4×):
  - **VRAM**: o jogo ficou o tempo todo 500–1100 MB acima do limite que o Windows dá ao processo (usando ~6,2–6,5 GB de 5,47 GB; de manhã, 6,4 GB de 6,43 GB). O limite caiu ~950 MB (outros programas usando a placa), e o caminho do OptiScaler + XeFG ocupa ~600 MB a mais que o XeSS 2× do Clancy (fora o que o Clancy conta como dele: ~1,7 GB contra ~1,1 GB). Acima do limite o Windows joga memória para a RAM: 90 avisos de "acima do orçamento" nas duas sessões (nenhum de manhã) e de 3 a 10× mais travadas >100 ms por minuto.
  - **Quadros gerados**: cada quadro a mais que o modelo da Intel gera custa tempo de placa na RX 6600 (sem núcleos de IA); 3× gera 2 por quadro real, 4× gera 3, contra 1 no 2×. Placa a 100% contra 91% de manhã.
  - Na primeira sessão o OptiScaler trocou o FSR do jogo pelo XeSS (o `Dx12Upscaler=auto` dele escolhe XeSS em placas AMD sem FSR 4), mais pesado; na segunda já estava em `ffx` (FSR 3.1).
- **`tools/optiscaler.ps1`**: ligar agora também baixa o orçamento de texturas do Clancy (`CLANCY_STREAM_BUDGET_MB` 2250→1850, `ADAPT_MIN` 2000→1450, `ADAPT_MAX` 2450→2050), guardando os valores em `optiscaler/stream-anterior.txt`; desligar devolve. Já aplicado no `launcher.ini` atual.
- **`optiscaler/OptiScaler.ini`** (modelo): `Dx12Upscaler=ffx` (FSR 3.1) e 3× (`InterpolationCount=2`).

## 3.5 — 16/12/2026
Base: o pacote [Optiscaler_v10_FixFel-and-MFGUnlocker](https://github.com/xnake1/Optiscaler-FixFel-and-MFGUnlocker) (v10, feito para o Larp 1.4), inteiro, como opção ao frame gen do ViceForge. Backup antes: `tools/backup-git.cmd` (tag `v3.4` nesta pasta, ramo `viceforge` + tag `viceforge-3.4` no código-fonte).
- **O que o pacote traz**: OptiScaler v10 (GPL-3.0) com frame gen próprio (`FGInput=upscaler`, `FGOutput=xefg`: o XeFG da Intel com o modelo do MFG Unlocker, `XeFGModel=port`, até 6×); MFG Unlocker 1.7.3 (MIT, dashdogy) como plugin; `FixFel.asi` (FelipeAerre), que troca 6 bytes do jogo (build 1.0.2.1, +0x8752D4) para tirar a trava de ~330°/s no giro da câmera, contra o fantasma nas viradas rápidas.
- **`optiscaler-ligar.cmd` / `optiscaler-desligar.cmd` + `tools/optiscaler.ps1`**: ligar copia o pacote de `Downloads\Optiscaler_v10_FixFel-and-MFGUnlocker_v2` para `optiscaler\pacote` (uma vez) e faz o que o setup do pacote faz com as escolhas `5 > 1 > 2`: `OptiScaler.dll` como `bin\d3d12.dll`, a pasta `bin\OptiScaler` (DLLs do FSR/XeSS, `plugins\FixFel.asi`, `plugins\MFGUnlocker.asi`), `bin\Licenses`, e `bin\OptiScaler.ini` (só se ainda não houver um, para não perder o que foi salvo no menu do OptiScaler). Também desliga o frame gen do ViceForge no `launcher.ini` (o LEIA-ME do pacote manda deixar o da camada desligado e o upscaler ligado), guardando o valor que estava; desligar apaga só `bin\d3d12.dll` (conferindo que é o OptiScaler) e volta o frame gen. Os dois recusam com o jogo ou o launcher abertos.
- **`optiscaler/OptiScaler.ini`**: o do pacote com o que o setup e o LEIA-ME dele mandam: `Dxgi=false` (sem spoofing de NVIDIA, escolha 2), `[FrameGen] Enabled=true`, `[XeFG] InterpolationCount=1` (2×; o LEIA-ME recomenda até 3×) `LowLatencyOutput=3` (FSR Anti-Lag 2) e o menu na tecla Delete (`[Menu] ShortcutKey=0x2E`; o padrão é Insert). O resto (`FTInput=2`, `XeFGFlipQueue=on`, plugins `.asi` ligados) como veio.
- O Clancy 1.9.1 reconhece o OptiScaler ao lado do `clancy.exe` pelo recurso de versão (também como `d3d12.dll`) e, com `FGInput=upscaler`, só avisa no log para manter o frame gen dele desligado.
- `.gitignore`: o pacote, `bin/OptiScaler/` e `bin/Licenses/` ficam fora (cópias do download); `optiscaler/OptiScaler.ini` e os scripts entram.

## 3.4 — 16/12/2026
Base: o teste da 3.3 à noite (as regras de sombra apagam a faixa branca atrás do carro; sem elas, o neon embaixo do carro rasga) e o limite do modelo em Python, que não reproduz o brilho rasgado do jogo. Para ajustar as regras com dados reais em vez de às cegas:
- **Captura do MVFG (`crates/clancy-gpu/src/mvfgdump.rs`, novo)**: com `CLANCY_MVFG_DUMP=<pasta>` no `extra`, F8 no jogo (ou um arquivo chamado `agora` na pasta) grava os próximos 24 quadros do jogo (`CLANCY_MVFG_DUMP_FRAMES`, de 3 a 240) em `<pasta>/burst-NNN/`. Para cada quadro: a imagem que o MVFG move (`-b.png`, sem a interface), a imagem mostrada (`-hud.png`), a profundidade (`-depth.zz`) e os vetores de movimento (`-mv.zz`) em 960×544 (linhas de texels, compactadas com zlib), os quadros que o MVFG gerou entre ele e o anterior (`-gen1.png`, `-gen2.png`) e o que o MVFG recebeu (`.json`: tamanhos, formatos, escala dos vetores, planos, profundidade invertida, chaves). As cópias são lidas e gravadas por uma thread própria depois que a placa termina; o jogo fica lento por alguns segundos durante a captura. Sem a variável, nada muda.
  - Uso: quadros seguidos N−1, N, N+1 permitem gerar o meio a partir de N−1 e N+1 e comparar com o N real, regra por regra; os `-gen` conferem que a cópia do MVFG em Python dá o mesmo resultado que a placa.
  - Ganchos: `dlssfg.rs` (depois do MVFG e da interface, grava o quadro; depois do envio da lista, passa a cópia com o valor da cerca), `mvfg.rs` (`switches()` visível para o `.json`), `lib.rs` (`mod mvfgdump`).
- **`mvfg-captura.cmd` + `tools/mvfg-captura.ps1`**: liga ou desliga a captura no `extra` do `launcher.ini` (pasta `captura-mvfg` dentro do ViceForge).
- **`launcher.ini`**: MVFG de volta ao modo v7 completo (sem `CLANCY_MVFG_OFF=noshade`) e captura ligada.

## 3.3 — 15/12/2026
Base: o vídeo de aceleração de 15/12 (MVFG 3×, 1080p) e um modelo do MVFG em Python com uma pista sintética, câmera seguindo o carro, renderizada também nos instantes intermediários para comparar com a verdade.
- **MVFG v7 (`crates/clancy-gpu/src/mvfg.hlsl`, cópia em `patches/mvfg-v7.hlsl`)** — o lugar de cada ponto no quadro gerado:
  - **Tempo em perspectiva (`PASS 1`, `2/3`, `5`, `6`)**: o MVFG punha cada ponto numa fração reta do caminho na tela entre A e B (`1 − t`). Um ponto vindo na direção da câmera percorre mais tela no fim do intervalo, então o asfalto perto da câmera ficava no lugar errado e as faixas saíam deslocadas. Agora a fração usa a profundidade do ponto em A e em B (`w = k(1−t) / (k(1−t)+t)`, `k = Z_A/Z_B`, guardado em `dil.w` e nos níveis da pirâmide como `1 + k`; `k` só vale entre 0,6 e 1,8 e com movimento acima de 2 texels, senão a fração reta).
  - **Movimento refinado (`PASS 6`)**: cada lugar usava o movimento do único texel de B que venceu ali. Agora o resolve segue o movimento de B, interpolado, de volta desse lugar (até 3 passos), parando se mudar de superfície (salto de movimento ou de profundidade).
  - **Modelo**: atrás do carro, +3,5 a +4,7 dB de PSNR contra o método anterior (fração reta, movimento do texel vencedor), com o carro andando 0,6 e 1,25 m por quadro; quase tudo vem do tempo em perspectiva (o refino soma de 0 a 0,6 dB). As regras de sombra e legenda ficaram fora do modelo. A faixa da borda de baixo, onde B já saiu da tela, segue com a fração reta.
  - **Chaves para comparar sem recompilar** (no `extra`: `CLANCY_MVFG_OFF=<nomes separados por vírgula>`): `nopersp` (fração reta, como antes), `norefine` (sem o refino), `nov6` (regras de sombra e legenda da v5 no lugar das da v6, mantendo as correções de borda da v6).
- **`mvfg-modo.cmd`**: menu de dois cliques que escreve a chave `CLANCY_MVFG_OFF` no `extra` do `launcher.ini` (v7 completo, regras da v5, sem perspectiva, sem refino, como a v6) e mostra o modo atual.
- **`tools/compilar-clancy.cmd`**: confere as 8 etapas do MVFG com o `D3DCompile` (teste do `mvfg.rs`), compila o `clancy.exe` com `-C target-cpu=znver3`, guarda o anterior em `bin/clancy-anterior.exe` (e o da 3.2 em `bin/clancy-3.2.exe`) e mostra o SHA-256 do novo.

## 3.2 — 15/12/2026
Base: análise quadro a quadro em 1080p nativo do vídeo de aceleração (`MVFG 3×`) e dos logs de `newLayer\logs`.
- **MVFG v6 (`crates/clancy-gpu/src/mvfg.hlsl`, cópia em `patches/mvfg-v6.hlsl`)** — correção dos 4 artefatos críticos atrás do carro ao acelerar:
  - **Eliminação da linha preta horizontal de 2 px atrás do carro (`PASS 6`)**: a borda do splat `2×2` logo além da margem inferior do quadro B tinha `!hole && !inB`, pulando o filtro de colisão com o carro e colando a cor do para-choque preto em linha reta em `y = 1080 − (1−t)·|mv|`. Unificado com `off_edge_B = offB || !inB`.
  - **Eliminação da "caixa retangular" congelada/borrada ao redor e atrás do carro (`PASS 6` `F_NOSHADE` + regra de legenda)**: no cone de desoclusão traseiro (`wA <= 0.05`, onde `qA` acerta o carro e `qB` tem o asfalto limpo), o shader agora preserva o asfalto/faixas/pinturas reais de `cB` e transfere apenas sombras genuinamente estacionárias (multiplicativo em todos os canais + referência local de 5 amostras em `±32 px` para não apagar faixas de pedestre nem escudos coloridos de rodovia) ou brilhos de lanterna à noite. Também adiciona guarda de 4 px na regra de legenda para não furar faixas brancas atrás do carro sem tocar em legendas.
  - **Eliminação das manchas pretas salpicadas da sombra projetada (`PASS 6`)**: quando ambos os quadros são válidos (`visA && visB`) mas um cai na sombra do carro, o shader seleciona a amostra deformada (`cA` ou `cB`) coerente com a iluminação do ponto em vez de borrar; na faixa inferior (`!inB`), a tolerância de variação de textura escala com a discrepância de sombra e usa o quadro B nítido (`b0`) em vez de dupla exposição `a0/b0`.
  - **Eliminação do recorte de para-choque/escapamento abaixo da linha e borda "mordida" (`PASS 1`, `PASS 2/3`, `PASS 6`)**: na borda inferior (`off_edge_B`), a oclusão pelo carro agora inclui suavização na margem de 1–2 texels e preenche com `b0` nítido (sem fantasma de faixa/faixa de pedestre do quadro A); em `PASS 2/3`, a profundidade da pista rápida é interpolada para o tempo `t` impedindo a pista de vencer o para-choque em 20 FPS; em `PASS 1`, o revert de dilatação v2 passa a cobrir também o asfalto encostado nos pneus/para-choque (`od < bd`).
- **Rotação automática de logs de sessão no Launcher (`apps/clancy-launcher/src/play.rs`)**: antes de truncar `logs/play.log` e `logs/play-out.log` em uma nova partida, o launcher arquiva automaticamente a sessão anterior em `logs/history/play-AAAAMMDD-HHMMSS.log` (mantendo as últimas 10 sessões), evitando que uma abertura rápida apague logs de gameplays longas.
- **Launcher atualizado para 3.2** (labels `MVFG 2×/3×/4× (v6)` e badge `3.2`).

## 3.1 — 15/12/2026
- **Opção "Sair para a área de trabalho" no Menu de Pausa** (`overlay/pausebar.rs` + `pausequit.rs` + `mousehook.rs`):
  - Detecta a abertura do menu de pausa do jogo (`pause_menu`, ocultando automaticamente durante gameplay, mapa mundi, carregamento e F10) e exibe uma barra nativa no rodapé da coluna esquerda com ícone de energia e atalho adaptativo (`End` no teclado / `LB+RB` no controle / clique do mouse quando o cursor estiver livre).
  - Confirmação em 2 passos (`Confirmar saída?`, cancelamento com `Esc`/`Ctrl`/`B` ou timeout automático de 6 s) encerrando o jogo de forma limpa via suspensão Xbox (`lifecycle::end_title`) para proteger os saves.
- **Opção "Sair para a área de trabalho" também no menu F10** (`settings/look.rs` + `extra.rs`), logo abaixo de *Reiniciar jogo*, com confirmação em 2 passos e traduções nos 11 idiomas em `locales/*.json`.
- **Seletor Intel XeSS no Launcher**: oculta XeSS 3×/4× em placas fora da linha Intel Arc (onde a DLL assinada da Intel `libxess_fg.dll` trava internamente em 2×), mantendo `Intel XeSS 2×` e `MVFG 2×/3×/4× (v5)` para 3× e 4× nativos na RX 6600.

## 3.0 — 15/12/2026
Base: reconstrução completa do ViceForge sobre o **Clancy 1.9.1** (`0d66ded8`), analisando o `play.log` da sessão 1.9.1 (queda de 24,4 FPS → 10,3 FPS por estouro de +1.136 MB na VRAM, 16,9M recusas/min no pager, `BUFOBJ_MAPPED` travando em 100 MB com 26.640 fallbacks e pico de 678 MB em RayTracing).
- **MVFG v2 + v4 + v5 nativo no código-fonte (`mvfg.hlsl` + `dlssfg.rs`)**:
  - v2 (`PASS 1`): checagem de consistência de cor (`frameA`/`frameB`) que remove a silhueta/rastro atrás de carros e objetos em movimento.
  - v4 (`PASS 6`): exceção estreita em superfícies planas (`st <= 24.0`, `visA && visB`) preservando luzes e sombras paradas à noite sem perder a rede de segurança diurna.
  - v5 (`PASS 7`) + caminho `hudless` conectado no `Of::Mvfg` (`dlssfg.rs`): aplica camadas cinzas/coloridas translúcidas do HUD (multiplicação escura / screen clara / aditiva) sobre o quadro gerado, eliminando as faixas claras congeladas perto da borda inferior com o carro rápido.
  - Pacing uniforme padrão (`fsr_generating()`) estendido ao MVFG.
- **Correções de VRAM e fluidez para RX 6600 8 GB + Ryzen 5 5600 (Zen 3)**:
  - **Pager separado CPU/GPU** (`CLANCY_STREAM_CPU_SEPARATE=1`, `CLANCY_STREAM_CPU_CAP_MB=6144`, `CLANCY_STREAM_BUDGET_MB=2250`, adaptativo `2000–2450 MB`): preserva o pool de 32 GB RAM separado da VRAM e mantém a proteção `SMALL_CATEGORY` (64 MiB) do 1.9.1.
  - **ReBAR `BUFOBJ_MAPPED` sem trava prematura + spill para L0** (`CLANCY_BUFOBJ_MAPPED_MB=384`, `CLANCY_BUFOBJ_L0_SPILL=1`, `CLANCY_CARD_COPIES_MB=256`): elimina o gargalo de 100 MB do 1.9.1 (26.640 fallbacks → `Copies` de 762 MB e `prep` de 9–14 ms).
  - **Ray Tracing compactado em slabs separados** (`rt.rs`, `CLANCY_RT_SLAB_MB=2`, 128 compactações/quadro): impede BLAS compactadas permanentes de segurar slabs temporários de 4 MiB na VRAM (atacando o pico de 678 MB de RT).
  - **Heaps compactos & scratch enxuto**: `CLANCY_HEAP_MB=16`, `CLANCY_TEXHEAP_MB=16` (com pools dimensionados 4/8/16 MiB do 1.9.1), `ownedslab` de 4 MiB / 16 MiB em GPUs ≤ 8 GB e `CLANCY_BIND_SPARE_MB=32` (~96 MB a menos de `Bind` ocioso).
  - **CPU / Contenção**: `CLANCY_DESCRIPTOR_STRIPES=1` padrão, `RwLock` + bounds atômicos em `TARGETS_AT`/`ADDRESSED` (`resource.rs`), cache thread-local de layouts (`tablefill.rs`) e compilação nativa `-C target-cpu=znver3`.
  - **Limitador de FPS de saída do Frame Gen (`CLANCY_OUTPUT_FPS`)**: divide pela taxa ativa de geração apenas durante geração ativa (nunca desacelera menus ou telas de carregamento), compatível com MVFG 2×–6×, XeSS 2×–4×, FSR e DLSS.
- **ViceForge 3.0 Launcher (`ViceForge Launcher.exe`)**:
  - Construído sobre o launcher 1.9.1 com tema **Midnight Cyan / Electric Coral**, novo emblema geométrico **V**, barra de navegação horizontal no topo, painel inicial com 3 cartões de telemetria ao vivo (GPU/Driver/ReBAR, Sistema/Tela, Pipeline ativo) e barra inferior com chips do preset ativo + botão `JOGAR` coral.
  - Controle dedicado **Limite de FPS do Frame Gen (saída)** em Gráficos (`output_fps`), seletor **Intel XeSS 2× / 3× / 4×**, MVFG marcado como `(v5)` e `update_check = off` por padrão.
- **Compatibilidade total de cache 1.9.1**: chave de shader idêntica (`manifest 290cb6fb8c87a80d.3`), `shader-replace` atualizado (249 arquivos / 88 shaders) e `cache_dir` apontando para o cache quente de `cache de shaders existente` (3,96 GB já compilados).

## 2.7 — 13/12/2026
Base: a sessão de 13/12 em 1440p (2.6, 23 min no mundo, 19,4 fps) comparada, pela carga de cada cena, com as
sessões anteriores, a do Clancy 1.8.1 e a do VODKA.
- Saída de volta a 1920x1080 e FSR Performance (interno 960x544, antes 1280x720): na mesma carga de cena, a
  resolução interna maior custava ~4 fps e a saída 1440p mais ~2.
- `CLANCY_SUBRENDER_WORKERS=8`: o jogo grava os desenhos de cada quadro em 8 threads em vez de 5 (este build
  mantinha 5 em CPU de 6 núcleos), como fazem o Clancy 1.8.1 e o VODKA. Isso desliga o async compute do jogo.
- Orçamento de texturas de volta a 2250 MB (2000–2400); em 1440p, com 1850 MB, o log contou ~320 mil
  carregamentos de textura recusados num minuto (na 2.5, ~81 mil).
- `saida-1440p.cmd` passa a usar FSR Ultra Performance (interno 853x480); `saida-1080p.cmd`, FSR Performance.
- MVFG continua v5 e 4x.

## 2.6 — 13/12/2026
Base: a sessão de 13/12 da 2.5 (51 min no mundo) e o vídeo das linhas claras no canto de baixo.
- MVFG v5 (v4 + regra da interface): onde a imagem com interface e a sem interface diferem como uma camada
  cinza transparente (painel, contorno fino, borda de texto branco), a camada é aplicada sobre o quadro
  gerado como estava sobre a imagem (escura multiplica, clara clareia). Antes a imagem real era colada ali,
  e com o carro rápido a borda de um painel quase invisível virava uma faixa de pista congelada: as linhas
  claras perto da borda de baixo. Interface sólida ou colorida continua colada como antes.
- `saida-1440p.cmd` e `saida-1080p.cmd`: a tela é 2560x1440 e a saída 1080p da 2.0 é esticada por ela.
  1440p usa FSR Performance (o jogo segue desenhando em 1280x720) e custa mais no FSR e no MVFG.
  O padrão continua 1080p.
- `tools\salvar-versao.cmd`: commit e tag da versão do topo deste arquivo.
- Comentário do settings.ini corrigido (tela 2560x1440; FSR Quality e MVFG 4x desde a 2.4).

## 2.5 — 13/12/2026
Base: a sessão de 13/12 com `CLANCY_CARD_TIMES` (FSR Quality, MVFG 4x, 22 min no mundo).
- O alocador de memória volta a ser o do Windows (`CLANCY_ALLOCATOR=mimalloc` e o purge delay saem). O
  autor do Clancy mediu os mesmos tempos de quadro e 0,7–1,0 GB a menos de memória comprometida.
- Orçamento de streaming de texturas 2400 → 2250 MB (adaptativo 2000–2400, antes 2150–2800): com Quality a
  VRAM ficou perto do limite (de 50 MB abaixo a 100 MB acima) em ~14% dos quadros, e ali os quadros acima
  de 100 ms foram ~10x mais frequentes. Contrapartida: texturas distantes podem baixar de detalhe um pouco antes.
- Diagnósticos desligados: sem `CLANCY_CARD_TIMES`; `metrics = off`.

## 2.4 — 13/12/2026
- MVFG v4: comportamento da v2, mais uma exceção para lugares lisos onde os dois quadros reais concordam
  no que chega ali (luzes e sombras paradas em superfícies, à noite).
- Upscaler FSR Quality e MVFG 4x (escolha do usuário).

## 2.3 — 13/12/2026 (substituída)
- MVFG v3: regra de legenda só onde há traço. Melhorava luzes à noite, mas piorou o dia.

## 2.2 — 13/12/2026
- MVFG v2: o fundo em volta de um carro parado na tela deixa de ficar preso no quadro novo.

## 2.1 — 13/12/2026
- `CLANCY_ALIAS_SHARE=1`: em 1080p com upscaler os render targets deixavam de compartilhar memória
  (~1,1 GB a mais) e a VRAM estourava.

## 2.0 — 13/12/2026
- 1920x1080 (achando que o monitor era 1080p; ele é 2560x1440, ver 2.6) em vez de 2560x1440; FSR Performance em vez de Ultra Performance.
- Sem a trava de 40 FPS que prendia a base em 20 com geração 2x.
- Presets `settings.desempenho.ini` e `settings.padrao-v2.ini`; `opcional-tdr.cmd`.

## 1.0 — 12/12/2026
- O build 1.7.8-rx6600-zen3 como estava (ver OTIMIZACOES-RX6600-R5-5600.txt).
