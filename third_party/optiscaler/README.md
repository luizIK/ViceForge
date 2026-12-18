# OptiScaler no pacote completo do ViceForge

Frame generation por **OptiScaler v10 + FixFel + MFG Unlocker** (XeFG da Intel em qualquer placa), pronto para usar
na primeira instalação. É o pacote **"Optiscaler v10 — FixFel & MFGUnlocker" v2 do xnake1**
(<https://github.com/xnake1/Optiscaler-FixFel-and-MFGUnlocker>), com o `OptiScaler.ini` do ViceForge.

## Como chega ao jogador

`tools\package.ps1 -Zip` gera dois arquivos para a release:

| Arquivo | Para quem | OptiScaler |
|---|---|---|
| `ViceForge-<versão>-completo.zip` | **primeira instalação** (o que o jogador baixa da página de Releases) | sim: esta pasta `bin\` vai para o `bin\` do jogo |
| `ViceForge-<versão>.zip` | **atualização** (o que o auto-updater do launcher baixa) | não |

Assim o OptiScaler (~240 MB) vem uma vez só: as atualizações não o baixam de novo e não mexem no
`OptiScaler.ini` de quem já ajustou o seu pelo menu (tecla **Delete**). O nome do zip de atualização é o mesmo
de antes, então os launchers já instalados (4.0.7) continuam atualizando normalmente.

## O que tem aqui

- `bin\d3d12.dll` — o OptiScaler (o `OptiScaler.dll` com o nome que o `setup_windows.bat` dele dá).
- `bin\OptiScaler\` — FSR (AMD), XeSS / XeFG / XeLL (Intel) e o Agility SDK próprio do OptiScaler.
- `bin\OptiScaler\plugins\` — `FixFel.asi` (tira o limite de ~330°/s da rotação da câmera, sem artefatos em
  viradas rápidas) e `MFGUnlocker.asi` (multi-frame generation do XeFG em placas que não são Intel).
- `bin\OptiScaler.ini` — para **AMD**: FSR 3.1, FG em 3x, menor latência (`FTInput=2`, `XeFGFlipQueue=on`),
  Anti-Lag 2 e menu na tecla **Delete**.
- `bin\OptiScaler-NVIDIA.ini` — para **NVIDIA**: DLSS, Latency Output automático, `XeFGFlipQueue=off` e
  `FTInput=auto` (o que o README do xnake1 indica para RTX). Para usar: apagar o `OptiScaler.ini` e renomear este.
- `bin\Licenses\` — as licenças e avisos de tudo acima.

Fica de fora do pacote do xnake1: os arquivos de Vulkan (`*_vk.dll`), o `Streamlined_fetcher_windows.bat`,
o `setup_windows.bat` (a instalação já vem feita) e o `dlssg_to_fsr3_amd_is_better.dll`, que este modo de
frame gen (`FGInput=upscaler`, `FGOutput=xefg`) não usa.

No launcher, o **Frame Generation do próprio ViceForge fica desligado** (o padrão): quem gera os quadros é o OptiScaler.

## Licenças e origem

| Componente | Licença | Origem |
|---|---|---|
| OptiScaler v10.0.0-dev (commit `4b87faaa`, build 20261215_040204) — `d3d12.dll` | GPL-3.0 (`OptiScaler_LICENSE.txt`, `OptiScaler_NOTICE.txt`) | <https://github.com/optiscaler/OptiScaler> |
| MFG Unlocker 1.7.3 (dashdogy) — `MFGUnlocker.asi` | MIT + avisos de terceiros (`MFG-Unlocker_LICENSE.txt`, `MFG-Unlocker_NOTICE.md`) | <https://github.com/dashdogy/MFG-Unlocker/releases/tag/v1.7.3> |
| FixFel 1.0.0.0 (FelipeAerre) — `FixFel.asi` | código aberto no repositório do xnake1, redistribuído com permissão (`FixFel_NOTICE.txt`) | <https://github.com/xnake1/Optiscaler-FixFel-and-MFGUnlocker/tree/main/src> |
| Intel XeSS / XeFG / XeLL | licença da Intel (`XeSS_LICENSE.txt`) | Intel |
| AMD FidelityFX (FSR) | `FidelityFX_v1_LICENSE.md`, `FidelityFX_v2_LICENSE.md` | AMD |
| Microsoft Agility SDK (`D3D12_OptiScaler\D3D12Core.dll`) | `DirectX_LICENSE.txt` | Microsoft |

## SHA-256

| Arquivo | Tamanho | SHA-256 |
|---|---|---|
| `bin\OptiScaler\D3D12_OptiScaler\D3D12Core.dll` | 3.2MB | `07d286c306f8117321422affd9e6388c12d0fb4be1c7fc689d9e899324feeb24` |
| `bin\OptiScaler\amd_fidelityfx_framegeneration_dx12.dll` | 29MB | `e6843252f58b0341a0d80f6a20bc0d840643ee95bc48c22cac08745344577bb6` |
| `bin\OptiScaler\amd_fidelityfx_loader_dx12.dll` | 39KB | `e2191d3c0828be45eb8affd4e3ec0378f2293adc345b772a7170edcf3b021ecb` |
| `bin\OptiScaler\amd_fidelityfx_upscaler_dx12.dll` | 55MB | `aad4fccccb29084a655f9a4f9f613bd22c8c03fb4a0f8840148cc6543b4ccace` |
| `bin\OptiScaler\libxell.dll` | 406KB | `d2030dcd694fda8f2ec7e044b13e6db8f0b56d4ba9113a5efad334e3f3ded8c7` |
| `bin\OptiScaler\libxess.dll` | 75MB | `251659dd84a3e84de67c886a4186e01f3eca49b00641906fe38bb6b807e5d5b7` |
| `bin\OptiScaler\libxess_dx11.dll` | 153KB | `c7cfe86f0c9d94e4fb3696d3cd5035e2bbb6a8b1b0572f8b7395a4cdfd0c625e` |
| `bin\OptiScaler\libxess_fg.dll` | 22MB | `ec5e0c65e075570c6ede72618bb666d0be0c2e10b2ea9762c0fe8cb8e375ab27` |
| `bin\OptiScaler\plugins\FixFel.asi` | 19KB | `ddb18d90d4ba9084f7f78a6974f12b9ed2cb62203d4eaa17ea82b5bf0b854c3c` |
| `bin\OptiScaler\plugins\MFGUnlocker.asi` | 16MB | `ae31d1d40ad47c017e7a61c94b40ee828475ebc544bf4a84711c70b7fa46db7c` |
| `bin\d3d12.dll` | 29MB | `6662c5fa7de6a24c581d7502afaaaf9e4fa5ef527d243e6dc483b8a39dcc3906` |

`libxell.dll` e `libxess_fg.dll` são os mesmos arquivos assinados pela Intel que o Clancy confere no OptiScaler 0.9.5,
e `MFGUnlocker.asi` é o `MFGUnlocker.dll` da release oficial 1.7.3 (mesmo SHA-256).

Para trocar a versão do OptiScaler: substituir os arquivos desta pasta e atualizar esta página. O `.gitignore` libera
os binários só desta pasta (`!/third_party/optiscaler/**`).
