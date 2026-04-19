# Matane Backend

## Importing dictionary data

### KRADFILE

The encoding of the KRADFILE is mixing ASCII with EUC-JP encoding. Therefore,
reading the file as is when downloaded from the project site will fail. In
order to change the encoding to UTF-8, the following command should be executed
before usage.

```bash
iconv -f EUC-JP -t utf-8 kradfile > kradfile-utf8.txt
```

[Source](https://stastka.ch/knowledge-base/kradfile-EUC-JP-to-UTF8-convert/story/45394772)

### RADKFILE

The encoding of the RADKFILE has the same issue as the KRADFILE. That is why
the following command should be used before importing this file:

```bash
iconv -f EUC-JP -t utf-8 radkfile > radkfile-utf8.txt
```
