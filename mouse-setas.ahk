#Requires AutoHotkey v2.0
#SingleInstance Force

iniFile := A_ScriptDir "\mouse-setas.ini"
startupLink := A_Startup "\mouse-setas.lnk"

; Inicializa GDI+ para renderização suave do gráfico
DllCall("LoadLibrary", "str", "gdiplus")
gdipSi := Buffer(A_PtrSize = 8 ? 24 : 16, 0)
NumPut("uint", 1, gdipSi, 0)
DllCall("gdiplus\GdiplusStartup", "ptr*", &gdipToken := 0, "ptr", gdipSi, "ptr", 0)
OnExit((*) => (gdipToken ? DllCall("gdiplus\GdiplusShutdown", "ptr", gdipToken) : 0, 0))

mainKey := "CapsLock"
showBadge := 1
mouseLocked := false
isDragging := false
isMainKeyDown := false
lastTapTick := 0
gradStartTick := 0
gradTimerRunning := false
registeredHotkeys := []

; Menu da bandeja (System Tray)
A_TrayMenu.Delete()
A_TrayMenu.Add("Configurações", (*) => ShowSettingsGui())
A_TrayMenu.Add("Recarregar", (*) => LoadConfigAndApply())
A_TrayMenu.Add()
A_TrayMenu.Add("Sair", (*) => ExitApp())
A_TrayMenu.Default := "Configurações"

; Mini badge flutuante (não rouba foco e é transparente a cliques)
badgeGui := Gui("+AlwaysOnTop +ToolWindow -Caption +E0x20 +E0x08000000")
badgeGui.BackColor := "1E1E1E"
badgeGui.SetFont("s9 Bold c00FF88", "Segoe UI")
badgeGui.MarginX := 10
badgeGui.MarginY := 4
badgeText := badgeGui.Add("Text", "w95 Center", "MOUSE")

LoadConfigAndApply()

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
    global mouseLocked, isDragging, showBadge, badgeGui, badgeText
    if (forceShow || IsMouseModeActive()) {
        label := isDragging ? "MOUSE (DRAG)" : "MOUSE"
        A_IconTip := mouseLocked ? "mouse-setas (MODO MOUSE TRAVADO)" : "mouse-setas (MODO MOUSE ATIVO)"
        if (showBadge) {
            badgeText.Value := label
            MonitorGetWorkArea(1, &wl, &wt, &wr, &wb)
            badgeGui.Show("NoActivate AutoSize x" (wr - 120) " y" (wb - 36))
        }
    } else {
        A_IconTip := "mouse-setas"
        badgeGui.Hide()
    }
}

ToggleDrag(*) {
    global isDragging
    isDragging := !isDragging
    Click(isDragging ? "Down" : "Up")
    UpdateMouseBadge(true)
}

UnlockMouseMode(*) {
    global mouseLocked, isDragging
    if (isDragging) {
        isDragging := false
        Click("Up")
    }
    mouseLocked := false
    UpdateMouseBadge()
}

; Movimento Gradual (curva estilo RawAccel: Linear, Power, Natural)
EvalCurve(t, curveType, v0, vMax, k) {
    if (curveType = "Linear") {
        f := t
    } else if (curveType = "Power") {
        f := t ** Max(0.2, k)
    } else { ; Natural
        kNorm := Max(0.2, k * 2)
        f := (1 - Exp(-kNorm * t)) / (1 - Exp(-kNorm))
    }
    return v0 + (vMax - v0) * f
}

StartGradualMove(*) {
    global gradStartTick, gradTimerRunning
    if (!gradTimerRunning) {
        gradStartTick := A_TickCount
        gradTimerRunning := true
        SetTimer(GradualTick, 16)
    }
}

GradualTick() {
    global gradStartTick, gradTimerRunning, gradType, gradV0, gradVMax, gradCurve, gradRampMs
    global bindMoveLeft, bindMoveRight, bindMoveUp, bindMoveDown
    if (!IsMouseModeActive()) {
        gradTimerRunning := false
        SetTimer(GradualTick, 0)
        return
    }
    l := (bindMoveLeft != "" && GetKeyState(bindMoveLeft, "P"))
    r := (bindMoveRight != "" && GetKeyState(bindMoveRight, "P"))
    u := (bindMoveUp != "" && GetKeyState(bindMoveUp, "P"))
    d := (bindMoveDown != "" && GetKeyState(bindMoveDown, "P"))
    if (!l && !r && !u && !d) {
        gradTimerRunning := false
        SetTimer(GradualTick, 0)
        return
    }
    dx := (r ? 1 : 0) - (l ? 1 : 0)
    dy := (d ? 1 : 0) - (u ? 1 : 0)
    if (dx = 0 && dy = 0)
        return
    t := Min(1.0, (A_TickCount - gradStartTick) / Max(1, gradRampMs))
    step := Round(EvalCurve(t, gradType, gradV0, gradVMax, gradCurve))
    MouseMove(dx * step, dy * step, 0, "R")
}

