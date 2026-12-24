# Notifications: pop up, are saved, replied to and silenced.
notifies Firefox firefox "Descarga lista" "informe.pdf" default Abrir ver "Ver en la carpeta"; check "peeks" '"fresh":1,"unseen":1' ipc notices status; sleep .8; photo one
notifies Discord dialog-information "Lucía" "¿Vienes a cenar?"; URG=2 notifies Sistema battery-caution "Batería baja" "Queda un 9 %"; check "are grouped" '"count":3,"fresh":3' ipc notices status; sleep .8; photo three
sleep 8; check "normal ones are saved automatically and urgent ones stay" '"count":3,"fresh":1' ipc notices status
ipc panel open today; sleep 1; photo today; check "once viewed they are no longer pending" '"unseen":0' ipc notices status
key 1; ipc notices quiet true; sleep .4; notifies Otro mail-unread "Correo" "Hola"; check "with do not disturb they do not pop up, but are saved" '"count":4,"fresh":0' ipc notices status
URG=2 notifies Sistema battery-caution "Muy baja" "Queda un 3 %"; check "urgent ones do" '"fresh":1' ipc notices status
ipc notices clear; check "clear all" '"count":0' ipc notices status
