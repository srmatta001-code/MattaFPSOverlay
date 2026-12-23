# MattaFPSOverlay

Overlay leve para Windows, com janela compacta no canto superior esquerdo e controles pela bandeja do sistema (perto do relógio).

## Estado atual

- Janela sem bordas, transparente e configurada como sempre no topo.
- Menu na bandeja: Mostrar overlay, Ocultar overlay e Fechar MattaFPS.
- ESC oculta o overlay.
- A leitura de FPS **não é simulada**: o app tenta iniciar o PresentMon e ler o frametime do processo do League of Legends.
- O executável PresentMon precisa estar na mesma pasta do MattaFPS.exe.

## Compilação

É necessário Rust (MSVC) instalado no Windows:

```powershell
cargo build --release
```

O executável será criado em `target\release\matta-fps-overlay.exe`.

## PresentMon

Baixe o PresentMon oficial da Intel: https://github.com/GameTechDev/PresentMon/releases

Coloque `PresentMon.exe` ao lado do executável MattaFPS. O alvo inicial está configurado como `League of Legends.exe`.

## Limitações

- Jogos em tela cheia exclusiva podem impedir que overlays externos apareçam. Use janela sem bordas quando necessário.
- A captura depende do suporte do PresentMon/ETW no Windows e do formato CSV emitido pela versão instalada.
- Este primeiro commit é a base funcional do projeto, ainda precisa ser compilado e testado no PC de uso.
