# ViceForge

**Camada de compatibilidade e launcher otimizados para rodar um título de Xbox Series nativamente no Windows (Direct3D 12), a partir dos arquivos fornecidos pelo usuário.**

> 🇺🇸 **[Read in English](README.md)**

> [!NOTE]
> **Origem e Licença:** O **ViceForge** é um fork independente do **[Clancy](https://github.com/ka1qux/clancy-larp)** (baseado na v1.9.8), distribuído sob a licença **GNU GPL-3.0-or-later** ([LICENSE](LICENSE)). Todos os créditos de origem (Clancy, VIctory, larp, larp-amd, jaxe, Darner, VODKA e colaboradores) estão preservados integralmente em [NOTICE](NOTICE).

> [!CAUTION]
> **Este repositório não contém nenhum arquivo, código ou asset do jogo.** Os únicos binários de terceiros são os do pacote de frame gen do OptiScaler em [`third_party/optiscaler`](third_party/optiscaler/README.md), redistribuídos com as suas licenças. Você precisa fornecer a sua própria cópia do título de Xbox Series (a pasta contendo `game_scarlett_master.exe`). O ViceForge não é afiliado nem endossado pela desenvolvedora ou publicadora do jogo.

---

## Principais novidades do ViceForge sobre o Clancy

- **ViceForge Launcher (`ViceForge Launcher.exe`)**: interface própria em tema *Midnight Cyan / Electric Coral*, cartões de telemetria ao vivo (GPU/Driver/ReBAR, Sistema/Tela e Pipeline ativo), rotação automática dos logs de sessão (`logs/history/`), limitador de FPS de saída para Frame Gen, geração de `.zip` local + abertura direta de issue preenchida no GitHub e atualização automática verificada por SHA-256 direto das Releases de `luizIK/ViceForge`.
- **MVFG v7 nativo (`2× / 3× / 4×`)**: pipeline próprio de geração de quadros por vetores de movimento (`crates/clancy-gpu/src/mvfg.hlsl`) compatível com **qualquer** placa DirectX 12 Ultimate, com tempo em perspectiva, movimento refinado, redução de artefatos em aceleração atrás de veículos e composição de HUD translúcido (`PASS 7`).
- **Otimizações para GPUs de 8 GB e redução de spikes**: ajustado em **Ryzen 5 5600 + RX 6600 8 GB** para manter sessões longas estáveis sem despejo de VRAM pelo Windows (WDDM) e sem ciclo de texturas:
  - Orçamento de streaming CPU/GPU separado (`2000–2150 MB` na GPU) preservando o teto da maior categoria em `840,9 MB`.
  - Compactação de *texture heaps* ritmada em 3 níveis (`Calm` / `OverTarget` / `Emergency`) com backoff exponencial de `no_room`.
  - Compactação adaptativa de BLAS de ray tracing (`32 BLAS / 8 MB` em calma; acelera para `96 BLAS / 24 MB` sob pressão de RT/VRAM) e slabs compactos de 2 MB.
  - Spill de *buffer objects* em heaps compartilhados L0 (`CLANCY_BUFOBJ_L0_SPILL`), evitando alocações individuais no kernel quando a VRAM mapeada enche.
- **Limitador de FPS de saída do Frame Gen (`CLANCY_OUTPUT_FPS`)**: trava o FPS final exibido já somando os quadros gerados (ex.: 30 / 40 / 60 FPS estáveis mesmo com o FPS base oscilando), sem desacelerar menus ou telas de carregamento.
- **Sair para a área de trabalho no jogo**: opção nativa no menu de pausa (`End` / `LB+RB` / clique do mouse) e no menu `F10`, com confirmação em 2 passos e encerramento limpo via suspensão Xbox para proteger os saves.
- **Compatibilidade total com o cache de shaders**: mantém a mesma chave de tradução (`manifest 290cb6fb8c87a80d.12`), reaproveitando caches já compilados.

Veja o histórico completo de versões (`1.0` a `4.0.6`) em [CHANGELOG.md](CHANGELOG.md).

---

## Download

Em [Releases](https://github.com/luizIK/ViceForge/releases/latest):

- **Primeira instalação:** `ViceForge-<versão>-completo.zip` — pronto para jogar, já com o frame gen do **OptiScaler v10 + FixFel + MFG Unlocker** configurado ([detalhes e licenças](third_party/optiscaler/README.md)). No jogo, a tecla **Delete** abre o menu do OptiScaler; deixe o Frame Generation do próprio launcher **desligado**. Placas NVIDIA: apague `bin\OptiScaler.ini` e renomeie `bin\OptiScaler-NVIDIA.ini` para `OptiScaler.ini`.
- **Atualizações:** o launcher baixa o `ViceForge-<versão>.zip` sozinho. Ele não traz o OptiScaler, então as atualizações continuam pequenas e mantêm o seu `OptiScaler.ini`.

---

## Requisitos

| Componente | Mínimo | Máquina de referência |
|---|---|---|
| **Sistema** | Windows 10 ou 11 (64 bits) | Windows 11 x64 |
| **CPU** | x86-64 (suporta compilação otimizada `-C target-cpu=znver3` / `native`) | AMD Ryzen 5 5600 |
| **GPU** | DirectX 12 Ultimate (mesh shaders, barycentrics, DXR 1.1, SM 6.6): AMD RX 6000+, NVIDIA GTX 16 / RTX 20+, Intel Arc — 8 GB+ de VRAM | AMD Radeon RX 6600 8 GB |
| **Memória** | 40 GB somando RAM + arquivo de paginação (32 GB de RAM recomendados) | 32 GB DDR4 |
| **Jogo** | Sua própria cópia do título de Xbox Series (`game_scarlett_master.exe`) | — |

Fora o OptiScaler (veja [Download](#download)), as DLLs de terceiros **não** são distribuídas neste repositório. Na primeira abertura, o `ViceForge Launcher.exe` oferece o download direto das fontes oficiais conferindo SHA-256 e assinatura digital:

- **DirectX 12 Agility SDK 1.620.2** (`bin\D3D12\`, obrigatório) — Microsoft (NuGet)
- **AMD FidelityFX SDK / FSR** (`bin\fsr\`, opcional) — AMD
- **Intel XeSS Frame Generation** (`bin\xess\`, opcional) — Intel
- **NVIDIA DLSS / Streamline** (`bin\dlss\`, `bin\streamline\`, opcional, placas NVIDIA) — NVIDIA

> [!IMPORTANT]
> **Placas NVIDIA (GeForce GTX / RTX):** execute `nvidia-shader-heap.cmd` como **Administrador** uma vez para aumentar o espaço de shaders do driver para o `clancy.exe` de 512 MB para 2048 MB e evitar crashes `Device Lost` (`0x887A0005`). Placas AMD e Intel pulam este passo.

---

## Como compilar do código-fonte

Pré-requisitos: Windows 10/11 x64, [Rust](https://rustup.rs/) (conforme `rust-toolchain.toml`) e Visual Studio Build Tools (C++ / linker MSVC).

```powershell
# Compilação release padrão (x86-64 portável)
cargo build --release -p clancy -p clancy-launcher

# Opcional: compilação otimizada para Zen 3 (ex.: Ryzen série 5000)
$env:RUSTFLAGS = '-C target-cpu=znver3'
cargo build --release -p clancy -p clancy-launcher

# Empacotar em uma pasta pronta para jogar (adicione -Zip para os arquivos da release: ViceForge-<versão>-completo.zip,
# a primeira instalação com OptiScaler, e ViceForge-<versão>.zip, a atualização; cada um com o seu .sha256)
powershell -ExecutionPolicy Bypass -File tools\package.ps1 -Out C:\Jogos\ViceForge -Zip
```

Rodar testes unitários:

```powershell
cargo test -p clancy-gpu --lib
cargo test -p clancy-launcher
```

---

## Atalhos no jogo

- **`F10`** — Menu de opções sobre o jogo (upscaler, frame gen, Sair para a área de trabalho, etc.)
- **`F9`** — Painel de desempenho
- **`F7`** — Alternar primeira pessoa
- **`Alt+Enter`** — Alternar modo de janela

---

## Licença e Créditos

O ViceForge é software livre distribuído sob a **GNU General Public License v3.0 ou posterior** ([LICENSE](LICENSE)).
É um fork do **[Clancy](https://github.com/ka1qux/clancy-larp)** (ka1qux), que por sua vez deriva do VIctory, larp, larp-amd, jaxe, Darner, VODKA e diversos colaboradores — veja todas as atribuições em [NOTICE](NOTICE).
