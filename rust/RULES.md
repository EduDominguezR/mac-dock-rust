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
