# 🇮🇳 Pizza Analysis — Kannada

Kannada text analysis plugin for [INFINI Pizza](https://github.com/pizza-rs/pizza).

## Pipeline

```
StandardTokenizer → IndicNormalization → KannadaNormalization → Lowercase
    → DecimalDigit → Stop → KannadaStem
```

## Components

| Component | Name | Description |
|-----------|------|-------------|
| Analyzer | `kannada` | Full Kannada analysis pipeline (NEW — core had no Kannada analyzer) |
| Filter | `kannada_normalization` | Kannada digit → ASCII, zero-width removal |
| Filter | `kannada_stop` | 90+ Kannada stop words |

## License

MIT
