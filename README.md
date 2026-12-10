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
- **Travar / Destravar (Lock):** dê um **duplo toque rápido (`≤ 300ms`)** na tecla principal para usar os atalhos sem precisar segurá-la.
- **Indicador visual:** enquanto o Modo Mouse estiver ativo ou travado, um mini badge **`MOUSE`** (ou **`MOUSE (DRAG)`** durante arraste) aparece discretamente no canto inferior direito, acima da barra de tarefas, sem roubar foco e sem bloquear cliques. Pode ser desativado nas Configurações.

## Modos de velocidade

Na parte superior da janela de **Configurações**, escolha entre:

- **Velocidades fixas:** passos fixos configuráveis para Padrão (`Setas`), Precisão (`Shift + Setas`) e Rápido (`Ctrl + Setas`).
- **Modo gradual (curva estilo RawAccel):** aceleração suave e contínua (com suporte a diagonais e troca imediata de direção), visualizada em um **gráfico em tempo real**:
  - **Linear:** aceleração constante em linha reta.
  - **Power:** começa devagar para precisão e acelera forte no final.
  - **Natural:** acelera rápido no início e estabiliza suavemente no topo.
  - Parâmetros editáveis: **Inicial (`1-60` px)**, **Máxima (`1-60` px)**, **Curvatura (`0.5-4.0`)** e **Tempo rampa (`ms`)**.

## Atalhos padrão

> Todos os atalhos abaixo podem ser alterados na janela de **Configurações** clicando no botão da bind e pressionando a tecla desejada (`Delete` desativa binds opcionais, `Esc` cancela).

| Atalho | Ação |
| --- | --- |
| `CapsLock` (duplo toque) | Trava / destrava o Modo Mouse |
| `CapsLock` + `←` `↑` `↓` `→` | Move o cursor |
| `CapsLock` + `Shift` + Setas | Movimento de precisão (no modo fixo) |
| `CapsLock` + `Ctrl` + Setas | Movimento rápido (no modo fixo) |
| `CapsLock` + `Enter` ou `Space` | Clique esquerdo |
| `CapsLock` + `Backspace` | Clique direito |
| `CapsLock` + `Alt` + `↑` / `↓` | Scroll para cima / baixo |
| `CapsLock` + `PgUp` / `PgDn` | Scroll para cima / baixo |
| `CapsLock` + `1`..`9` | Centraliza o cursor no monitor `1`..`9` (conforme **Identificar** do Windows) |
| `CapsLock` + `Tab` | Liga / desliga o CapsLock (função padrão) |

### Binds opcionais (desativadas por padrão)

Ative qualquer uma delas na tela de **Configurações**:

- **Arrastar (Drag):** segura / solta o clique esquerdo para selecionar texto ou arrastar janelas e arquivos.
- **Scroll esquerda / direita:** rolagem horizontal (`WheelLeft` / `WheelRight`).
- **Sair do Lock:** tecla dedicada para destravar o Modo Mouse.

## Personalização (Interface Gráfica)

Dê **dois cliques no ícone da bandeja** (ou clique com o botão direito → **Configurações**) para abrir a interface:

- **Modo de velocidade:** alterne entre Velocidades fixas e Modo gradual com gráfico ao vivo.
- **Tecla principal e binds:** clique em qualquer atalho e pressione a nova tecla.
- **Mostrar badge `"MOUSE"` na tela:** ative ou desative o indicador visual.
- **Executar ao iniciar com o Windows:** cria ou remove o atalho automaticamente na pasta de Inicialização.
- **Restaurar padrões:** volta todas as opções para os valores originais.

As alterações são salvas em `mouse-setas.ini` na mesma pasta do programa e aplicadas imediatamente ao clicar em **Salvar e Aplicar**.

## Dicas

- **Janelas como Administrador:** Se o cursor não responder sobre algum programa aberto como Administrador (ex: Gerenciador de Tarefas), execute o `mouse-setas.exe` (ou `.ahk`) também como Administrador.
