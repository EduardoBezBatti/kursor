# mouse-setas

Script em **AutoHotkey v2** para controlar o cursor do mouse, cliques e scroll usando apenas as setas do teclado — ideal para teclados sem teclado numérico (TKL, 75%, 65%, 60%) ou para reduzir a troca entre teclado e mouse.

## Requisitos

- Windows 10 ou 11
- [AutoHotkey v2](https://www.autohotkey.com/)

Para instalar o AutoHotkey v2 via terminal (PowerShell):

```powershell
winget install AutoHotkey.AutoHotkey
```

## Como usar

1. Baixe ou clone este repositório.
2. Dê dois cliques em [`mouse-setas.ahk`](mouse-setas.ahk).
3. O script ficará ativo em segundo plano na bandeja do sistema (ícone verde com `H` perto do relógio).

### Iniciar automaticamente com o Windows (opcional)

1. Pressione `Win + R`, digite `shell:startup` e pressione `Enter`.
2. Crie um atalho do arquivo `mouse-setas.ahk` dentro dessa pasta.

## Atalhos

> **Nota:** O script mantém o `CapsLock` desligado para usá-lo como tecla modificadora sem ativar letras maiúsculas acidentalmente.

| Atalho | Ação |
| --- | --- |
| `CapsLock` + `←` `↑` `↓` `→` | Move o cursor (`70` px por passo) |
| `CapsLock` + `Shift` + Setas | Movimento de precisão (`15` px por passo) |
| `CapsLock` + `Ctrl` + Setas | Movimento rápido (`150` px por passo) |
| `CapsLock` + `Enter` ou `Space` | Clique esquerdo |
| `CapsLock` + `Backspace` | Clique direito |
| `CapsLock` + `Alt` + `↑` / `↓` | Scroll para cima / baixo |
| `CapsLock` + `PgUp` / `PgDn` | Scroll para cima / baixo |
| `CapsLock` + `1`..`9` | Centraliza o cursor no monitor `1`..`9` |
| `CapsLock` + `Tab` | Liga / desliga o CapsLock (função padrão) |

## Personalização

Abra o arquivo [`mouse-setas.ahk`](mouse-setas.ahk) em qualquer editor de texto e ajuste as variáveis no início do arquivo:

```autohotkey
speed := 70       ; velocidade padrão (pixels)
slowSpeed := 15   ; velocidade com Shift (precisão)
fastSpeed := 150  ; velocidade com Ctrl (rápido)
```

Após salvar, dê dois cliques novamente no arquivo (ou clique com o botão direito no ícone da bandeja e selecione **Reload Script**) para aplicar as alterações.

## Dicas

- **Janelas como Administrador:** Se o cursor não responder sobre algum programa aberto como Administrador (ex: Gerenciador de Tarefas), execute o `mouse-setas.ahk` também como Administrador.
