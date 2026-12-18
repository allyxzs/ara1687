# ARA 1687 · Laboratório de Fusão e Fissão

[English](README.md) · [Português](README.pt-BR.md) · [Español](README.es.md)

![demo](assets/demo.gif)

<img src="assets/logo.svg" width="150" alt="logo">

> Compara a energia elétrica em um quilo de combustível de fissão versus fusão D–T numa eficiência de conversão escolhida.

## O que faz

Fissão ≈ 8,2×10¹³ J/kg (U-235); fusão D–T ≈ 3,4×10¹⁴ J/kg de combustível.

- Massa de combustível (kg): `1`
- Eficiência de conversão (%): `35`
- Casas atendidas (referência) (thousand): `10`

Entradas da demo `[1, 35, 10]` → **Energia de fusão (elétrica) = 0.0330556 TWh**.

![print](assets/print.png)

![grafico](assets/grafico.svg)

## Como rodar

```sh
make serve   # http://127.0.0.1:16870
./bin/ara1687 demo
./bin/ara1687 calc exemplo/entrada.json
./bin/ara1687 grafico assets/grafico.svg
```

## API

`GET /api/health` → `{"ok":true,"agente":"ara1687","porta":16870}` · `GET /api/demo` · `POST /api/calc` com `{"x":…,"y":…,"z":…}`.

## Testes

```sh
make check   # testes + demo + diff do grafico + exemplo
```
Os testes cobrem a fórmula central, a página trilíngue (dicionários EN/PT/ES com chaves idênticas, seletor, preferência salva) e os três READMEs.

## Privacidade

Local e privado: escuta só em `127.0.0.1:16870`, só biblioteca padrão, zero dependências, sem CDN, sem telemetria, sem conta. A demo é determinística e offline (data de referência fixa 2026-12-18, entradas fictícias).

## Limites honestos

Caderno educacional — não substitui profissionais de radioproteção nem órgãos oficiais. Modelo educacional simplificado — as entradas não são validadas contra instrumentos reais e os resultados carregam a incerteza dos fatores declarados.

## License

MIT © 2026 allyxzs — see [LICENSE](LICENSE).