LoadConfigAndApply() {
    global iniFile, mainKey, speedMode, speed, slowSpeed, fastSpeed
    global gradType, gradV0, gradVMax, gradCurve, gradRampMs
    global bindLeftClick, bindLeftClickAlt, bindRightClick, bindScrollUp, bindScrollDown, bindCapsToggle
    global bindDragToggle, bindScrollLeft, bindScrollRight, bindUnlock, showBadge
    global bindMoveUp, bindMoveDown, bindMoveLeft, bindMoveRight
    global registeredHotkeys, gradTimerRunning, mouseLocked, isDragging

    gradTimerRunning := false
    SetTimer(GradualTick, 0)
    if (isDragging) {
        isDragging := false
        Click("Up")
    }
    mouseLocked := false

    ; Desativa hotkeys anteriores antes de re-registrar
    for item in registeredHotkeys {
        try {
            if (item[1] != "")
                HotIf(item[1])
            else
                HotIf()
            Hotkey(item[2], "Off")
        }
    }
    HotIf()
    registeredHotkeys := []

    mainKey := IniRead(iniFile, "Binds", "MainKey", "CapsLock")
    if (mainKey = "CapsLock")
        SetCapsLockState "Off"

    speedMode := IniRead(iniFile, "Speed", "Mode", "Fixed")
    speed := Integer(IniRead(iniFile, "Speed", "Normal", 70))
    slowSpeed := Integer(IniRead(iniFile, "Speed", "Slow", 15))
    fastSpeed := Integer(IniRead(iniFile, "Speed", "Fast", 150))

    gradType := IniRead(iniFile, "Gradual", "Type", "Power")
    gradV0 := Integer(IniRead(iniFile, "Gradual", "V0", 3))
    gradVMax := Integer(IniRead(iniFile, "Gradual", "VMax", 45))
    gradCurve := Float(IniRead(iniFile, "Gradual", "Curve", 2.0))
    gradRampMs := Integer(IniRead(iniFile, "Gradual", "RampMs", 600))

    bindLeftClick := IniRead(iniFile, "Binds", "LeftClick", "Enter")
    bindLeftClickAlt := IniRead(iniFile, "Binds", "LeftClickAlt", "Space")
    bindRightClick := IniRead(iniFile, "Binds", "RightClick", "Backspace")
    bindScrollUp := IniRead(iniFile, "Binds", "ScrollUp", "PgUp")
    bindScrollDown := IniRead(iniFile, "Binds", "ScrollDown", "PgDn")
    bindCapsToggle := IniRead(iniFile, "Binds", "CapsToggle", "Tab")

    bindDragToggle := IniRead(iniFile, "Binds", "DragToggle", "")
    bindScrollLeft := IniRead(iniFile, "Binds", "ScrollLeft", "")
    bindScrollRight := IniRead(iniFile, "Binds", "ScrollRight", "")
    bindUnlock := IniRead(iniFile, "Binds", "Unlock", "")

    bindMoveUp := IniRead(iniFile, "Binds", "MoveUp", "Up")
    bindMoveDown := IniRead(iniFile, "Binds", "MoveDown", "Down")
    bindMoveLeft := IniRead(iniFile, "Binds", "MoveLeft", "Left")
    bindMoveRight := IniRead(iniFile, "Binds", "MoveRight", "Right")

    showBadge := Integer(IniRead(iniFile, "UI", "ShowBadge", 1))
    UpdateMouseBadge()

    RegHK("", "*" mainKey, OnMainKeyDown)
    RegHK("", "*" mainKey " up", OnMainKeyUp)

    condFn := (*) => IsMouseModeActive()
    moveDirs := [
        [bindMoveLeft, -1, 0],
        [bindMoveRight, 1, 0],
        [bindMoveUp, 0, -1],
        [bindMoveDown, 0, 1]
    ]
    for dir in moveDirs {
        key := dir[1], dx := dir[2], dy := dir[3]
        if (key = "")
            continue
        if (speedMode = "Gradual") {
            RegHK(condFn, "*" key, StartGradualMove)
        } else {
            RegHK(condFn, key, ((x, y, *) => MouseMove(x * speed, y * speed, 0, "R")).Bind(dx, dy))
            RegHK(condFn, "+" key, ((x, y, *) => MouseMove(x * slowSpeed, y * slowSpeed, 0, "R")).Bind(dx, dy))
            RegHK(condFn, "^" key, ((x, y, *) => MouseMove(x * fastSpeed, y * fastSpeed, 0, "R")).Bind(dx, dy))
        }
    }

    if (bindMoveUp != "")
        RegHK(condFn, "!" bindMoveUp, (*) => Click("WheelUp"))
    if (bindMoveDown != "")
        RegHK(condFn, "!" bindMoveDown, (*) => Click("WheelDown"))

    if (bindLeftClick != "")
        RegHK(condFn, bindLeftClick, (*) => Click("Left"))
    if (bindLeftClickAlt != "" && bindLeftClickAlt != bindLeftClick)
        RegHK(condFn, bindLeftClickAlt, (*) => Click("Left"))
    if (bindRightClick != "")
        RegHK(condFn, bindRightClick, (*) => Click("Right"))
    if (bindScrollUp != "")
        RegHK(condFn, bindScrollUp, (*) => Click("WheelUp"))
    if (bindScrollDown != "")
        RegHK(condFn, bindScrollDown, (*) => Click("WheelDown"))
    if (bindCapsToggle != "")
        RegHK(condFn, bindCapsToggle, (*) => SetCapsLockState(!GetKeyState("CapsLock", "T")))

    if (bindDragToggle != "")
        RegHK(condFn, bindDragToggle, ToggleDrag)
    if (bindScrollLeft != "")
        RegHK(condFn, bindScrollLeft, (*) => Click("WheelLeft"))
    if (bindScrollRight != "")
        RegHK(condFn, bindScrollRight, (*) => Click("WheelRight"))
    if (bindUnlock != "")
        RegHK(condFn, bindUnlock, UnlockMouseMode)

    Loop 9 {
        n := A_Index
        RegHK(condFn, String(n), ((num, *) => CenterOnMonitor(num)).Bind(n))
    }
    HotIf()
}

