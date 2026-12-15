# Port rules

Behavior the port must keep exactly, learned from corrections. Every agent prompt rust-anything writes includes these rules. Edit them by hand, or add one with `rust-anything rules --add`.

- ValidatePieceSizes acepta cualquier 0/1 en las posiciones 0-7; solo las 8-9 deben ser '1' (1111111111 es valido).
- Math.Round en C# redondea al par: usar round_ties_even, nunca round.
