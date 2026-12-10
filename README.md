# mouse-setas

Aplicativo nativo para Windows escrito em **Rust** para controlar o cursor do mouse, cliques e scroll usando apenas o teclado — ideal para teclados compactos (TKL, 75%, 65%, 60%) ou para reduzir a troca constante entre teclado e mouse.

**Todas as configurações, atalhos e temas são personalizáveis pela interface gráfica (`egui`)** e ficam salvas em `mouse-setas.toml` na mesma pasta do executável *(com importação automática de `mouse-setas.ini` caso você esteja atualizando da versão v1 em AutoHotkey)*.

---

## Como usar

### Opção 1: Executável (Recomendado — não precisa instalar nada)

1. Baixe `mouse-setas.exe` na página de [Releases](https://github.com/EduardoBezBatti/mouse-setas/releases/latest).
2. Dê dois cliques em `mouse-setas.exe`.
3. O aplicativo iniciará silenciosamente em segundo plano na bandeja do sistema (ícone verde perto do relógio).
4. Dê **dois cliques no ícone da bandeja** (ou botão direito → **Configurações**) para abrir a janela de configurações.

### Opção 2: Compilando do código-fonte (Rust)

1. Instale o [Rust](https://rustup.rs/) (`rustup`).
2. Clone o repositório e execute:

```powershell
cargo build --release -p mouse-setas-app
```

O executável otimizado será gerado em `target\release\mouse-setas.exe`.

---

## Novidades da v2.0 (Rewrite em Rust)

- **Engine nativa em Rust (`Win32 API`):** hook de teclado de baixo nível (`WH_KEYBOARD_LL`), injeção via `SendInput` e loop gradual com `spin_sleep` para movimentos suaves e latência mínima.
- **Nova interface gráfica (`egui` + `egui_plot`):** layout moderno em cards, switches animados, botões de atalho estilo *keycap*, gráfico ao vivo com preenchimento sob a curva e janela redimensionável/rolável.
- **10 temas integrados:** alterne ao vivo pelo botão **Temas** no cabeçalho (`Emerald Dark`, `Cyberpunk`, `Dracula`, `Nord Frost`, `Catppuccin Mocha`, `Tokyo Night`, `Gruvbox Amber`, `Sunset Orange`, `Crimson Red` e `Clean Light`).
- **Migração automática:** se existir um `mouse-setas.ini` da v1 na pasta do programa, suas binds e velocidades são importadas automaticamente ao iniciar.
- **Instância única nativa:** impede múltiplas instâncias simultâneas via Mutex Win32.

---

## Modo Mouse e Indicador

- **Ativar temporariamente:** segure a tecla principal (padrão: `CapsLock`).
- **Travar / Destravar (Lock):** dê um **duplo toque rápido (`≤ 300ms`)** na tecla principal para usar os atalhos sem precisar segurá-la.
- **Indicador visual:** enquanto o Modo Mouse estiver ativo ou travado, um mini badge flutuante **`MOUSE`** (ou **`MOUSE (DRAG)`** durante arraste) aparece discretamente no canto inferior direito, acima da barra de tarefas, sem roubar foco e sem bloquear cliques. Pode ser desativado nas Configurações.

---

## Modos de velocidade

No cabeçalho da janela de **Configurações**, alterne entre:

- **Velocidades fixas:** passos configuráveis para Padrão (`Setas`), Precisão (`Shift + Setas`) e Rápido (`Ctrl + Setas`).
- **Modo gradual (curva estilo RawAccel):** aceleração suave e contínua (com suporte a diagonais e troca imediata de direção), visualizada em um **gráfico em tempo real**:
  - **Linear:** aceleração constante em linha reta.
  - **Power:** começa devagar para precisão e acelera forte no final.
  - **Natural:** acelera rápido no início e estabiliza suavemente no topo.
  - Parâmetros editáveis: **Inicial (`1-60` px)**, **Máxima (`1-60` px)**, **Curvatura (`0.5-4.0`)** e **Tempo rampa (`50-2000` ms)**.

---

## Atalhos padrão

> Todos os atalhos abaixo (incluindo as teclas de direção) podem ser alterados na janela de **Configurações** clicando no botão da tecla desejada (`Delete` desativa binds opcionais, `Esc` cancela).

| Atalho | Ação |
| --- | --- |
| `CapsLock` (segurar) | Ativa o Modo Mouse temporariamente |
| `CapsLock` (duplo toque) | Trava / destrava o Modo Mouse |
| `CapsLock` + `←` `↑` `↓` `→` | Move o cursor (personalizável na aba **Movimento**) |
| `CapsLock` + `Shift` + Setas | Movimento de precisão (no modo fixo) |
| `CapsLock` + `Ctrl` + Setas | Movimento rápido (no modo fixo) |
| `CapsLock` + `Enter` ou `Space` | Clique esquerdo |
| `CapsLock` + `Backspace` | Clique direito |
| `CapsLock` + `Alt` + `↑` / `↓` | Scroll para cima / baixo |
| `CapsLock` + `PgUp` / `PgDn` | Scroll para cima / baixo |
| `CapsLock` + `1`..`9` | Centraliza o cursor no monitor `1`..`9` (conforme **Identificar** do Windows) |
| `CapsLock` + `Tab` | Liga / desliga o CapsLock (função padrão) |

### Binds opcionais (desativadas por padrão)

- **Arrastar (Drag):** segura / solta o clique esquerdo para selecionar texto ou arrastar janelas e arquivos.
- **Scroll esquerda / direita:** rolagem horizontal (`HWHEEL`).
- **Sair do Lock:** tecla dedicada para destravar o Modo Mouse.

---

## Arquitetura do Projeto

O repositório usa um workspace Cargo modular:

- `crates/mouse-setas-core` — Engine desacoplada da UI: configuração (`mouse-setas.toml` + parser legado `.ini`), mapeamento de Virtual-Keys, hook `WH_KEYBOARD_LL`, `SendInput` e curvas de aceleração.
- `crates/mouse-setas-app` — Aplicativo Windows: bandeja do sistema (`tray-icon`), badge flutuante Win32, inicialização com o Windows (`HKCU\...\Run`), interface `egui` e sistema de temas.
- `mouse-setas.ahk` — Script legado da v1 em AutoHotkey v2 mantido como referência histórica.

---

## Dicas

- **Janelas como Administrador:** Se o cursor não responder sobre algum programa aberto como Administrador (ex: Gerenciador de Tarefas), execute o `mouse-setas.exe` também como Administrador.