RegHK(condFn, keyName, callback) {
    global registeredHotkeys
    if (condFn != "")
        HotIf(condFn)
    else
        HotIf()
    Hotkey(keyName, callback, "On")
    registeredHotkeys.Push([condFn, keyName])
}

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
    global iniFile, startupLink, mainKey, showBadge, speedMode
    global speed, slowSpeed, fastSpeed
    global gradType, gradV0, gradVMax, gradCurve, gradRampMs
    global bindLeftClick, bindLeftClickAlt, bindRightClick, bindScrollUp, bindScrollDown, bindCapsToggle
    global bindDragToggle, bindScrollLeft, bindScrollRight, bindUnlock
    global bindMoveUp, bindMoveDown, bindMoveLeft, bindMoveRight

    settingsGui := Gui("-MaximizeBox", "mouse-setas — Configurações")
    settingsGui.SetFont("s9", "Segoe UI")
    settingsGui.MarginX := 16
    settingsGui.MarginY := 10

    ; Seletor de modo no topo
    settingsGui.SetFont("s10 Bold")
    settingsGui.Add("Text", "Section", "Modo de velocidade:")
    settingsGui.SetFont("s9 Norm")
    radFixed := settingsGui.Add("Radio", "xs y+6 Group" (speedMode = "Fixed" ? " Checked" : ""), "Velocidades fixas")
    radGradual := settingsGui.Add("Radio", "x+20" (speedMode = "Gradual" ? " Checked" : ""), "Modo gradual (curva)")

    ; Coluna esquerda: Velocidades fixas + Curva gradual
    settingsGui.Add("GroupBox", "xs y+10 w290 h95", "Velocidades fixas (px)")
    settingsGui.Add("Text", "xs+12 yp+22 w130", "Padrão (Setas):")
    edtSpeed := settingsGui.Add("Edit", "x+6 w60 Number", speed)
    settingsGui.Add("Text", "xs+12 y+6 w130", "Precisão (Shift):")
    edtSlow := settingsGui.Add("Edit", "x+6 w60 Number", slowSpeed)
    settingsGui.Add("Text", "xs+12 y+6 w130", "Rápido (Ctrl):")
    edtFast := settingsGui.Add("Edit", "x+6 w60 Number", fastSpeed)

    settingsGui.Add("GroupBox", "xs y+16 w290 h296", "Curva do Modo Gradual (estilo RawAccel)")
    graphPic := settingsGui.Add("Pic", "xs+12 yp+20 w266 h124 +Border +0xE")
    settingsGui.Add("Text", "xs+12 y+8 w130", "Tipo de curva:")
    ddlCurveType := settingsGui.Add("DropDownList", "x+6 w125 Choose1", ["Linear", "Power", "Natural"])
    ddlCurveType.Text := gradType
    settingsGui.Add("Text", "xs+12 y+8 w130", "Inicial (1-60 px):")
    edtV0 := settingsGui.Add("Edit", "x+6 w65 Number", gradV0)
    settingsGui.Add("Text", "xs+12 y+6 w130", "Máxima (1-60 px):")
    edtVMax := settingsGui.Add("Edit", "x+6 w65 Number", gradVMax)
    settingsGui.Add("Text", "xs+12 y+6 w130", "Curvatura (0.5-4.0):")
    edtCurve := settingsGui.Add("Edit", "x+6 w65", Format("{:.1f}", gradCurve))
    settingsGui.Add("Text", "xs+12 y+6 w130", "Tempo rampa (ms):")
    edtRamp := settingsGui.Add("Edit", "x+6 w65 Number", gradRampMs)

    ; Coluna direita: Binds em abas
    tabBinds := settingsGui.Add("Tab3", "ym+52 x325 w316 h368 +0x02000000", ["Atalhos", "Movimento"])

    ; Aba 1 (Atalhos) com área rolável (filha direta do Tab3 com WS_CLIPCHILDREN)
    tabBinds.UseTab(1)
    scrollGui := Gui("-Caption +0x200000 +0x04000000 +0x02000000 +Parent" tabBinds.Hwnd)
    scrollGui.BackColor := "FFFFFF"
    scrollGui.SetFont("s9", "Segoe UI")
    scrollGui.MarginX := 6
    scrollGui.MarginY := 4

    scrollGui.Add("Text", "x6 y4 Section", "Clique para definir (Del limpa):")
    btnMainKey := AddBindRow(scrollGui, "Tecla principal:", mainKey, false)
    btnLeft := AddBindRow(scrollGui, "Clique esquerdo:", bindLeftClick)
    btnLeftAlt := AddBindRow(scrollGui, "Clique esquerdo (alt):", bindLeftClickAlt)
    btnRight := AddBindRow(scrollGui, "Clique direito:", bindRightClick)
    btnScrollUp := AddBindRow(scrollGui, "Scroll cima:", bindScrollUp)
    btnScrollDown := AddBindRow(scrollGui, "Scroll baixo:", bindScrollDown)
    btnCapsToggle := AddBindRow(scrollGui, "Alternar CapsLock:", bindCapsToggle)

    scrollGui.Add("Text", "xs y+8", "Binds opcionais:")
    btnDrag := AddBindRow(scrollGui, "Arrastar (Drag):", bindDragToggle)
    btnScrollLeft := AddBindRow(scrollGui, "Scroll esquerda:", bindScrollLeft)
    btnScrollRight := AddBindRow(scrollGui, "Scroll direita:", bindScrollRight)
    btnUnlock := AddBindRow(scrollGui, "Sair do Lock:", bindUnlock)

    tabBinds.UseTab(2)
    settingsGui.Add("Text", "x337 y90 Section", "Teclas para mover o mouse (clique para definir):")
    btnMoveUp := AddBindRow(settingsGui, "Mover para cima:", bindMoveUp, false)
    btnMoveDown := AddBindRow(settingsGui, "Mover para baixo:", bindMoveDown, false)
    btnMoveLeft := AddBindRow(settingsGui, "Mover para esquerda:", bindMoveLeft, false)
    btnMoveRight := AddBindRow(settingsGui, "Mover para direita:", bindMoveRight, false)
    settingsGui.Add("Text", "xs y+14 w280 c666666", "Padrão: Up, Down, Left, Right.`nExemplos: W / S / A / D ou I / K / J / L.`n`nNo modo fixo, Shift e Ctrl continuam ajustando a velocidade. Alt + Cima/Baixo continua fazendo scroll.")

    tabBinds.UseTab()

    chkShowBadge := settingsGui.Add("Checkbox", "x325 y438", 'Mostrar badge "MOUSE" na tela')
    chkShowBadge.Value := showBadge
    chkStartup := settingsGui.Add("Checkbox", "x325 y+6", "Executar ao iniciar com o Windows")
    chkStartup.Value := FileExist(startupLink) ? 1 : 0

    btnSave := settingsGui.Add("Button", "x16 y+14 w130 Default", "Salvar e Aplicar")
    btnReset := settingsGui.Add("Button", "x+8 w130", "Restaurar padrões")
    btnCancel := settingsGui.Add("Button", "x+8 w90", "Cancelar")

    radFixed.OnEvent("Click", (*) => UpdateModeControls())
    radGradual.OnEvent("Click", (*) => UpdateModeControls())
    ddlCurveType.OnEvent("Change", (*) => UpdateModeControls())
    edtV0.OnEvent("Change", (*) => DrawCurveGraph())
    edtVMax.OnEvent("Change", (*) => DrawCurveGraph())
    edtCurve.OnEvent("Change", (*) => DrawCurveGraph())
    edtRamp.OnEvent("Change", (*) => DrawCurveGraph())

    btnSave.OnEvent("Click", (*) => SaveSettings())
    btnReset.OnEvent("Click", (*) => ResetDefaults())
    btnCancel.OnEvent("Click", (*) => (CleanupScrollHooks(), settingsGui.Destroy()))
    settingsGui.OnEvent("Close", (*) => CleanupScrollHooks())
    tabBinds.OnEvent("Change", (*) => (
        tabBinds.Value = 1
            ? (scrollGui.Show("NoActivate"), DllCall("RedrawWindow", "ptr", scrollGui.Hwnd, "ptr", 0, "ptr", 0, "uint", 0x0585))
            : scrollGui.Hide()
    ))

    scrollPos := 0
    scrollMax := 0
    scrollViewH := 0

    InitScrollArea() {
        rcView := Buffer(16, 0)
        DllCall("GetClientRect", "ptr", scrollGui.Hwnd, "ptr", rcView)
        scrollViewH := NumGet(rcView, 12, "int")

        rcLast := Buffer(16, 0)
        DllCall("GetWindowRect", "ptr", btnUnlock.Hwnd, "ptr", rcLast)
        DllCall("MapWindowPoints", "ptr", 0, "ptr", scrollGui.Hwnd, "ptr", rcLast, "uint", 2)
        contentH := NumGet(rcLast, 12, "int") + 8

        scrollMax := Max(0, contentH - scrollViewH)
        si := Buffer(28, 0)
        NumPut("uint", 28, "uint", 0x7, "int", 0, "int", Max(0, contentH - 1), "uint", scrollViewH, "int", 0, si)
        DllCall("SetScrollInfo", "ptr", scrollGui.Hwnd, "int", 1, "ptr", si, "int", 1)
    }

    ApplyScroll(newPos) {
        newPos := Max(0, Min(scrollMax, newPos))
        if (newPos = scrollPos)
            return
        dy := scrollPos - newPos
        scrollPos := newPos
        si := Buffer(28, 0)
        NumPut("uint", 28, "uint", 0x4, si)
        NumPut("int", scrollPos, si, 20)
        DllCall("SetScrollInfo", "ptr", scrollGui.Hwnd, "int", 1, "ptr", si, "int", 1)
        DllCall("ScrollWindowEx", "ptr", scrollGui.Hwnd, "int", 0, "int", dy, "ptr", 0, "ptr", 0, "ptr", 0, "ptr", 0, "uint", 0x7)
    }

    OnScrollV(wParam, lParam, msg, hwnd) {
        if (hwnd != scrollGui.Hwnd)
            return
        sbCode := wParam & 0xFFFF
        step := Max(24, Round(scrollViewH / 8))
        newPos := scrollPos
        if (sbCode = 0)
            newPos -= step
        else if (sbCode = 1)
            newPos += step
        else if (sbCode = 2)
            newPos -= scrollViewH
        else if (sbCode = 3)
            newPos += scrollViewH
        else if (sbCode = 5) {
            si := Buffer(28, 0)
            NumPut("uint", 28, "uint", 0x10, si)
            DllCall("GetScrollInfo", "ptr", scrollGui.Hwnd, "int", 1, "ptr", si)
            newPos := NumGet(si, 24, "int")
        }
        ApplyScroll(newPos)
    }

    OnScrollWheel(wParam, lParam, msg, hwnd) {
        if (tabBinds.Value != 1 || scrollMax <= 0)
            return
        if (!WinActive(settingsGui.Hwnd))
            return
        ptX := (lParam & 0xFFFF) << 48 >> 48
        ptY := ((lParam >> 16) & 0xFFFF) << 48 >> 48
        rc := Buffer(16, 0)
        DllCall("GetWindowRect", "ptr", scrollGui.Hwnd, "ptr", rc)
        if (ptX >= NumGet(rc, 0, "int") && ptX <= NumGet(rc, 8, "int") && ptY >= NumGet(rc, 4, "int") && ptY <= NumGet(rc, 12, "int")) {
            delta := (wParam >> 16) << 48 >> 48
            ApplyScroll(scrollPos - Round(delta / 120 * 36))
            return 0
        }
    }

    CleanupScrollHooks() {
        OnMessage(0x0115, OnScrollV, 0)
        OnMessage(0x020A, OnScrollWheel, 0)
    }

    UpdateModeControls() {
        isGrad := radGradual.Value
        edtSpeed.Enabled := !isGrad
        edtSlow.Enabled := !isGrad
        edtFast.Enabled := !isGrad
        ddlCurveType.Enabled := isGrad
        edtV0.Enabled := isGrad
        edtVMax.Enabled := isGrad
        edtCurve.Enabled := isGrad && (ddlCurveType.Text != "Linear")
        edtRamp.Enabled := isGrad
        DrawCurveGraph()
    }

    DrawCurveGraph() {
        rc := Buffer(16, 0)
        DllCall("GetClientRect", "ptr", graphPic.Hwnd, "ptr", rc)
        w := Max(100, NumGet(rc, 8, "int"))
        h := Max(60, NumGet(rc, 12, "int"))
        dpiScale := w / 264.0

        v0 := 3, vMax := 45, k := 2.0, ramp := 600
        try v0 := Max(1, Min(60, Integer(edtV0.Value)))
        try vMax := Max(v0, Min(60, Integer(edtVMax.Value)))
        try k := Max(0.2, Min(10.0, Float(StrReplace(edtCurve.Value, ",", "."))))
        try ramp := Max(50, Integer(edtRamp.Value))
        cType := ddlCurveType.Text
        isActive := radGradual.Value

        padL := 28.0 * dpiScale
        padR := 12.0 * dpiScale
        padT := 18.0 * dpiScale
        padB := 20.0 * dpiScale
        plotW := w - padL - padR
        plotH := h - padT - padB

        DllCall("gdiplus\GdipCreateBitmapFromScan0", "int", w, "int", h, "int", 0, "int", 0x26200A, "ptr", 0, "ptr*", &pBmp := 0)
        DllCall("gdiplus\GdipGetImageGraphicsContext", "ptr", pBmp, "ptr*", &pG := 0)
        DllCall("gdiplus\GdipSetSmoothingMode", "ptr", pG, "int", 4)
        DllCall("gdiplus\GdipSetTextRenderingHint", "ptr", pG, "int", 5)

        ; Fundo dark moderno
        DllCall("gdiplus\GdipGraphicsClear", "ptr", pG, "uint", 0xFF14171D)

        ; Grade sutil (linhas horizontais e verticais)
        DllCall("gdiplus\GdipCreatePen1", "uint", 0xFF232833, "float", 1.0, "int", 2, "ptr*", &pGridPen := 0)
        Loop 5 {
            frac := (A_Index - 1) / 4.0
            gy := padT + frac * plotH
            DllCall("gdiplus\GdipDrawLine", "ptr", pG, "ptr", pGridPen, "float", padL, "float", gy, "float", padL + plotW, "float", gy)
            gx := padL + frac * plotW
            DllCall("gdiplus\GdipDrawLine", "ptr", pG, "ptr", pGridPen, "float", gx, "float", padT, "float", gx, "float", padT + plotH)
        }
        DllCall("gdiplus\GdipDeletePen", "ptr", pGridPen)

        ; Eixos principais
        DllCall("gdiplus\GdipCreatePen1", "uint", 0xFF343C4A, "float", 1.0, "int", 2, "ptr*", &pAxisPen := 0)
        DllCall("gdiplus\GdipDrawLine", "ptr", pG, "ptr", pAxisPen, "float", padL, "float", padT, "float", padL, "float", padT + plotH)
        DllCall("gdiplus\GdipDrawLine", "ptr", pG, "ptr", pAxisPen, "float", padL, "float", padT + plotH, "float", padL + plotW, "float", padT + plotH)
        DllCall("gdiplus\GdipDeletePen", "ptr", pAxisPen)

        ; Calcula pontos da curva
        numPts := 64
        ptsBuf := Buffer(numPts * 8, 0)
        polyBuf := Buffer((numPts + 2) * 8, 0)
        firstX := 0.0, firstY := 0.0, lastX := 0.0, lastY := 0.0
        Loop numPts {
            i := A_Index - 1
            t := i / (numPts - 1)
            val := EvalCurve(t, cType, v0, vMax, k)
            px := padL + t * plotW
            py := padT + plotH - (val / 60.0) * plotH
            NumPut("float", px, "float", py, ptsBuf, i * 8)
            NumPut("float", px, "float", py, polyBuf, i * 8)
            if (i = 0)
                firstX := px, firstY := py
            if (i = numPts - 1)
                lastX := px, lastY := py
        }
        NumPut("float", padL + plotW, "float", padT + plotH, polyBuf, numPts * 8)
        NumPut("float", padL, "float", padT + plotH, polyBuf, (numPts + 1) * 8)

        ; Preenchimento em gradiente sob a curva
        DllCall("gdiplus\GdipCreatePath", "int", 0, "ptr*", &pPath := 0)
        DllCall("gdiplus\GdipAddPathLine2", "ptr", pPath, "ptr", polyBuf, "int", numPts + 2)
        DllCall("gdiplus\GdipClosePathFigure", "ptr", pPath)
        gradRect := Buffer(16, 0)
        NumPut("float", padL, "float", padT - 1, "float", plotW, "float", plotH + 2, gradRect)
        topColor := isActive ? 0x5500E676 : 0x2A7A828E
        botColor := isActive ? 0x0200E676 : 0x007A828E
        DllCall("gdiplus\GdipCreateLineBrushFromRect", "ptr", gradRect, "uint", topColor, "uint", botColor, "int", 1, "int", 0, "ptr*", &pGradBrush := 0)
        DllCall("gdiplus\GdipFillPath", "ptr", pG, "ptr", pGradBrush, "ptr", pPath)
        DllCall("gdiplus\GdipDeleteBrush", "ptr", pGradBrush)
        DllCall("gdiplus\GdipDeletePath", "ptr", pPath)

        ; Brilho suave (glow) + linha nítida da curva
        if (isActive) {
            DllCall("gdiplus\GdipCreatePen1", "uint", 0x3300E676, "float", 5.5 * dpiScale, "int", 2, "ptr*", &pGlowPen := 0)
            DllCall("gdiplus\GdipSetPenLineJoin", "ptr", pGlowPen, "int", 2)
            DllCall("gdiplus\GdipDrawLines", "ptr", pG, "ptr", pGlowPen, "ptr", ptsBuf, "int", numPts)
            DllCall("gdiplus\GdipDeletePen", "ptr", pGlowPen)
        }
        lineColor := isActive ? 0xFF00E676 : 0xFF6B7380
        DllCall("gdiplus\GdipCreatePen1", "uint", lineColor, "float", 2.2 * dpiScale, "int", 2, "ptr*", &pCurvePen := 0)
        DllCall("gdiplus\GdipSetPenLineJoin", "ptr", pCurvePen, "int", 2)
        DllCall("gdiplus\GdipDrawLines", "ptr", pG, "ptr", pCurvePen, "ptr", ptsBuf, "int", numPts)
        DllCall("gdiplus\GdipDeletePen", "ptr", pCurvePen)

        ; Pontos inicial e final com borda clara
        rDot := 3.5 * dpiScale
        DllCall("gdiplus\GdipCreateSolidFill", "uint", isActive ? 0xFF00E676 : 0xFF7A828E, "ptr*", &pDotBrush := 0)
        DllCall("gdiplus\GdipCreatePen1", "uint", 0xFF14171D, "float", 1.5 * dpiScale, "int", 2, "ptr*", &pDotBorder := 0)
        for pt in [[firstX, firstY], [lastX, lastY]] {
            DllCall("gdiplus\GdipFillEllipse", "ptr", pG, "ptr", pDotBrush, "float", pt[1] - rDot, "float", pt[2] - rDot, "float", rDot * 2, "float", rDot * 2)
            DllCall("gdiplus\GdipDrawEllipse", "ptr", pG, "ptr", pDotBorder, "float", pt[1] - rDot, "float", pt[2] - rDot, "float", rDot * 2, "float", rDot * 2)
        }
        DllCall("gdiplus\GdipDeleteBrush", "ptr", pDotBrush)
        DllCall("gdiplus\GdipDeletePen", "ptr", pDotBorder)

        ; Rótulos dos eixos e cabeçalho
        DllCall("gdiplus\GdipCreateFontFamilyFromName", "wstr", "Segoe UI", "ptr", 0, "ptr*", &pFamily := 0)
        DllCall("gdiplus\GdipCreateFont", "ptr", pFamily, "float", 9.0 * dpiScale, "int", 0, "int", 2, "ptr*", &pFont := 0)
        DllCall("gdiplus\GdipCreateFont", "ptr", pFamily, "float", 9.0 * dpiScale, "int", 1, "int", 2, "ptr*", &pFontBold := 0)
        DllCall("gdiplus\GdipCreateSolidFill", "uint", 0xFF8B949E, "ptr*", &pTxtBrush := 0)
        DllCall("gdiplus\GdipCreateSolidFill", "uint", isActive ? 0xFFD0F5E3 : 0xFF8B949E, "ptr*", &pTitleBrush := 0)
        DllCall("gdiplus\GdipCreateStringFormat", "int", 0, "int", 0, "ptr*", &pFmtL := 0)
        DllCall("gdiplus\GdipCreateStringFormat", "int", 0, "int", 0, "ptr*", &pFmtC := 0)
        DllCall("gdiplus\GdipCreateStringFormat", "int", 0, "int", 0, "ptr*", &pFmtR := 0)
        DllCall("gdiplus\GdipSetStringFormatAlign", "ptr", pFmtC, "int", 1)
        DllCall("gdiplus\GdipSetStringFormatAlign", "ptr", pFmtR, "int", 2)

        DrawGdipText(pG, "60", pFont, pTxtBrush, pFmtR, 0, padT - 6 * dpiScale, padL - 4 * dpiScale, 14 * dpiScale)
        DrawGdipText(pG, "30", pFont, pTxtBrush, pFmtR, 0, padT + plotH / 2 - 6 * dpiScale, padL - 4 * dpiScale, 14 * dpiScale)
        DrawGdipText(pG, "0", pFont, pTxtBrush, pFmtR, 0, padT + plotH - 6 * dpiScale, padL - 4 * dpiScale, 14 * dpiScale)

        DrawGdipText(pG, "0ms", pFont, pTxtBrush, pFmtL, padL - 2 * dpiScale, padT + plotH + 3 * dpiScale, 50 * dpiScale, 14 * dpiScale)
        DrawGdipText(pG, Round(ramp / 2) "ms", pFont, pTxtBrush, pFmtC, padL + plotW / 2 - 30 * dpiScale, padT + plotH + 3 * dpiScale, 60 * dpiScale, 14 * dpiScale)
        DrawGdipText(pG, ramp "ms", pFont, pTxtBrush, pFmtR, padL + plotW - 56 * dpiScale, padT + plotH + 3 * dpiScale, 58 * dpiScale, 14 * dpiScale)

        DrawGdipText(pG, "px/tick", pFont, pTxtBrush, pFmtL, padL + 2 * dpiScale, 2 * dpiScale, 60 * dpiScale, 14 * dpiScale)
        headerInfo := cType " · " v0 " → " vMax " px"
        DrawGdipText(pG, headerInfo, pFontBold, pTitleBrush, pFmtR, padL, 2 * dpiScale, plotW, 14 * dpiScale)

        DllCall("gdiplus\GdipDeleteStringFormat", "ptr", pFmtL)
        DllCall("gdiplus\GdipDeleteStringFormat", "ptr", pFmtC)
        DllCall("gdiplus\GdipDeleteStringFormat", "ptr", pFmtR)
        DllCall("gdiplus\GdipDeleteBrush", "ptr", pTxtBrush)
        DllCall("gdiplus\GdipDeleteBrush", "ptr", pTitleBrush)
        DllCall("gdiplus\GdipDeleteFont", "ptr", pFont)
        DllCall("gdiplus\GdipDeleteFont", "ptr", pFontBold)
        DllCall("gdiplus\GdipDeleteFontFamily", "ptr", pFamily)

        ; Aplica o bitmap ao Picture control (AHK gerencia o HBITMAP automaticamente)
        DllCall("gdiplus\GdipCreateHBITMAPFromBitmap", "ptr", pBmp, "ptr*", &hBmp := 0, "uint", 0xFF14171D)
        DllCall("gdiplus\GdipDeleteGraphics", "ptr", pG)
        DllCall("gdiplus\GdipDisposeImage", "ptr", pBmp)

        graphPic.Value := "HBITMAP:" hBmp
    }

    ResetDefaults() {
        radFixed.Value := 1
        edtSpeed.Value := 70
        edtSlow.Value := 15
        edtFast.Value := 150
        ddlCurveType.Text := "Power"
        edtV0.Value := 3
        edtVMax.Value := 45
        edtCurve.Value := "2.0"
        edtRamp.Value := 600
        btnMainKey.Text := "CapsLock"
        btnLeft.Text := "Enter"
        btnLeftAlt.Text := "Space"
        btnRight.Text := "Backspace"
        btnScrollUp.Text := "PgUp"
        btnScrollDown.Text := "PgDn"
        btnCapsToggle.Text := "Tab"
        btnDrag.Text := "(Desativado)"
        btnScrollLeft.Text := "(Desativado)"
        btnScrollRight.Text := "(Desativado)"
        btnUnlock.Text := "(Desativado)"
        btnMoveUp.Text := "Up"
        btnMoveDown.Text := "Down"
        btnMoveLeft.Text := "Left"
        btnMoveRight.Text := "Right"
        chkShowBadge.Value := 1
        UpdateModeControls()
    }

    SaveSettings() {
        IniWrite(radGradual.Value ? "Gradual" : "Fixed", iniFile, "Speed", "Mode")
        IniWrite(edtSpeed.Value, iniFile, "Speed", "Normal")
        IniWrite(edtSlow.Value, iniFile, "Speed", "Slow")
        IniWrite(edtFast.Value, iniFile, "Speed", "Fast")

        IniWrite(ddlCurveType.Text, iniFile, "Gradual", "Type")
        IniWrite(edtV0.Value, iniFile, "Gradual", "V0")
        IniWrite(edtVMax.Value, iniFile, "Gradual", "VMax")
        IniWrite(StrReplace(edtCurve.Value, ",", "."), iniFile, "Gradual", "Curve")
        IniWrite(edtRamp.Value, iniFile, "Gradual", "RampMs")

        IniWrite(NormBind(btnMainKey.Text), iniFile, "Binds", "MainKey")
        IniWrite(NormBind(btnLeft.Text), iniFile, "Binds", "LeftClick")
        IniWrite(NormBind(btnLeftAlt.Text), iniFile, "Binds", "LeftClickAlt")
        IniWrite(NormBind(btnRight.Text), iniFile, "Binds", "RightClick")
        IniWrite(NormBind(btnScrollUp.Text), iniFile, "Binds", "ScrollUp")
        IniWrite(NormBind(btnScrollDown.Text), iniFile, "Binds", "ScrollDown")
        IniWrite(NormBind(btnCapsToggle.Text), iniFile, "Binds", "CapsToggle")
        IniWrite(NormBind(btnDrag.Text), iniFile, "Binds", "DragToggle")
        IniWrite(NormBind(btnScrollLeft.Text), iniFile, "Binds", "ScrollLeft")
        IniWrite(NormBind(btnScrollRight.Text), iniFile, "Binds", "ScrollRight")
        IniWrite(NormBind(btnUnlock.Text), iniFile, "Binds", "Unlock")
        IniWrite(NormBind(btnMoveUp.Text), iniFile, "Binds", "MoveUp")
        IniWrite(NormBind(btnMoveDown.Text), iniFile, "Binds", "MoveDown")
        IniWrite(NormBind(btnMoveLeft.Text), iniFile, "Binds", "MoveLeft")
        IniWrite(NormBind(btnMoveRight.Text), iniFile, "Binds", "MoveRight")

        IniWrite(chkShowBadge.Value, iniFile, "UI", "ShowBadge")

        if (chkStartup.Value) {
            FileCreateShortcut(A_ScriptFullPath, startupLink)
        } else if (FileExist(startupLink)) {
            FileDelete(startupLink)
        }

        CleanupScrollHooks()
        settingsGui.Destroy()
        LoadConfigAndApply()
    }

    OnMessage(0x0115, OnScrollV)
    OnMessage(0x020A, OnScrollWheel)
    settingsGui.Show()
    scrollGui.Show("NoActivate x6 y26 w304 h334")
    InitScrollArea()
    DllCall("RedrawWindow", "ptr", scrollGui.Hwnd, "ptr", 0, "ptr", 0, "uint", 0x0585)
    UpdateModeControls()
}

