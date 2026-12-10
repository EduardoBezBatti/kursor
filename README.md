<p align="center">
  <img src="assets/kursor.png" alt="Kursor" width="112" />
</p>

<h1 align="center">Kursor</h1>

<p align="center">
  Aplicativo nativo em <strong>Rust</strong> para controlar o cursor do mouse, cliques e scroll usando apenas o teclado — com motor de <strong>500 Hz</strong>, curvas estilo RawAccel, cursores personalizados e 10 temas.
</p>

---

**Todas as configurações, atalhos, cursor e temas são personalizáveis pela interface gráfica (`egui`)** e ficam salvas automaticamente em `%APPDATA%\Kursor\config.toml` *(com migração automática das versões anteriores `mouse-setas` e suporte a exportar/importar configurações)*.

## Como usar

### Opção 1: Executável (Recomendado — não precisa instalar nada)

1. Baixe `Kursor.exe` na página de [Releases](https://github.com/EduardoBezBatti/mouse-setas/releases/latest).
2. Dê dois cliques em `Kursor.exe`.
3. O aplicativo iniciará silenciosamente em segundo plano na bandeja do sistema (ícone do **Kursor** perto do relógio).
4. Dê **dois cliques no ícone da bandeja** (ou botão direito → **Configurações**) para abrir a janela de configurações.

### Opção 2: Compilando do código-fonte (Rust)

1. Instale o [Rust](https://rustup.rs/) (`rustup`).
2. Clone o repositório e execute:

```powershell
cargo build --release -p mouse-setas-app
```

O executável otimizado será gerado em `target\release\Kursor.exe`.

---

## Principais Recursos

- **Engine nativa em Rust a 500 Hz (`Win32 API`):** hook de teclado de baixo nível (`WH_KEYBOARD_LL`), `SendInput` nativo e loop de movimento gradual a **500 Hz (`2ms`)** com acumulador sub-pixel e normalização de diagonais — deslize ultra-fluido em monitores 60Hz, 144Hz, 240Hz, 280Hz e 360Hz+.
- **Interface moderna (`egui` + `egui_plot`):** layout em cards com janela redimensionável/rolável, gráfico ao vivo com preenchimento sob a curva, botões de atalho estilo *keycap* e switches animados.
- **10 temas integrados:** alterne ao vivo pelo botão **Temas** no cabeçalho (`Emerald Dark`, `Cyberpunk`, `Dracula`, `Nord Frost`, `Catppuccin Mocha`, `Tokyo Night`, `Gruvbox Amber`, `Sunset Orange`, `Crimson Red` e `Clean Light`).
- **Cursores personalizados:** clique no ícone de seta ao lado de **Temas** para escolher entre **8 cursores prontos** (setas estilizadas, Mira Precisão, Anel Minimal, Ponto Gamer) ou **importar qualquer `.png`**, com ajuste de tamanho (`16–96 px`) e opção de aplicar apenas no Modo Mouse.
- **Armazenamento em `%APPDATA%\Kursor` + Backup:** cria a pasta automaticamente na primeira execução, copia PNGs importados para `%APPDATA%\Kursor\cursors\`, e oferece botões de **Baixar config**, **Importar config** (`.toml` e `.ini` legado) e **Abrir pasta**.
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
- **Modo gradual (curva estilo RawAccel a 500 Hz):** aceleração suave e contínua (com suporte a diagonais normalizadas e troca imediata de direção), visualizada em um **gráfico em tempo real**:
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

- `crates/mouse-setas-core` — Engine desacoplada da UI: configuração (`%APPDATA%\Kursor\config.toml` + import/export), cursores integrados e PNG→`HCURSOR`, mapeamento de Virtual-Keys, hook `WH_KEYBOARD_LL`, `SendInput` e loop de 500 Hz com acumulador sub-pixel.
- `crates/mouse-setas-app` — Aplicativo Windows (`Kursor.exe`): bandeja do sistema (`tray-icon`), badge flutuante Win32, inicialização com o Windows (`HKCU\...\Run`), interface `egui`, 10 temas e seletor de cursor.
- `assets/` — Ícones oficiais (`kursor.png` e `kursor.ico`).
- `mouse-setas.ahk` — Script legado da v1 em AutoHotkey v2 mantido como referência histórica.

---

## Dicas

- **Janelas como Administrador:** Se o cursor não responder sobre algum programa aberto como Administrador (ex: Gerenciador de Tarefas), execute o `Kursor.exe` também como Administrador.
