#Requires AutoHotkey v2.0
#SingleInstance Force

iniFile := A_ScriptDir "\mouse-setas.ini"
startupLink := A_Startup "\mouse-setas.lnk"

; Carrega configurações (ou usa padrões)
mainKey := IniRead(iniFile, "Binds", "MainKey", "CapsLock")
if (mainKey = "CapsLock")
    SetCapsLockState "Off"
speed := Integer(IniRead(iniFile, "Speed", "Normal", 70))
slowSpeed := Integer(IniRead(iniFile, "Speed", "Slow", 15))
fastSpeed := Integer(IniRead(iniFile, "Speed", "Fast", 150))

bindLeftClick := IniRead(iniFile, "Binds", "LeftClick", "Enter")
bindLeftClickAlt := IniRead(iniFile, "Binds", "LeftClickAlt", "Space")
bindRightClick := IniRead(iniFile, "Binds", "RightClick", "Backspace")
bindScrollUp := IniRead(iniFile, "Binds", "ScrollUp", "PgUp")
bindScrollDown := IniRead(iniFile, "Binds", "ScrollDown", "PgDn")
bindCapsToggle := IniRead(iniFile, "Binds", "CapsToggle", "Tab")

mouseLocked := false
isMainKeyDown := false
lastTapTick := 0

; Menu da bandeja (System Tray)
A_TrayMenu.Delete()
A_TrayMenu.Add("Configurações", (*) => ShowSettingsGui())
A_TrayMenu.Add("Recarregar", (*) => Reload())
A_TrayMenu.Add()
A_TrayMenu.Add("Sair", (*) => ExitApp())
A_TrayMenu.Default := "Configurações"

; Mini badge flutuante (não rouba foco e é transparente a cliques)
badgeGui := Gui("+AlwaysOnTop +ToolWindow -Caption +E0x20 +E0x08000000")
badgeGui.BackColor := "1E1E1E"
badgeGui.SetFont("s9 Bold c00FF88", "Segoe UI")
badgeGui.MarginX := 10
badgeGui.MarginY := 4
badgeGui.Add("Text", , "MOUSE")

Hotkey("*" mainKey, OnMainKeyDown)
Hotkey("*" mainKey " up", OnMainKeyUp)

OnMainKeyDown(*) {
    global mouseLocked, isMainKeyDown, lastTapTick
    if (isMainKeyDown)
        return
    isMainKeyDown := true

    now := A_TickCount
    if (now - lastTapTick <= 300) {
        mouseLocked := !mouseLocked
        lastTapTick := 0
    } else {
        lastTapTick := now
    }
    UpdateMouseBadge(true)
}

OnMainKeyUp(*) {
    global isMainKeyDown
    isMainKeyDown := false
    UpdateMouseBadge()
}

IsMouseModeActive() => GetKeyState(mainKey, "P") || mouseLocked

UpdateMouseBadge(forceShow := false) {
    global mouseLocked, badgeGui
    if (forceShow || IsMouseModeActive()) {
        A_IconTip := mouseLocked ? "mouse-setas (MODO MOUSE TRAVADO)" : "mouse-setas (MODO MOUSE ATIVO)"
        MonitorGetWorkArea(1, &wl, &wt, &wr, &wb)
        badgeGui.Show("NoActivate AutoSize x" (wr - 85) " y" (wb - 36))
    } else {
        A_IconTip := "mouse-setas"
        badgeGui.Hide()
    }
}

; Registra binds dinâmicos dentro do Modo Mouse
HotIf (*) => IsMouseModeActive()
Hotkey("Left", (*) => MouseMove(-speed, 0, 0, "R"))
Hotkey("Right", (*) => MouseMove(speed, 0, 0, "R"))
Hotkey("Up", (*) => MouseMove(0, -speed, 0, "R"))
Hotkey("Down", (*) => MouseMove(0, speed, 0, "R"))

Hotkey("+Left", (*) => MouseMove(-slowSpeed, 0, 0, "R"))
Hotkey("+Right", (*) => MouseMove(slowSpeed, 0, 0, "R"))
Hotkey("+Up", (*) => MouseMove(0, -slowSpeed, 0, "R"))
Hotkey("+Down", (*) => MouseMove(0, slowSpeed, 0, "R"))

Hotkey("^Left", (*) => MouseMove(-fastSpeed, 0, 0, "R"))
Hotkey("^Right", (*) => MouseMove(fastSpeed, 0, 0, "R"))
Hotkey("^Up", (*) => MouseMove(0, -fastSpeed, 0, "R"))
Hotkey("^Down", (*) => MouseMove(0, fastSpeed, 0, "R"))

Hotkey("!Up", (*) => Click("WheelUp"))
Hotkey("!Down", (*) => Click("WheelDown"))

if (bindLeftClick != "")
    Hotkey(bindLeftClick, (*) => Click("Left"))
if (bindLeftClickAlt != "" && bindLeftClickAlt != bindLeftClick)
    Hotkey(bindLeftClickAlt, (*) => Click("Left"))
if (bindRightClick != "")
    Hotkey(bindRightClick, (*) => Click("Right"))
if (bindScrollUp != "")
    Hotkey(bindScrollUp, (*) => Click("WheelUp"))
