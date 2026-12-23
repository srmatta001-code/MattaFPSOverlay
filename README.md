# MattaFPSOverlay

Overlay leve para Windows, com janela compacta no canto superior esquerdo e controles pela bandeja do sistema (perto do relógio).

## O que o instalador inclui

- MattaFPS.exe
- PresentMon 2.3.1 x64, baixado do repositório oficial e validado por SHA-256 durante a compilação.
- Aviso de licença MIT do PresentMon.
- Atalho no Menu Iniciar e, opcionalmente, na área de trabalho.

O usuário instala apenas o **MattaFPS-Setup-x64.exe**. Não precisa baixar ou copiar o PresentMon manualmente.

## Estado do aplicativo

- Janela sem bordas, transparente e configurada como sempre no topo.
- Menu na bandeja: Mostrar overlay, Ocultar overlay e Fechar MattaFPS.
- ESC oculta o overlay.
- A leitura de FPS não é simulada: o app usa o PresentMon em modo de captura de todos os processos e seleciona o processo que está apresentando frames mais recentemente. O botão `↻` no overlay baixa a versão publicada mais recente e executa a atualização sobre a instalação existente, sem exigir desinstalação.

## Compilação

O GitHub Actions compila o aplicativo para Windows x64, baixa e verifica a versão fixada do PresentMon e gera o instalador com Inno Setup.

## Componentes de terceiros

PresentMon é desenvolvido e distribuído pela Intel sob licença MIT. Versão incluída: 2.3.1. O binário original é obtido de:
https://github.com/GameTechDev/PresentMon/releases/tag/v2.3.1

SHA-256 esperado:
`364e5d98d4d134bd54dd25c22ed2ca2f4883f8bc3ed6502bee0c151e3436d30c`

## Limitações conhecidas

- Jogos em tela cheia exclusiva podem impedir que overlays externos apareçam. Use janela sem bordas quando necessário.
- A captura depende do suporte do PresentMon/ETW no Windows e do formato CSV emitido pela versão instalada.
- O instalador é x64.
- A seleção automática do processo e a atualização integrada precisam ser validadas em testes reais no Windows com jogos diferentes.
- O botão de atualização depende de uma versão publicada na seção Releases do GitHub. Builds de teste do Actions não são usadas como atualização automática.


## Release 0.2.0

Primeira versão com captura automática de processos e atualização integrada.