DrawGdipText(pG, txt, pFont, pBrush, pFmt, x, y, w, h) {
    rc := Buffer(16, 0)
    NumPut("float", x, "float", y, "float", w, "float", h, rc)
    DllCall("gdiplus\GdipDrawString", "ptr", pG, "wstr", txt, "int", -1, "ptr", pFont, "ptr", rc, "ptr", pFmt, "ptr", pBrush)
}

NormBind(val) => (val = "(Desativado)") ? "" : val

AddBindRow(guiObj, labelText, currentKey, allowClear := true) {
    guiObj.Add("Text", "xs y+3 w138", labelText)
    display := (currentKey = "") ? "(Desativado)" : currentKey
    btn := guiObj.Add("Button", "x+6 w126", display)
    btn.OnEvent("Click", (ctrl, *) => CaptureKey(ctrl, allowClear))
    return btn
}

CaptureKey(btn, allowClear := true) {
    prev := btn.Text
    btn.Text := "Pressione uma tecla..."
    ih := InputHook("L0")
    ih.KeyOpt("{All}", "E")
    ih.Start()
    ih.Wait()
    if (ih.EndKey = "Escape") {
        btn.Text := prev
    } else if (allowClear && ih.EndKey = "Delete") {
        btn.Text := "(Desativado)"
    } else if (ih.EndKey != "") {
        btn.Text := ih.EndKey
    } else {
        btn.Text := prev
    }
}