if (bindScrollDown != "")
    Hotkey(bindScrollDown, (*) => Click("WheelDown"))
if (bindCapsToggle != "")
    Hotkey(bindCapsToggle, (*) => SetCapsLockState(!GetKeyState("CapsLock", "T")))

Loop 9 {
    n := A_Index
    Hotkey(String(n), ((num, *) => CenterOnMonitor(num)).Bind(n))
}
HotIf()

CenterOnMonitor(n) {
    target := "\\.\DISPLAY" n
    count := MonitorGetCount()
    idx := 0
    Loop count {
        if (MonitorGetName(A_Index) = target) {
            idx := A_Index
            break
        }
    }
    if (idx = 0 && n <= count)
        idx := n
    if (idx > 0) {
        MonitorGet(idx, &l, &t, &r, &b)
        x := l + (r - l) // 2
        y := t + (b - t) // 2
        DllCall("SetCursorPos", "int", x, "int", y)
    }
}

ShowSettingsGui() {
    global iniFile, startupLink, mainKey
    global speed, slowSpeed, fastSpeed
    global bindLeftClick, bindLeftClickAlt, bindRightClick, bindScrollUp, bindScrollDown, bindCapsToggle

    settingsGui := Gui("+Resize -MaximizeBox", "mouse-setas — Configurações")
    settingsGui.SetFont("s10", "Segoe UI")
    settingsGui.MarginX := 16
    settingsGui.MarginY := 12

    settingsGui.Add("Text", "Section", "Velocidades (pixels por passo):")
    settingsGui.Add("Text", "xs y+10 w160", "Padrão (Caps + Setas):")
    edtSpeed := settingsGui.Add("Edit", "x+8 w80 Number", speed)
    settingsGui.Add("Text", "xs y+8 w160", "Precisão (Shift):")
    edtSlow := settingsGui.Add("Edit", "x+8 w80 Number", slowSpeed)
    settingsGui.Add("Text", "xs y+8 w160", "Rápido (Ctrl):")
    edtFast := settingsGui.Add("Edit", "x+8 w80 Number", fastSpeed)

    settingsGui.Add("Text", "xs y+18", "Atalhos no Modo Mouse (clique e pressione a tecla):")
    btnMainKey := AddBindRow(settingsGui, "Tecla principal:", mainKey)
    btnLeft := AddBindRow(settingsGui, "Clique esquerdo:", bindLeftClick)
    btnLeftAlt := AddBindRow(settingsGui, "Clique esquerdo (alt):", bindLeftClickAlt)
    btnRight := AddBindRow(settingsGui, "Clique direito:", bindRightClick)
    btnScrollUp := AddBindRow(settingsGui, "Scroll cima:", bindScrollUp)
    btnScrollDown := AddBindRow(settingsGui, "Scroll baixo:", bindScrollDown)
    btnCapsToggle := AddBindRow(settingsGui, "Alternar CapsLock:", bindCapsToggle)

    chkStartup := settingsGui.Add("Checkbox", "xs y+16", "Executar ao iniciar com o Windows")
    chkStartup.Value := FileExist(startupLink) ? 1 : 0

    btnSave := settingsGui.Add("Button", "xs y+16 w120 Default", "Salvar e Aplicar")
    btnCancel := settingsGui.Add("Button", "x+10 w90", "Cancelar")

    btnSave.OnEvent("Click", (*) => SaveSettings())
    btnCancel.OnEvent("Click", (*) => settingsGui.Destroy())

    SaveSettings() {
        IniWrite(edtSpeed.Value, iniFile, "Speed", "Normal")
        IniWrite(edtSlow.Value, iniFile, "Speed", "Slow")
        IniWrite(edtFast.Value, iniFile, "Speed", "Fast")

        IniWrite(btnMainKey.Text, iniFile, "Binds", "MainKey")
        IniWrite(btnLeft.Text, iniFile, "Binds", "LeftClick")
        IniWrite(btnLeftAlt.Text, iniFile, "Binds", "LeftClickAlt")
        IniWrite(btnRight.Text, iniFile, "Binds", "RightClick")
        IniWrite(btnScrollUp.Text, iniFile, "Binds", "ScrollUp")
        IniWrite(btnScrollDown.Text, iniFile, "Binds", "ScrollDown")
        IniWrite(btnCapsToggle.Text, iniFile, "Binds", "CapsToggle")

        if (chkStartup.Value) {
            FileCreateShortcut(A_ScriptFullPath, startupLink)
        } else if (FileExist(startupLink)) {
            FileDelete(startupLink)
        }

        settingsGui.Destroy()
        Reload()
    }

    settingsGui.Show()
}

AddBindRow(guiObj, labelText, currentKey) {
    guiObj.Add("Text", "xs y+8 w160", labelText)
    btn := guiObj.Add("Button", "x+8 w140", currentKey)
    btn.OnEvent("Click", (ctrl, *) => CaptureKey(ctrl))
    return btn
}

CaptureKey(btn) {
    prev := btn.Text
    btn.Text := "Pressione uma tecla..."
    ih := InputHook("L0")
    ih.KeyOpt("{All}", "E")
    ih.Start()
    ih.Wait()
    btn.Text := (ih.EndKey != "" && ih.EndKey != "Escape") ? ih.EndKey : prev
}
