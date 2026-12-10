# mouse-setas

Script/executável em **AutoHotkey v2** para controlar o cursor do mouse, cliques e scroll usando apenas as setas do teclado — ideal para teclados sem teclado numérico (TKL, 75%, 65%, 60%) ou para reduzir a troca entre teclado e mouse.

**Todas as configurações e atalhos são personalizáveis pela interface gráfica** (nenhuma bind é chumbada) e ficam salvas em `mouse-setas.ini`.

## Como usar

### Opção 1: Executável (Recomendado — não precisa instalar nada)

1. Baixe o arquivo `mouse-setas.exe` na página de [Releases](https://github.com/EduardoBezBatti/mouse-setas/releases/latest).
2. Dê dois cliques em `mouse-setas.exe`.
3. O programa ficará ativo em segundo plano na bandeja do sistema (ícone verde com `H` perto do relógio).

### Opção 2: Rodando o script `.ahk`

1. Instale o [AutoHotkey v2](https://www.autohotkey.com/) (`winget install AutoHotkey.AutoHotkey`).
2. Baixe ou clone este repositório e dê dois cliques em [`mouse-setas.ahk`](mouse-setas.ahk).

## Modo Mouse e Indicador

- **Ativar temporariamente:** segure a tecla principal (padrão: `CapsLock`).
- **Travar / Destravar (Lock):** dê um **duplo toque rápido** na tecla principal (`CapsLock`) para usar os atalhos sem precisar segurá-la.
- **Indicador visual:** enquanto o Modo Mouse estiver ativo ou travado, um mini badge **`MOUSE`** aparece discretamente no canto inferior direito (acima da barra de tarefas, sem roubar foco e sem bloquear cliques).

## Atalhos padrão

> Todos os atalhos abaixo podem ser alterados na janela de **Configurações** (dois cliques no ícone da bandeja).

| Atalho | Ação |
| --- | --- |
| `CapsLock` (duplo toque) | Trava / destrava o Modo Mouse |
| `CapsLock` + `←` `↑` `↓` `→` | Move o cursor (`70` px por passo) |
| `CapsLock` + `Shift` + Setas | Movimento de precisão (`15` px por passo) |
| `CapsLock` + `Ctrl` + Setas | Movimento rápido (`150` px por passo) |
| `CapsLock` + `Enter` ou `Space` | Clique esquerdo |
| `CapsLock` + `Backspace` | Clique direito |
| `CapsLock` + `Alt` + `↑` / `↓` | Scroll para cima / baixo |
| `CapsLock` + `PgUp` / `PgDn` | Scroll para cima / baixo |
| `CapsLock` + `1`..`9` | Centraliza o cursor no monitor `1`..`9` (conforme **Identificar** do Windows) |
| `CapsLock` + `Tab` | Liga / desliga o CapsLock (função padrão) |

## Personalização (Interface Gráfica)

Dê **dois cliques no ícone da bandeja** (ou clique com o botão direito → **Configurações**) para abrir a interface:

- **Velocidades:** ajuste os pixels por passo (Padrão, Precisão e Rápido).
- **Tecla principal:** troque o `CapsLock` por qualquer outra tecla (ex: `RAlt`, `ScrollLock`, `F13`).
- **Binds do Modo Mouse:** edite livremente as teclas de clique esquerdo, clique direito, scroll e alternância do CapsLock.
- **Executar ao iniciar com o Windows:** marque a caixa para iniciar automaticamente com o sistema.

As alterações são salvas em `mouse-setas.ini` na mesma pasta do programa e aplicadas imediatamente ao clicar em **Salvar e Aplicar**.

## Dicas

- **Janelas como Administrador:** Se o cursor não responder sobre algum programa aberto como Administrador (ex: Gerenciador de Tarefas), execute o `mouse-setas.exe` (ou `.ahk`) também como Administrador.
