# ARA 1687 · Laboratorio de Fusión y Fisión

[English](README.md) · [Português](README.pt-BR.md) · [Español](README.es.md)

![demo](assets/demo.gif)

<img src="assets/logo.svg" width="150" alt="logo">

> Compara la energía eléctrica en un kilo de combustible de fisión frente a fusión D–T con una eficiencia de conversión elegida.

## Qué hace

Fisión ≈ 8,2×10¹³ J/kg (U-235); fusión D–T ≈ 3,4×10¹⁴ J/kg de combustible.

- Masa de combustible (kg): `1`
- Eficiencia de conversión (%): `35`
- Hogares alimentados (referencia) (thousand): `10`

Entradas de la demo `[1, 35, 10]` → **Energía de fusión (eléctrica) = 0.0330556 TWh**.

![print](assets/print.png)

![grafico](assets/grafico.svg)

## Cómo ejecutarlo

```sh
make serve   # http://127.0.0.1:16870
./bin/ara1687 demo
./bin/ara1687 calc exemplo/entrada.json
./bin/ara1687 grafico assets/grafico.svg
```

## API

`GET /api/health` → `{"ok":true,"agente":"ara1687","porta":16870}` · `GET /api/demo` · `POST /api/calc` con `{"x":…,"y":…,"z":…}`.

## Pruebas

```sh
make check   # pruebas + demo + diff del gráfico + ejemplo
```
Las pruebas cubren la fórmula central, la página trilingüe (diccionarios EN/PT/ES con claves idénticas, selector, preferencia guardada) y los tres README.

## Privacidad

Local y privado: escucha solo en `127.0.0.1:16870`, solo biblioteca estándar, cero dependencias, sin CDN, sin telemetría, sin cuenta. La demo es determinista y offline (fecha de referencia fija 2026-12-18, entradas ficticias).

## Límites honestos

Cuaderno educativo — no sustituye a profesionales de radioprotección ni a reguladores oficiales. Modelo educativo simplificado — las entradas no se validan contra instrumentos reales y los resultados llevan la incertidumbre de los factores declarados.

## License

MIT © 2026 allyxzs — see [LICENSE](LICENSE).
