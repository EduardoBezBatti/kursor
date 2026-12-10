#Requires AutoHotkey v2.0
#SingleInstance Force

; Inicia com CapsLock desligado e impede ativação ao pressionar sozinho
SetCapsLockState "Off"
CapsLock::return

; Velocidade base (pixels por passo)
speed := 70
slowSpeed := 15
fastSpeed := 150

#HotIf GetKeyState("CapsLock", "P")

Left::MouseMove(-speed, 0, 0, "R")
Right::MouseMove(speed, 0, 0, "R")
Up::MouseMove(0, -speed, 0, "R")
Down::MouseMove(0, speed, 0, "R")

; Segurar Shift junto para mover mais devagar (precisão)
+Left::MouseMove(-slowSpeed, 0, 0, "R")
+Right::MouseMove(slowSpeed, 0, 0, "R")
+Up::MouseMove(0, -slowSpeed, 0, "R")
+Down::MouseMove(0, slowSpeed, 0, "R")

; Segurar Ctrl junto para mover mais rápido
^Left::MouseMove(-fastSpeed, 0, 0, "R")
^Right::MouseMove(fastSpeed, 0, 0, "R")
^Up::MouseMove(0, -fastSpeed, 0, "R")
^Down::MouseMove(0, fastSpeed, 0, "R")

; Cliques, scroll e CapsLock padrão
Enter::Click("Left")
Space::Click("Left")
Backspace::Click("Right")
PgUp::Click("WheelUp")
PgDn::Click("WheelDown")
!Up::Click("WheelUp")
!Down::Click("WheelDown")
Tab::SetCapsLockState(!GetKeyState("CapsLock", "T"))

; Centralizar cursor no monitor 1..9
1::CenterOnMonitor(1)
2::CenterOnMonitor(2)
3::CenterOnMonitor(3)
4::CenterOnMonitor(4)
5::CenterOnMonitor(5)
6::CenterOnMonitor(6)
7::CenterOnMonitor(7)
8::CenterOnMonitor(8)
9::CenterOnMonitor(9)

#HotIf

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
