#Requires AutoHotkey v2.0
#SingleInstance Force

; Desativa o CapsLock normal quando usado como modificador
SetCapsLockState "AlwaysOff"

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

; Cliques e scroll
Enter::Click("Left")
Space::Click("Left")
Backspace::Click("Right")
PgUp::Click("WheelUp")
PgDn::Click("WheelDown")
!Up::Click("WheelUp")
!Down::Click("WheelDown")

#HotIf
