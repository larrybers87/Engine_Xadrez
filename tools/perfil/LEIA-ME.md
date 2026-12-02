# Harness de perfil (TEMPORÁRIO)

Mede a fração de tempo por componente da busca **sem tocar em `engine/`**: copia o crate
para uma pasta temporária, aplica `patch_perfil.py` (contadores de ciclos `rdtsc`, com
contabilidade exclusiva por categoria) e compila `perfil.rs` como exemplo.

```
mkdir $TEMP/perfil && cp -r engine Cargo.toml $TEMP/perfil/ && rm -rf $TEMP/perfil/engine/tests
python tools/perfil/patch_perfil.py $TEMP/perfil
mkdir $TEMP/perfil/engine/examples && cp tools/perfil/perfil.rs $TEMP/perfil/engine/examples/
cd $TEMP/perfil && cargo run --release --example perfil -- 5
```

Resultados e a correção do viés da instrumentação: `docs/medicoes/2026-12-02_perfil_busca.md`.
Se o top 5 ficar impreciso, o próximo passo é um profiler amostral (decisão pendente).
