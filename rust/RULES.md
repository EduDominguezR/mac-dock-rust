# Port rules

Behavior the port must keep exactly, learned from corrections. Every agent prompt rust-anything writes includes these rules. Edit them by hand, or add one with `rust-anything rules --add`.

- ValidatePieceSizes acepta cualquier 0/1 en las posiciones 0-7; solo las 8-9 deben ser '1' (1111111111 es valido).
- Math.Round en C# redondea al par: usar round_ties_even, nunca round.
- GdipDrawString y GdipMeasureString reciben el handle StringFormat por valor (usize), nunca su direccion.
- GDI+ se arranca una sola vez por proceso: nunca apagar el token entre lienzos si hay colecciones de fuentes vivas.
- GdipDrawImageRectRect(I) crashea con bitmaps scan0 en este entorno: usar DrawImageRectI para imagenes completas y StretchBlt para segmentos Genie.
- No reescribir .rs con PowerShell Set-Content: doble-codifica los acentos UTF-8 (mojibake).
- GdipCreateBitmapFromScan0 referencia el buffer del llamador: BitmapImage debe conservar copia propia de los pixeles.
- La autorización de v23 para inyectar entrada se limita al conductor de pruebas de escritorio con datos aislados y a las acciones permitidas por el usuario. No autoriza nuevas inyecciones, hooks, procesos ni temporizadores en el producto.
- v25 autoriza al conductor de pruebas de escritorio (`%TEMP%\opencode\v25\conductor.ps1`) a inyectar teclado y ratón solo sobre ventanas y datos de prueba propios con `--datos` bajo `%TEMP%\opencode`. El hook acepta Win y Espacio marcados con `0x4D442301` únicamente en compilaciones con `test-harness` y la variable `MACDOCK_TEST_ACCEPT_INJECTED_WIN`. La autorización excluye el MacDock del usuario, Defender, el registro de inicio, las notificaciones y las ventanas o archivos ajenos.
- v27 autoriza capturas y entrada de escritorio desde el conductor de pruebas sobre ventanas y archivos propios, incluidos los atajos de Windows expresamente autorizados. Las capturas quedan en `%TEMP%\opencode\v27`. En Explorer se verifica el HWND nuevo y su carpeta de prueba antes de enviar entrada. El producto no incorpora inyección, hooks, procesos ni temporizadores adicionales.
