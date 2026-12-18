# ARA 1687 · Fusion and Fission Lab

[English](README.md) · [Português](README.pt-BR.md) · [Español](README.es.md)

![demo](assets/demo.gif)

<img src="assets/logo.svg" width="150" alt="logo">

> Compares the electric energy in a kilogram of fission fuel versus D–T fusion fuel at a chosen conversion efficiency.

## What it does

Fission ≈ 8.2×10¹³ J/kg (U-235); D–T fusion ≈ 3.4×10¹⁴ J/kg of fuel.

- Fuel mass (kg): `1`
- Conversion efficiency (%): `35`
- Households powered (reference) (thousand): `10`

Demo inputs `[1, 35, 10]` → **Fusion energy (electric) = 0.0330556 TWh**.

![print](assets/print.png)

![grafico](assets/grafico.svg)

## Run it

```sh
make serve   # http://127.0.0.1:16870
./bin/ara1687 demo
./bin/ara1687 calc exemplo/entrada.json
./bin/ara1687 grafico assets/grafico.svg
```

## API

`GET /api/health` → `{"ok":true,"agente":"ara1687","porta":16870}` · `GET /api/demo` · `POST /api/calc` with `{"x":…,"y":…,"z":…}`.

## Tests

```sh
make check   # tests + demo + grafico diff + example
```
Tests cover the core formula, the trilingual page (EN/PT/ES dictionaries with identical keys, selector, saved preference) and the three READMEs.

## Privacy

Local-first and private: binds only to `127.0.0.1:16870`, standard library only, zero dependencies, no CDN, no telemetry, no account. The demo is deterministic and offline (fixed reference date 2026-12-18, fictional inputs).

## Honest limits

Educational notebook only — it does not replace radiation-protection professionals or official regulators. Simplified educational model — inputs are not validated against real instruments and results carry the uncertainty of the stated factors.

## License

MIT © 2026 allyxzs — see [LICENSE](LICENSE).
