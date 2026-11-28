# Anuncios de Discord

Cada versión publicada se anuncia sola en `#announcements` (paso «Anunciar en Discord» del workflow `Release`, con `scripts/discord-announce.mjs`). El mensaje menciona a `@Member`, resume los cambios en inglés y en español y recuerda actualizar desde **Más → Actualizaciones**.

Para escribir el resumen a mano, crear `docs/anuncios/vX.Y.Z.md` antes del tag:

```markdown
## English

- Short change one
- Short change two

## Español

- Cambio corto uno
- Cambio corto dos
```

Si el archivo no existe, se usan los títulos de las viñetas de esa versión en `CHANGELOG.md` y en inglés queda una línea genérica. Máximo 6 viñetas por idioma.

Probar sin enviar nada: `node scripts/discord-announce.mjs vX.Y.Z --dry-run`.
